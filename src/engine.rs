//! The sequencer + mixer. One `Engine` renders stereo audio for a whole set.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use crate::automation::{Param, Ramp};
use crate::dsp::{Adsr, ConvReverb, Delay, Onepole, Reverb, Rng, Svf, fast_sin, midi_pitch};
use crate::patch::{Drum, LfoShape, NoteStep, Patch, Wave};
use crate::settings::Settings;

pub const MAX_VOICES: usize = 256;
const TAU: f32 = std::f32::consts::TAU;

/// Spectrum bands and waveform samples exposed to the visuals.
pub const BANDS: usize = 32;
pub const WAVE: usize = 32;

/// Per-track live levels, read by the visual thread. Lock-free.
pub struct Meters {
    pub names: Vec<String>,
    amps: Vec<AtomicU32>,
    hits: Vec<AtomicU32>,
    bands: Vec<AtomicU32>,
    wave: Vec<AtomicU32>,
    beat: AtomicU32,
    bar: AtomicU32,
    time: AtomicU32,
    bpm: AtomicU32,
    pub generation: AtomicU64,
}

impl Meters {
    pub fn new(names: Vec<String>) -> Self {
        let n = names.len();
        Self {
            names,
            amps: (0..n).map(|_| AtomicU32::new(0)).collect(),
            hits: (0..n).map(|_| AtomicU32::new(0)).collect(),
            bands: (0..BANDS).map(|_| AtomicU32::new(0)).collect(),
            wave: (0..WAVE).map(|_| AtomicU32::new(0)).collect(),
            beat: AtomicU32::new(0),
            bar: AtomicU32::new(0),
            time: AtomicU32::new(0),
            bpm: AtomicU32::new(128.0f32.to_bits()),
            generation: AtomicU64::new(1),
        }
    }

    fn set_f32(a: &AtomicU32, v: f32) {
        a.store(v.to_bits(), Ordering::Relaxed);
    }

    fn get_f32(a: &AtomicU32) -> f32 {
        f32::from_bits(a.load(Ordering::Relaxed))
    }

    pub fn amp(&self, i: usize) -> f32 {
        self.amps.get(i).map(|a| Self::get_f32(a)).unwrap_or(0.0)
    }

    pub fn hit(&self, i: usize) -> f32 {
        self.hits.get(i).map(|a| Self::get_f32(a)).unwrap_or(0.0)
    }

    /// Log-spaced spectrum magnitude, 0..1, low to high.
    pub fn band(&self, i: usize) -> f32 {
        self.bands.get(i).map(|a| Self::get_f32(a)).unwrap_or(0.0)
    }

    /// Downsampled waveform, stored as 0..1 (decode with `v * 2 - 1`).
    pub fn wave(&self, i: usize) -> f32 {
        self.wave.get(i).map(|a| Self::get_f32(a)).unwrap_or(0.0)
    }

    pub fn beat(&self) -> f32 {
        Self::get_f32(&self.beat)
    }

    pub fn bar(&self) -> f32 {
        Self::get_f32(&self.bar)
    }

    pub fn time(&self) -> f32 {
        Self::get_f32(&self.time)
    }

    pub fn bpm(&self) -> f32 {
        Self::get_f32(&self.bpm)
    }
}

/// State shared between the audio thread, the editor server and the CLI.
pub struct Shared {
    pub meters: Mutex<Arc<Meters>>,
    pub pending: Mutex<Option<Patch>>,
    pub patch: Mutex<Option<Patch>>,
    pub source: Mutex<String>,
    pub log: Mutex<Vec<String>>,
    pub status: Mutex<String>,
    pub muted: AtomicBool,
    pub hush: AtomicBool,
    pub auto: AtomicBool,
    pub swaps: AtomicU64,
    pub running: AtomicBool,
    /// Agent provider settings, editable from the browser.
    pub settings: Mutex<Settings>,
    /// Where `settings` is persisted; tests point this at a temp file.
    pub settings_path: Mutex<std::path::PathBuf>,
    /// Ramps handed to the audio thread (drained on the next block).
    pub pending_ramps: Mutex<Vec<Ramp>>,
    /// The schedule the engine is currently following, for the UI and tests.
    pub ramps: Mutex<Vec<Ramp>>,
    /// A patch waiting for the next bar line, instead of applying immediately.
    pub cue: Mutex<Option<(Patch, f64)>>,
    /// Named snapshots of the source, for the editor.
    pub scenes: Mutex<std::collections::BTreeMap<String, String>>,
    /// Which tutorial lessons are done; persisted next to the settings.
    pub tutorial: Mutex<crate::tutorial::Progress>,
    /// Taps from the audience page, the source of the `crowd` signal.
    pub crowd: Mutex<crate::crowd::Crowd>,
    /// What the critic last said, and when it said it.
    pub critic: Mutex<Critic>,
    /// The strobe governor: `flash` cannot exceed its rate.
    pub flash_guard: Mutex<crate::stage::FlashGuard>,
    /// The agent-written shader: the body (for editing) and the browser's last
    /// compile error (so the next request can fix it).
    pub custom_shader: Mutex<CustomShader>,
    /// Numeric stage overrides arriving over OSC (`/stage/<name>`).
    pub stage_osc: Mutex<std::collections::BTreeMap<String, f64>>,
}

impl Critic {
    /// Feed it the bar and what the patch looks like. It answers with the index
    /// of a line to say, or nothing, and remembers why.
    ///
    /// It stays quiet for the first eight bars (a set has to start), and then
    /// speaks only when the patch has been identical for sixteen bars *and* it
    /// has not spoken for sixteen, so it cannot nag.
    pub fn observe(&mut self, bar: f64, signature: &str) -> Option<u64> {
        if signature != self.signature {
            self.signature = signature.to_string();
            self.last_change_bar = bar;
            return None;
        }
        if bar < 8.0 || bar - self.last_change_bar < 16.0 || bar - self.bar < 16.0 {
            return None;
        }
        let n = self.count;
        self.count += 1;
        self.bar = bar;
        Some(n)
    }
}

/// The user-written (or agent-written) shader and what went wrong with it.
#[derive(Debug, Clone, Default)]
pub struct CustomShader {
    /// The function body, without the wrapper.
    pub body: String,
    /// The last compile error the browser reported, if any.
    pub error: String,
    /// Who wrote the current one ("model (deepseek-chat)", "composer …").
    pub origin: String,
}

impl CustomShader {
    pub fn load() -> Self {
        let body = crate::shaderbot::strip_wrapper(&crate::shaderbot::load());
        Self {
            body,
            error: String::new(),
            origin: if crate::shaderbot::load().is_empty() {
                "none".into()
            } else {
                "saved".into()
            },
        }
    }
}

/// The app's opinion of the performance so far.
#[derive(Debug, Default, Clone)]
pub struct Critic {
    /// The last thing it said, for the editor.
    pub said: String,
    /// The bar it said it at.
    pub bar: f64,
    /// Bars at which it last saw a change, so it can measure stagnation.
    pub last_change_bar: f64,
    /// What the patch looked like then.
    pub signature: String,
    /// How many times it has spoken; a quiet gig says nothing.
    pub count: u64,
}

impl Shared {
    pub fn new(patch: &Patch) -> Arc<Self> {
        let names = patch.tracks.iter().map(|t| t.name.clone()).collect();
        Arc::new(Self {
            meters: Mutex::new(Arc::new(Meters::new(names))),
            pending: Mutex::new(None),
            patch: Mutex::new(Some(patch.clone())),
            source: Mutex::new(String::new()),
            log: Mutex::new(Vec::new()),
            status: Mutex::new(String::new()),
            muted: AtomicBool::new(false),
            hush: AtomicBool::new(false),
            auto: AtomicBool::new(false),
            swaps: AtomicU64::new(0),
            running: AtomicBool::new(true),
            settings: Mutex::new(Settings::load()),
            settings_path: Mutex::new(Settings::path()),
            pending_ramps: Mutex::new(Vec::new()),
            ramps: Mutex::new(Vec::new()),
            cue: Mutex::new(None),
            scenes: Mutex::new(std::collections::BTreeMap::new()),
            tutorial: Mutex::new(crate::tutorial::load_progress()),
            crowd: Mutex::new(crate::crowd::Crowd::default()),
            critic: Mutex::new(Critic::default()),
            flash_guard: Mutex::new(crate::stage::FlashGuard::new(3.0)),
            custom_shader: Mutex::new(CustomShader::load()),
            stage_osc: Mutex::new(std::collections::BTreeMap::new()),
        })
    }

    pub fn meters(&self) -> Arc<Meters> {
        self.meters
            .lock()
            .map(|m| m.clone())
            .unwrap_or_else(|e| e.into_inner().clone())
    }

    pub fn queue_patch(&self, p: Patch) {
        if let Ok(mut g) = self.pending.lock() {
            *g = Some(p);
        }
    }

    /// Queues a patch for the next bar line: `at` is a bar number.
    pub fn cue_patch(&self, p: Patch, at: f64) {
        if let Ok(mut g) = self.cue.lock() {
            *g = Some((p, at));
        }
    }

    /// Schedules parameter ramps; they survive patch swaps and apply by track
    /// name, so a reordered patch still sweeps the right track.
    pub fn queue_ramps(&self, ramps: Vec<Ramp>) {
        if ramps.is_empty() {
            return;
        }
        if let Ok(mut g) = self.pending_ramps.lock() {
            g.extend(ramps);
        }
    }

    pub fn current_ramps(&self) -> Vec<Ramp> {
        self.ramps
            .lock()
            .map(|r| r.clone())
            .unwrap_or_else(|e| e.into_inner().clone())
    }
}

#[derive(Debug, Clone, Copy)]
struct Trigger {
    track: usize,
    deg: i32,
    accent: f32,
    delay_s: f32,
    /// Which sample slice this hit plays (0 when the track is not sliced).
    slice: usize,
    /// Round-robin index for sample banks.
    rr: usize,
}

#[derive(Debug, Clone)]
struct TrackRt {
    name: String,
    step_beats: f64,
    step: usize,
    base_time: f64,
    last_deg: i32,
    /// Last frequency this track played, for `glide`.
    last_hz: f32,
    /// Round-robin hit counter for sample banks.
    rr: usize,
    /// Arrangement variant cache: refreshed once per bar, not per sample.
    cached_bar: i64,
    sel: Option<usize>,
    cycle: usize,
}

#[derive(Debug, Clone)]
struct Voice {
    active: bool,
    track: usize,
    drum: Option<Drum>,
    wave: Wave,
    unison: u32,
    detune: f32,
    fm_ratio: f32,
    fm_index: f32,
    phases: [f32; 8],
    freq: f32,
    amp: f32,
    pan: f32,
    /// Equal-power pan gains, cached instead of recomputed with trig per sample.
    pan_l: f32,
    pan_r: f32,
    /// Per-unison detune ratios, cached instead of calling powf per sample.
    ratios: [f32; 8],
    env: Adsr,
    filt: Svf,
    hp: Onepole,
    cut: f32,
    cut_val: f32,
    cut_hold: u8,
    res: f32,
    fenv: f32,
    drive: f32,
    lfo_hz: f32,
    lfo_depth: f32,
    lfo_cut: f32,
    lfo_phase: f32,
    /// Drum voices skip the filter unless the track asked for one.
    cut_set: bool,
    /// Portamento: where the pitch came from, and how far along it is.
    glide_from: f32,
    glide_dur: f32,
    glide_t: f32,
    /// A sample voice: the buffer, the read position, and the step per output frame.
    sample: Option<std::sync::Arc<crate::sample::Sample>>,
    pos: f64,
    step: f64,
    looped: bool,
    /// Current slice bounds, in source frames (inclusive start, exclusive end).
    sample_start: f64,
    sample_end: f64,
    send_delay: f32,
    send_rev: f32,
    /// Three parallel band-passes for the `vox` formant oscillator.
    fmt: [Svf; 3],
    /// Right-channel filter for stereo samples.
    filt_r: Svf,
    /// Optional convolution send.
    send_conv: f32,
    /// LFO shape and the held value for sample-and-hold random.
    lfo_shape: LfoShape,
    lfo_rand: f32,
    /// Per-voice bitcrush state (left + right for stereo samples).
    crush_level: f32,
    crush_steps: f32,
    crush_phase: f32,
    crush_held: f32,
    crush_phase_r: f32,
    crush_held_r: f32,
    /// Per-voice chorus delay lines.
    chorus: f32,
    chorus_phase: f32,
    chorus_buf: Vec<f32>,
    chorus_pos: usize,
    chorus_phase_r: f32,
    chorus_buf_r: Vec<f32>,
    chorus_pos_r: usize,
    rng: Rng,
    t: f32,
    delay: f32,
    len: f32,
    gate_done: bool,
}

impl Voice {
    #[inline]
    fn update_pan_gains(&mut self) {
        let pan = self.pan.clamp(-1.0, 1.0);
        let angle = (pan + 1.0) * std::f32::consts::FRAC_PI_4;
        self.pan_l = angle.cos();
        self.pan_r = angle.sin();
    }

    fn silent(track: usize) -> Self {
        Self {
            active: false,
            track,
            drum: None,
            wave: Wave::Saw,
            unison: 1,
            detune: 0.0,
            fm_ratio: 2.0,
            fm_index: 0.0,
            phases: [0.0; 8],
            freq: 110.0,
            amp: 0.0,
            pan: 0.0,
            pan_l: std::f32::consts::FRAC_1_SQRT_2,
            pan_r: std::f32::consts::FRAC_1_SQRT_2,
            ratios: [1.0; 8],
            env: Adsr::new(0.005, 0.2, 0.5, 0.2),
            filt: Svf::default(),
            hp: Onepole::default(),
            cut: 2000.0,
            cut_val: 2000.0,
            cut_hold: 0,
            res: 0.2,
            fenv: 0.0,
            drive: 0.0,
            lfo_hz: 0.0,
            lfo_depth: 0.0,
            lfo_cut: 0.0,
            lfo_phase: 0.0,
            cut_set: false,
            glide_from: 0.0,
            glide_dur: 0.0,
            glide_t: 0.0,
            sample: None,
            pos: 0.0,
            step: 1.0,
            looped: false,
            sample_start: 0.0,
            sample_end: 0.0,
            send_delay: 0.0,
            send_rev: 0.0,
            fmt: [Svf::default(); 3],
            filt_r: Svf::default(),
            send_conv: 0.0,
            lfo_shape: LfoShape::Sine,
            lfo_rand: 0.0,
            crush_level: 0.0,
            crush_steps: 1.0,
            crush_phase: 0.0,
            crush_held: 0.0,
            crush_phase_r: 0.0,
            crush_held_r: 0.0,
            chorus: 0.0,
            chorus_phase: 0.0,
            chorus_buf: vec![0.0; 4096],
            chorus_pos: 0,
            chorus_phase_r: 0.0,
            chorus_buf_r: vec![0.0; 4096],
            chorus_pos_r: 0,
            rng: Rng::new(1),
            t: 0.0,
            delay: 0.0,
            len: 0.2,
            gate_done: false,
        }
    }

    #[inline]
    fn render(&mut self, sr: f32) -> (f32, f32) {
        if self.delay > 0.0 {
            self.delay -= 1.0 / sr;
            return (0.0, 0.0);
        }
        self.t += 1.0 / sr;
        // Modulation comes before the drum/sample branches so filtered breaks
        // and samples can use it too. Pitch and filter: siren, wobble, wah.
        let mut wob = 0.0;
        let mut wcut = 0.0;
        if self.lfo_depth != 0.0 || self.lfo_cut != 0.0 {
            let raw = match self.lfo_shape {
                LfoShape::Sine => fast_sin(self.lfo_phase * TAU),
                LfoShape::Tri => 1.0 - 4.0 * (self.lfo_phase - 0.5).abs(),
                LfoShape::Saw => 2.0 * self.lfo_phase - 1.0,
                LfoShape::Square => {
                    if self.lfo_phase < 0.5 {
                        1.0
                    } else {
                        -1.0
                    }
                }
                LfoShape::Random => self.lfo_rand,
            };
            wob = raw * self.lfo_depth;
            wcut = raw * self.lfo_cut;
            if self.lfo_hz > 0.0 {
                self.lfo_phase += self.lfo_hz / sr;
                if self.lfo_phase >= 1.0 {
                    self.lfo_phase -= self.lfo_phase.floor();
                    if matches!(self.lfo_shape, LfoShape::Random) {
                        self.lfo_rand = self.rng.bipolar();
                    }
                }
            }
        }
        if let Some(smp) = self.sample.clone() {
            // A sample voice still has envelope, gate and optional filter: a
            // looped break can be stuttered with `len`, and `cutoff` sweeps it.
            if !self.gate_done && self.t >= self.len {
                self.env.gate_off();
                self.gate_done = true;
            }
            if self.gate_done && self.env.is_idle() {
                self.active = false;
                return (0.0, 0.0);
            }
            let e = self.env.process(sr);
            if e <= 0.0 && self.gate_done {
                self.active = false;
                return (0.0, 0.0);
            }
            let stereo = smp.data_r.is_some();
            let len = if stereo {
                smp.data
                    .len()
                    .min(smp.data_r.as_ref().map(|r| r.len()).unwrap_or(0))
            } else {
                smp.data.len()
            };
            if len == 0 {
                self.active = false;
                return (0.0, 0.0);
            }
            let start = self.sample_start.clamp(0.0, len as f64);
            let end = self.sample_end.clamp(start, len as f64);
            if end <= start {
                self.active = false;
                return (0.0, 0.0);
            }
            if self.pos >= end {
                if self.looped {
                    let span = end - start;
                    self.pos = start + (self.pos - start) % span.max(1.0);
                } else {
                    self.active = false;
                    return (0.0, 0.0);
                }
            }
            let i = self.pos.floor().clamp(0.0, (len - 1) as f64) as usize;
            let frac = (self.pos - self.pos.floor()) as f32;
            let j = if self.pos.floor() + 1.0 < end {
                (i + 1).min(len - 1)
            } else {
                i
            };
            let mut out_l = smp.data[i] * (1.0 - frac) + smp.data[j] * frac;
            let mut out_r = if stereo {
                let r = smp.data_r.as_ref().unwrap();
                r[i] * (1.0 - frac) + r[j] * frac
            } else {
                out_l
            };
            self.pos += self.step;
            if self.cut_set {
                let cutoff = self.voice_cutoff(e, wcut);
                let (lp, _, _) = self.filt.process(out_l, cutoff, self.res, sr);
                out_l = lp;
                if stereo {
                    let (lpr, _, _) = self.filt_r.process(out_r, cutoff, self.res, sr);
                    out_r = lpr;
                } else {
                    out_r = out_l;
                }
            }
            if self.drive > 0.0 {
                out_l = crate::dsp::saturate(out_l, self.drive);
                out_r = if stereo {
                    crate::dsp::saturate(out_r, self.drive)
                } else {
                    out_l
                };
            }
            // Velocity/accent and the envelope now apply to samples too.
            let g = e * self.amp;
            if stereo {
                return self.fx_stereo(out_l * g, out_r * g, sr);
            }
            let v = self.fx(out_l * g, sr);
            return (v, v);
        }
        if let Some(d) = self.drum {
            let s = self.drum_sample(d, sr);
            if !self.cut_set {
                return (s, s);
            }
            // Only drum tracks that set `cutoff` are filtered: a lowpass on a
            // break is the oldest intro device there is, and everything else
            // keeps its raw transient.
            let cutoff = (self.cut * 2.0f32.powf(wcut)).clamp(25.0, 19000.0);
            let (lp, _, _) = self.filt.process(s, cutoff, self.res, sr);
            return (lp, lp);
        }
        if !self.gate_done && self.t >= self.len {
            self.env.gate_off();
            self.gate_done = true;
        }
        if self.gate_done && self.env.is_idle() {
            self.active = false;
            return (0.0, 0.0);
        }
        let e = self.env.process(sr);
        if e <= 0.0 && self.gate_done {
            self.active = false;
            return (0.0, 0.0);
        }

        let n = self.unison.clamp(1, 8) as usize;
        let mut acc = 0.0f32;
        // Portamento: the pitch starts at the previous note and slides here.
        let mut target = self.freq;
        if self.glide_dur > 0.0 && self.glide_from > 0.0 && self.glide_t < self.glide_dur {
            let t = (self.glide_t / self.glide_dur).clamp(0.0, 1.0);
            target = self.glide_from * (self.freq / self.glide_from).powf(t);
            self.glide_t += 1.0 / sr;
        }
        // One pitch ratio for the whole voice per sample; per-oscillator
        // detune was baked into `ratios` at spawn (no powf per unison).
        let pitch_ratio = if wob != 0.0 { midi_pitch(wob) } else { 1.0 };
        let base_dt = (target * pitch_ratio) / sr;
        for i in 0..n {
            let dt = (base_dt * self.ratios[i]).clamp(0.0, 0.49);
            let mut ph = self.phases[i] + dt;
            if ph >= 1.0 {
                ph -= 1.0;
            }
            self.phases[i] = ph;
            let v = match self.wave {
                Wave::Fm => {
                    let m = (ph * TAU * self.fm_ratio).sin();
                    (ph * TAU + self.fm_index * m * e).sin()
                }
                Wave::Noise => self.rng.bipolar(),
                w => crate::dsp::osc_sample(w, ph, dt),
            };
            acc += v;
        }
        acc /= n as f32;

        let shaped = if self.wave == Wave::Vox {
            // Formant voice: the saw source excites three vowel formants (ah).
            // `cutoff` shifts the formants (1000 = natural voice), `lfo_cut` moves them.
            let scale = if wcut == 0.0 {
                (self.cut / 1000.0).clamp(0.35, 2.5)
            } else {
                (self.cut / 1000.0).clamp(0.35, 2.5) * 2.0f32.powf(wcut)
            };
            let r = (0.55 + self.res * 0.4).clamp(0.05, 0.95);
            let (_, b1, _) = self.fmt[0].process(acc, 700.0 * scale, r, sr);
            let (_, b2, _) = self.fmt[1].process(acc, 1220.0 * scale, r * 0.9, sr);
            let (_, b3, _) = self.fmt[2].process(acc, 2600.0 * scale, r * 0.8, sr);
            (b1 + b2 * 0.7 + b3 * 0.45) * 1.5
        } else {
            let cutoff = self.voice_cutoff(e, wcut);
            let (lp, _, hp) = self.filt.process(acc, cutoff, self.res, sr);
            match self.wave {
                Wave::Noise => hp,
                _ => lp,
            }
        };
        let out = self.fx(crate::dsp::saturate(shaped, self.drive) * e * self.amp, sr);
        (out, out)
    }

    /// Per-voice post effects: bitcrush + chorus on the left/mono channel.
    /// Filter cutoff for this sample, held for 16 samples when modulated:
    /// coefficient caches already quantise it, and this avoids a powf per
    /// sample per voice for every filter-envelope track.
    #[inline]
    fn voice_cutoff(&mut self, e: f32, wcut: f32) -> f32 {
        if self.fenv == 0.0 && wcut == 0.0 {
            return self.cut.clamp(25.0, 19000.0);
        }
        if self.cut_hold == 0 {
            self.cut_val = (self.cut * 2.0f32.powf(self.fenv * e + wcut)).clamp(25.0, 19000.0);
            self.cut_hold = 15;
        } else {
            self.cut_hold -= 1;
        }
        self.cut_val
    }

    #[inline]
    fn fx(&mut self, x: f32, sr: f32) -> f32 {
        self.fx_ch(x, sr, false)
    }

    #[inline]
    fn fx_stereo(&mut self, l: f32, r: f32, sr: f32) -> (f32, f32) {
        (self.fx_ch(l, sr, false), self.fx_ch(r, sr, true))
    }

    #[inline]
    fn fx_ch(&mut self, x: f32, sr: f32, right: bool) -> f32 {
        let mut x = x;
        if self.crush_level > 0.0 {
            let rate = 1.0 - 0.9 * self.crush_level;
            let phase_ref = if right {
                &mut self.crush_phase_r
            } else {
                &mut self.crush_phase
            };
            let held_ref = if right {
                &mut self.crush_held_r
            } else {
                &mut self.crush_held
            };
            *phase_ref += rate;
            if *phase_ref >= 1.0 {
                *phase_ref -= phase_ref.floor();
                let bits = 16.0 - 13.0 * self.crush_level;
                let steps = 2.0f32.powf((bits - 1.0).max(1.0));
                *held_ref = (x * steps).round() / steps;
            }
            x = *held_ref;
        }
        let depth = self.chorus;
        if depth > 0.0 {
            let (buf, pos_ref, phase_ref) = if right {
                (
                    &mut self.chorus_buf_r,
                    &mut self.chorus_pos_r,
                    &mut self.chorus_phase_r,
                )
            } else {
                (
                    &mut self.chorus_buf,
                    &mut self.chorus_pos,
                    &mut self.chorus_phase,
                )
            };
            let n = buf.len();
            if n > 4 {
                buf[*pos_ref] = x;
                let phase = *phase_ref;
                *phase_ref += 0.37 / sr;
                if *phase_ref >= 1.0 {
                    *phase_ref -= 1.0;
                }
                let d = 0.012 + 0.008 * depth * (1.0 + fast_sin(phase * TAU)) * 0.5;
                let delay = ((d * sr) as usize).clamp(1, n - 2);
                let read = (*pos_ref + n - delay) % n;
                let wet = buf[read];
                *pos_ref = (*pos_ref + 1) % n;
                x = x * 0.7 + wet * 0.55 * depth;
            }
        }
        x
    }

    #[inline]
    fn drum_sample(&mut self, d: Drum, sr: f32) -> f32 {
        let t = self.t;
        let pitch = (self.freq / 55.0).clamp(0.25, 8.0);
        let noise = self.rng.bipolar();
        let out = match d {
            Drum::Kick => {
                let f = 48.0 * pitch + 150.0 * pitch * (-t * 34.0).exp();
                let mut ph = self.phases[0] + f / sr;
                if ph >= 1.0 {
                    ph -= 1.0;
                }
                self.phases[0] = ph;
                let body = (ph * TAU).sin() * (-t / 0.26).exp();
                let click = noise * (-t * 420.0).exp() * 0.35;
                if t > 1.2 {
                    self.active = false;
                }
                crate::dsp::saturate(body + click, 0.5 + self.drive) * self.amp * 0.85
            }
            Drum::Snare => {
                let tone = (self.phases[0] * TAU).sin() * (-t / 0.11).exp() * 0.35;
                let ph = self.phases[0] + 185.0 * pitch / sr;
                self.phases[0] = if ph >= 1.0 { ph - 1.0 } else { ph };
                let (_, bp, _) = self.filt.process(noise, 1900.0, 0.55, sr);
                let n = bp * (-t / 0.16).exp() * 1.6;
                if t > 1.0 {
                    self.active = false;
                }
                crate::dsp::saturate(tone + n, 0.2 + self.drive) * self.amp
            }
            Drum::Hat => {
                let hp = self.hp.hp(noise, 7200.0, sr) * (-t / 0.045).exp();
                if t > 0.4 {
                    self.active = false;
                }
                hp * self.amp * 1.1
            }
            Drum::OpenHat => {
                let hp = self.hp.hp(noise, 6800.0, sr) * (-t / 0.3).exp();
                if t > 1.2 {
                    self.active = false;
                }
                hp * self.amp * 0.6
            }
            Drum::Clap => {
                let burst = if t < 0.004 {
                    1.0
                } else if t < 0.012 {
                    0.35
                } else if t < 0.021 {
                    0.9
                } else {
                    (-(t - 0.021) / 0.16).exp() * 0.7
                };
                let (_, bp, _) = self.filt.process(noise, 1250.0, 0.75, sr);
                if t > 0.9 {
                    self.active = false;
                }
                bp * burst * 2.0 * self.amp
            }
            Drum::Tom => {
                let f = 85.0 * pitch + 70.0 * pitch * (-t * 12.0).exp();
                let mut ph = self.phases[0] + f / sr;
                if ph >= 1.0 {
                    ph -= 1.0;
                }
                self.phases[0] = ph;
                if t > 1.0 {
                    self.active = false;
                }
                (ph * TAU).sin() * (-t / 0.24).exp() * self.amp
            }
            Drum::Rim => {
                let tone = (self.phases[0] * TAU).sin() * (-t / 0.012).exp() * 0.5;
                let mut ph = self.phases[0] + 880.0 * pitch / sr;
                if ph >= 1.0 {
                    ph -= 1.0;
                }
                self.phases[0] = ph;
                let n = self.hp.hp(noise, 2500.0, sr) * (-t * 260.0).exp() * 0.8;
                if t > 0.2 {
                    self.active = false;
                }
                (tone + n) * self.amp
            }
            Drum::Sub => {
                let f = self.freq;
                let mut ph = self.phases[0] + f / sr;
                if ph >= 1.0 {
                    ph -= 1.0;
                }
                self.phases[0] = ph;
                if t > self.len.max(0.6) + 0.5 {
                    self.active = false;
                }
                crate::dsp::saturate((ph * TAU).sin(), 0.3)
                    * (-t / self.len.max(0.4)).exp()
                    * self.amp
            }
            Drum::Crash => {
                let hp = self.hp.hp(noise, 4200.0, sr) * (-t / 1.4).exp();
                if t > 3.0 {
                    self.active = false;
                }
                hp * self.amp * 0.45
            }
            Drum::Zap => {
                let f = 180.0 + 2400.0 * pitch * (-t * 7.0).exp();
                let mut ph = self.phases[0] + f / sr;
                if ph >= 1.0 {
                    ph -= 1.0;
                }
                self.phases[0] = ph;
                if t > 0.8 {
                    self.active = false;
                }
                crate::dsp::saturate(2.0 * ph - 1.0, 0.6) * (-t / 0.32).exp() * self.amp
            }
        };
        out
    }
}

pub struct Engine {
    pub sr: f32,
    patch: Patch,
    shared: Arc<Shared>,
    meters: Arc<Meters>,
    voices: Vec<Voice>,
    track_rt: Vec<TrackRt>,
    /// Indices of voices that were active at last spawn/render. Iterating this
    /// instead of all 256 slots keeps the per-sample mix loop cache-friendly.
    active_voices: Vec<usize>,
    clock: f64,
    time: f64,
    rng: Rng,
    delay: Delay,
    reverb: Reverb,
    /// Present when the patch sets `ir`: convolution replaces the reverb bus.
    conv: Option<ConvReverb>,
    trig_buf: Vec<Trigger>,
    amp_acc: Vec<f32>,
    meter_amp: Vec<f32>,
    hit_flag: Vec<f32>,
    /// 1024-sample mono capture for the visual spectrum/waveform.
    spec_buf: Vec<f32>,
    spec_win: Vec<f32>,
    spec_pos: usize,
    /// Arrangement "is this track on" cache, refreshed once per bar.
    arr_targets: Vec<bool>,
    arr_bar: i64,
    /// Cached master/track coefficients (constant for a patch + sample rate).
    eq_lo_k: f32,
    eq_hi_k: f32,
    comp_atk: f32,
    comp_rel: f32,
    lim_rel: f32,
    meter_phase: u32,
    seq_guard: u32,
    dc_l: Onepole,
    dc_r: Onepole,
    /// Number of voices started since the engine booted (telemetry + tests).
    pub voices_started: u64,
    /// Beat-timed parameter automation, kept across patch swaps.
    ramps: Vec<Ramp>,
    /// Per-track fader multipliers, recomputed from gain ramps every block.
    track_faders: Vec<f32>,
    /// 0/1 smoothing for the written arrangement, so a mute has no click.
    arrange_gain: Vec<f32>,
    /// Per-track sidechain depth, read from the patch each block.
    track_duck: Vec<f32>,
    /// Per-track dry sums and mix-bus FX state (shelves + compressor).
    track_l: Vec<f32>,
    track_r: Vec<f32>,
    trk_lo_l: Vec<Onepole>,
    trk_lo_r: Vec<Onepole>,
    trk_hi_l: Vec<Onepole>,
    trk_hi_r: Vec<Onepole>,
    trk_comp: Vec<f32>,
    /// Envelope of the last kick hit: drives the sidechain.
    kick_env: f32,
    kick_coef: f32,
    // Master bus: two shelves, glue, and a lookahead limiter.
    eq_lo_l: Onepole,
    eq_lo_r: Onepole,
    eq_hi_l: Onepole,
    eq_hi_r: Onepole,
    comp_gain: f32,
    lim_gain: f32,
    lim_hold: usize,
    look_l: Vec<f32>,
    look_r: Vec<f32>,
    look_pos: usize,
}

impl Engine {
    pub fn new(patch: Patch, sr: f32, shared: Arc<Shared>) -> Self {
        let meters = shared.meters();
        let n = patch.tracks.len();
        let mut track_rt = Vec::with_capacity(n);
        for t in &patch.tracks {
            track_rt.push(TrackRt {
                name: t.name.clone(),
                step_beats: t.step_beats.max(1e-4),
                step: 0,
                base_time: 0.0,
                last_deg: 0,
                last_hz: 0.0,
                rr: 0,
                cached_bar: -1,
                sel: None,
                cycle: t.len_steps().max(1),
            });
        }
        let seed = patch.seed as u32 ^ 0x51ED_2701;
        let ramps = automation_ramps(&patch);
        let conv = patch.ir.as_ref().map(|ir| {
            ConvReverb::new(&ir.data, ir.data_r.as_deref(), ir.rate, sr)
        });
        let eq_lo_k = 10f32.powf(patch.eq_low as f32 / 20.0) - 1.0;
        let eq_hi_k = 10f32.powf(patch.eq_high as f32 / 20.0) - 1.0;
        let comp_atk = (-1.0 / (sr * 0.008)).exp();
        let comp_rel = (-1.0 / (sr * 0.15)).exp();
        let lim_rel = (-1.0 / (sr * 0.06)).exp();
        let e = Self {
            sr,
            patch,
            shared,
            meters,
            voices: (0..MAX_VOICES)
                .map(|i| Voice::silent(i % n.max(1)))
                .collect(),
            track_rt,
            active_voices: Vec::with_capacity(64),
            clock: 0.0,
            time: 0.0,
            rng: Rng::new(seed),
            delay: Delay::new(sr, 1.5),
            reverb: Reverb::new(sr),
            conv,
            trig_buf: Vec::with_capacity(32),
            amp_acc: vec![0.0; n.max(1)],
            meter_amp: vec![0.0; n.max(1)],
            hit_flag: vec![0.0; n.max(1)],
            spec_buf: vec![0.0; 1024],
            spec_win: (0..1024)
                .map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / 1023.0).cos())
                .collect(),
            spec_pos: 0,
            arr_targets: vec![true; n],
            arr_bar: -1,
            eq_lo_k,
            eq_hi_k,
            comp_atk,
            comp_rel,
            lim_rel,
            meter_phase: 0,
            seq_guard: 0,
            dc_l: Onepole::default(),
            dc_r: Onepole::default(),
            voices_started: 0,
            ramps,
            track_faders: vec![1.0; n.max(1)],
            arrange_gain: vec![1.0; n.max(1)],
            track_duck: vec![0.0; n.max(1)],
            track_l: vec![0.0; n.max(1)],
            track_r: vec![0.0; n.max(1)],
            trk_lo_l: vec![Onepole::default(); n.max(1)],
            trk_lo_r: vec![Onepole::default(); n.max(1)],
            trk_hi_l: vec![Onepole::default(); n.max(1)],
            trk_hi_r: vec![Onepole::default(); n.max(1)],
            trk_comp: vec![1.0; n.max(1)],
            kick_env: 0.0,
            kick_coef: (-1.0 / (sr * 0.09)).exp(),
            eq_lo_l: Onepole::default(),
            eq_lo_r: Onepole::default(),
            eq_hi_l: Onepole::default(),
            eq_hi_r: Onepole::default(),
            comp_gain: 1.0,
            lim_gain: 1.0,
            lim_hold: 0,
            look_l: vec![0.0; (sr as usize / 200).max(8)],
            look_r: vec![0.0; (sr as usize / 200).max(8)],
            look_pos: 0,
        };
        e.publish_meta();
        e
    }

    pub fn meters(&self) -> Arc<Meters> {
        self.meters.clone()
    }

    pub fn patch(&self) -> &Patch {
        &self.patch
    }

    pub fn position(&self) -> (f32, f32, f32) {
        (self.meters.bar(), self.meters.beat(), self.time as f32)
    }

    /// Renders one stereo frame.
    pub fn next_stereo(&mut self) -> (f32, f32) {
        self.next_stereo_into(None)
    }

    /// Same frame, but also reporting each track's contribution, for stems.
    pub fn next_stereo_collect(&mut self, stems: &mut Vec<(usize, f32, f32)>) -> (f32, f32) {
        stems.clear();
        self.next_stereo_into(Some(stems))
    }

    fn next_stereo_into(&mut self, mut stems: Option<&mut Vec<(usize, f32, f32)>>) -> (f32, f32) {
        let pending = self
            .shared
            .pending
            .try_lock()
            .ok()
            .and_then(|mut g| g.take());
        if let Some(p) = pending {
            self.adopt(p);
        }
        // Cued changes land on the bar line, not whenever the message arrived.
        let bar = self.clock / 4.0;
        let due = self.shared.cue.try_lock().ok().and_then(|mut g| {
            let ready = g.as_ref().map(|(_, at)| bar >= *at).unwrap_or(false);
            if ready { g.take() } else { None }
        });
        if let Some((p, _)) = due {
            self.adopt(p);
        }
        if self.shared.hush.swap(false, Ordering::Relaxed) {
            self.hush();
        }
        self.accept_ramps();
        // The sidechain envelope decays every sample; kicks re-arm it.
        self.kick_env *= self.kick_coef;
        if self.meter_phase == 0 {
            self.update_faders();
        }

        let spb = 60.0 / self.patch.bpm;
        let dt = 1.0 / (self.sr as f64 * spb);
        self.clock += dt;
        self.time += 1.0 / self.sr as f64;

        self.schedule(spb);
        self.seq_guard = 0;

        let n_tracks = self.patch.tracks.len();
        let mut l = 0.0f32;
        let mut r = 0.0f32;
        let mut send_d = 0.0f32;
        let mut send_r = 0.0f32;
        let mut send_c = 0.0f32;
        if self.track_l.len() < n_tracks {
            self.track_l.resize(n_tracks, 0.0);
            self.track_r.resize(n_tracks, 0.0);
            self.trk_lo_l.resize(n_tracks, Onepole::default());
            self.trk_lo_r.resize(n_tracks, Onepole::default());
            self.trk_hi_l.resize(n_tracks, Onepole::default());
            self.trk_hi_r.resize(n_tracks, Onepole::default());
            self.trk_comp.resize(n_tracks, 1.0);
        }
        for x in self.track_l[..n_tracks].iter_mut() {
            *x = 0.0;
        }
        for x in self.track_r[..n_tracks].iter_mut() {
            *x = 0.0;
        }
        let mut ai = 0usize;
        while ai < self.active_voices.len() {
            let i = self.active_voices[ai];
            if !self.voices[i].active {
                self.active_voices.swap_remove(ai);
                continue;
            }
            let (vl, vr) = self.voices[i].render(self.sr);
            if !vl.is_finite() || !vr.is_finite() {
                self.voices[i].active = false;
                self.active_voices.swap_remove(ai);
                continue;
            }
            let stereo = self.voices[i]
                .sample
                .as_ref()
                .map(|s| s.is_stereo())
                .unwrap_or(false);
            let v = &self.voices[i];
            let ti = v.track.min(n_tracks.saturating_sub(1));
            let duck = 1.0 - self.track_duck.get(ti).copied().unwrap_or(0.0) * self.kick_env;
            let fader = self.track_faders.get(ti).copied().unwrap_or(1.0);
            let arr = self.arrange_gain.get(ti).copied().unwrap_or(1.0);
            let duck_gain = duck.clamp(0.0, 1.0);
            let pan = v.pan.clamp(-1.0, 1.0);
            let (sl, sr, mono) = if stereo {
                let g = vl * fader * arr * duck_gain;
                let gr = vr * fader * arr * duck_gain;
                let (bl, br) = if pan > 0.0 {
                    (1.0 - pan, 1.0)
                } else {
                    (1.0, 1.0 + pan)
                };
                (g * bl, gr * br, (g + gr) * 0.5)
            } else {
                // Keep the historical mono arithmetic order; pan gains are
                // cached on the voice instead of computing sin/cos per sample.
                let s = vl * fader * arr * duck_gain;
                (s * self.voices[i].pan_l, s * self.voices[i].pan_r, s)
            };
            if let Some(list) = stems.as_mut() {
                list.push((ti, sl, sr));
            }
            let needs_fx = {
                let pp = &self.patch.tracks[ti].params;
                pp.eq_low.abs() > 1e-4 || pp.eq_high.abs() > 1e-4 || pp.comp > 0.001
            };
            if needs_fx && ti < self.track_l.len() {
                self.track_l[ti] += sl;
                self.track_r[ti] += sr;
            } else {
                l += sl;
                r += sr;
            }
            send_d += mono * v.send_delay;
            send_r += mono * v.send_rev;
            send_c += mono * v.send_conv;
            if ti < self.amp_acc.len() {
                self.amp_acc[ti] += mono.abs();
            }
            if self.voices[i].active {
                ai += 1;
            } else {
                self.active_voices.swap_remove(ai);
            }
        }

        // Per-track mix bus: shelves and a gentle compressor, then sum.
        for ti in 0..n_tracks {
            let mut lft = self.track_l[ti];
            let mut rgt = self.track_r[ti];
            if lft == 0.0 && rgt == 0.0 {
                continue;
            }
            let p = &self.patch.tracks[ti].params;
            if !(p.eq_low.abs() > 1e-4 || p.eq_high.abs() > 1e-4 || p.comp > 0.001) {
                continue;
            }
            if p.eq_low.abs() > 1e-4 || p.eq_high.abs() > 1e-4 {
                let lo_k = if p.eq_low.abs() > 1e-4 {
                    10f32.powf(p.eq_low / 20.0) - 1.0
                } else {
                    0.0
                };
                let hi_k = if p.eq_high.abs() > 1e-4 {
                    10f32.powf(p.eq_high / 20.0) - 1.0
                } else {
                    0.0
                };
                let low = lft - self.trk_lo_l[ti].hp(lft, 120.0, self.sr);
                let high = self.trk_hi_l[ti].hp(lft, 8000.0, self.sr);
                lft += low * lo_k + high * hi_k;
                let low = rgt - self.trk_lo_r[ti].hp(rgt, 120.0, self.sr);
                let high = self.trk_hi_r[ti].hp(rgt, 8000.0, self.sr);
                rgt += low * lo_k + high * hi_k;
            }
            if p.comp > 0.001 {
                let det = lft.abs().max(rgt.abs());
                let thr = 0.22;
                let target = if det > thr { (thr / det).sqrt() } else { 1.0 };
                let atk = self.comp_atk;
                let rel = self.comp_rel;
                let cg = &mut self.trk_comp[ti];
                let coef = if target < *cg { atk } else { rel };
                *cg = target + (*cg - target) * coef;
                let gcomp = 1.0 - p.comp * (1.0 - *cg);
                let makeup = 1.0 + p.comp * 0.35;
                lft *= gcomp * makeup;
                rgt *= gcomp * makeup;
            }
            l += lft;
            r += rgt;
        }

        // Buses: syncable delay, algorithmic reverb send and convolution send.
        let delay_beats = self.patch.delay_sync.unwrap_or(0.1875);
        let delay_time = (delay_beats * spb) as f32;
        let (dl, dr) = self
            .delay
            .process(send_d * 0.6, send_d * 0.6, delay_time, 0.45, self.sr);
        l += dl * 0.5;
        r += dr * 0.5;
        let (rl, rr) = self.reverb.process(send_r * 0.5, send_r * 0.5);
        l += rl;
        r += rr;
        if let Some(conv) = self.conv.as_mut() {
            let (cl, cr) = conv.process(send_c * 0.5, send_c * 0.5);
            l += cl;
            r += cr;
        }

        let muted = self.shared.muted.load(Ordering::Relaxed);
        let mut master = self.patch.master as f32;
        for r in &self.ramps {
            if r.param == Param::Master && r.track.is_none() && r.is_active(self.clock) {
                master = r.value_at(self.clock);
            }
        }
        // 0.5 keeps summed voices out of the limiter; master is the user's fader.
        let master = if muted { 0.0 } else { master * 0.55 };
        // A silenced engine should look silent on the meters too.
        if muted {
            for a in self.amp_acc.iter_mut() {
                *a = 0.0;
            }
        }
        let (l, r) = self.master_stage(l, r, master);
        // Keep a short post-master mono buffer for the visual spectrum. This
        // only reads the audio: the samples returned are unchanged.
        if self.spec_pos < self.spec_buf.len() {
            self.spec_buf[self.spec_pos] = (l + r) * 0.5;
            self.spec_pos += 1;
        }
        if self.spec_pos >= self.spec_buf.len() {
            self.analyze_spectrum();
            self.spec_pos = 0;
        }

        self.meter_phase += 1;
        if self.meter_phase >= 64 {
            self.meter_phase = 0;
            self.publish_levels();
        }
        (l, r)
    }

    /// Master bus: gain, two shelves, DC block, glue compression, and a
    /// lookahead limiter. The limiter is what makes the output safe to hand to
    /// anyone: peaks are held at `ceiling` instead of being squashed by tanh.
    fn master_stage(&mut self, l: f32, r: f32, master: f32) -> (f32, f32) {
        let mut l = l * master;
        let mut r = r * master;
        let sr = self.sr;

        // Shelves: split with one-pole high-passes, then recombine.
        let lo_k = self.eq_lo_k;
        let hi_k = self.eq_hi_k;
        if lo_k.abs() > 1e-4 || hi_k.abs() > 1e-4 {
            for (x, lo, hi) in [
                (&mut l, &mut self.eq_lo_l, &mut self.eq_hi_l),
                (&mut r, &mut self.eq_lo_r, &mut self.eq_hi_r),
            ] {
                let low = *x - lo.hp(*x, 120.0, sr);
                let high = hi.hp(*x, 8000.0, sr);
                *x += low * lo_k + high * hi_k;
            }
        }

        // DC before the detector, or a tiny offset moves the whole compressor.
        l = self.dc_l.hp(l, 18.0, sr);
        r = self.dc_r.hp(r, 18.0, sr);

        let glue = self.patch.glue.clamp(0.0, 1.0);
        if glue > 0.001 {
            let det = l.abs().max(r.abs());
            let thr = 0.18; // ≈ -15 dBFS
            let target = if det > thr { (thr / det).sqrt() } else { 1.0 };
            let coef = if target < self.comp_gain {
                self.comp_atk
            } else {
                self.comp_rel
            };
            self.comp_gain = target + (self.comp_gain - target) * coef;
            let g = 1.0 - glue * (1.0 - self.comp_gain);
            let makeup = 1.0 + glue * 0.35;
            l *= g * makeup;
            r *= g * makeup;
        }

        let ceil = self.patch.ceiling.clamp(0.5, 1.0);
        let n = self.look_l.len();
        if n > 0 {
            // Look-ahead peak limiter: decide the gain from the loudest sample
            // in the whole look-ahead window (including this one), then apply it
            // to the sample leaving the window. Scanning a few milliseconds of
            // peaks here is cheap and means the gain is already down before the
            // transient arrives, instead of clamping the transient after the fact.
            let mut peak = l.abs().max(r.abs());
            for i in 0..n {
                peak = peak.max(self.look_l[i].abs()).max(self.look_r[i].abs());
            }
            let want = if peak > ceil { ceil / peak } else { 1.0 };
            if want < self.lim_gain {
                self.lim_gain = want;
                // Hold this gain for a whole look-ahead window so the shape of
                // the transient passes through untouched instead of every
                // sample in the peak being pushed up to the ceiling.
                self.lim_hold = n;
            } else if self.lim_hold > 0 {
                self.lim_hold -= 1;
            } else if want > self.lim_gain {
                self.lim_gain += (want - self.lim_gain) * (1.0 - self.lim_rel);
            }
            let dl = self.look_l[self.look_pos];
            let dr = self.look_r[self.look_pos];
            self.look_l[self.look_pos] = l;
            self.look_r[self.look_pos] = r;
            self.look_pos = (self.look_pos + 1) % n;
            l = dl * self.lim_gain;
            r = dr * self.lim_gain;
        }
        (l.clamp(-ceil, ceil), r.clamp(-ceil, ceil))
    }

    fn schedule(&mut self, spb: f64) {
        let n_tracks = self.patch.tracks.len().min(self.track_rt.len());
        let bar = self.clock / 4.0;
        let bar_i = bar.floor() as i64;
        for ti in 0..n_tracks {
            // Arrangement lookups are per-bar, not per-sample. Scanning the
            // arrangement and comparing track names 48 000 times a second was
            // a dominant CPU cost on large patches.
            if self.track_rt[ti].cached_bar != bar_i {
                let (sel, cycle) = {
                    let trk = &self.patch.tracks[ti];
                    let sel = self
                        .patch
                        .variant_at(&trk.name, bar)
                        .map(|v| v.saturating_sub(1));
                    let cycle = trk.variant_len(sel).max(1);
                    (sel, cycle)
                };
                let rt = &mut self.track_rt[ti];
                rt.cached_bar = bar_i;
                rt.sel = sel;
                rt.cycle = cycle;
            }
            // Fast path: is the next step due? This runs per sample, so it must
            // stay to a few float comparisons and no pattern or arrangement work.
            let due = {
                let trk = &self.patch.tracks[ti];
                let rt = &self.track_rt[ti];
                let step_beats = rt.step_beats.max(1e-4);
                let swing = trk.swing.unwrap_or(self.patch.swing);
                let idx = rt.step;
                let swing_off = if idx % 2 == 1 {
                    (swing - 0.5) * 2.0 * step_beats
                } else {
                    0.0
                };
                let when = rt.base_time + idx as f64 * step_beats + swing_off;
                when <= self.clock
            };
            if !due {
                continue;
            }
            self.trig_buf.clear();
            for _ in 0..128 {
                let cycle = self.track_rt[ti].cycle;
                if self.track_rt[ti].step >= cycle {
                    let sb = self.track_rt[ti].step_beats.max(1e-4);
                    let rt = &mut self.track_rt[ti];
                    rt.step = 0;
                    rt.base_time += cycle as f64 * sb;
                }
                let step_beats = self.track_rt[ti].step_beats.max(1e-4);
                let trk = &self.patch.tracks[ti];
                let swing = trk.swing.unwrap_or(self.patch.swing);
                let idx = self.track_rt[ti].step;
                let swing_off = if idx % 2 == 1 {
                    (swing - 0.5) * 2.0 * step_beats
                } else {
                    0.0
                };
                let when = self.track_rt[ti].base_time + idx as f64 * step_beats + swing_off;
                if when > self.clock {
                    break;
                }
                let sel = self.track_rt[ti].sel;
                let step = trk.variant_step(sel, idx);
                let note = trk.variant_note(sel, idx);
                self.track_rt[ti].step += 1;
                if !step.on {
                    continue;
                }
                let chance = trk.chance;
                let humanize = trk.humanize;
                if chance < 1.0 && self.rng.unipolar() > chance {
                    continue;
                }
                let deg = match note {
                    NoteStep::Deg(d) => {
                        self.track_rt[ti].last_deg = d;
                        d
                    }
                    NoteStep::Hold => self.track_rt[ti].last_deg,
                    NoteStep::Rest => {
                        if trk.params.drum.is_none() {
                            continue;
                        } else {
                            0
                        }
                    }
                };
                let jitter = if humanize > 0.0 {
                    (self.rng.bipolar() * humanize / 1000.0).clamp(-0.05, 0.05)
                } else {
                    0.0
                };
                let vel = if trk.vel.is_empty() {
                    1.0
                } else {
                    trk.vel[idx % trk.vel.len()]
                };
                let slice = if !trk.slices.is_empty() {
                    trk.slices[idx % trk.slices.len()].max(0) as usize
                } else if trk.params.sample_cuts.len() >= 2 {
                    idx % (trk.params.sample_cuts.len() - 1)
                } else if trk.params.slice_count > 0 {
                    idx % trk.params.slice_count.max(1) as usize
                } else {
                    0
                };
                let rr = self.track_rt[ti].rr;
                self.track_rt[ti].rr = rr.wrapping_add(1);
                self.trig_buf.push(Trigger {
                    track: ti,
                    deg,
                    accent: step.accent * vel,
                    delay_s: jitter,
                    slice,
                    rr,
                });
                if ti < self.hit_flag.len() {
                    self.hit_flag[ti] = 1.0;
                }
            }
            for k in 0..self.trig_buf.len() {
                let tr = self.trig_buf[k];
                self.spawn(tr, spb);
            }
        }
        self.seq_guard = self.seq_guard.saturating_add(1);
    }

    fn spawn(&mut self, tr: Trigger, spb: f64) {
        let n_tracks = self.patch.tracks.len();
        if n_tracks == 0 {
            return;
        }
        let ti = tr.track.min(n_tracks - 1);
        let trk = &self.patch.tracks[ti];
        let p = &trk.params;
        let scale = self.patch.scale;
        let root = self.patch.root_hz as f32;

        let mut ivs = [0i32; 8];
        let niv = if trk.chord.is_empty() {
            ivs[0] = 0;
            1
        } else {
            let mut n = 0;
            for (k, iv) in trk.chord.iter().take(8).enumerate() {
                ivs[k] = *iv;
                n = k + 1;
            }
            n
        };

        let len_beats = p.len.unwrap_or(trk.step_beats * 0.9);
        let glide_from = if p.glide > 0.0 {
            self.track_rt.get(ti).map(|r| r.last_hz).unwrap_or(0.0)
        } else {
            0.0
        };
        let sample = if p.samples.is_empty() {
            None
        } else {
            Some(p.samples[tr.rr % p.samples.len()].clone())
        };
        let is_sample = sample.is_some();
        let mut last_hz = 0.0;
        if (p.drum == Some(Drum::Kick) || p.pump) && self.kick_env < 1.0 {
            // The sidechain key: every kick (synth or sampled with `pump 1`)
            // re-arms the duck envelope.
            self.kick_env = 1.0;
        }

        for k in 0..niv {
            let vidx = self.pick_voice();
            let drum = p.drum;
            let semis = if drum.is_some() {
                p.pitch
            } else {
                scale.semitone(tr.deg) as f32 + ivs[k] as f32 + p.pitch
            };
            let freq = (root * midi_pitch(semis)).clamp(8.0, 18000.0);
            let seed = self.rng.next_u32() | 1;
            let phases: [f32; 8] = std::array::from_fn(|_| self.rng.unipolar());
            let was_active = self.voices[vidx].active;
            let v = &mut self.voices[vidx];
            v.active = true;
            if !was_active {
                self.active_voices.push(vidx);
            }
            self.voices_started += 1;
            v.track = ti;
            v.drum = drum;
            v.wave = p.wave;
            v.unison = p.unison;
            v.detune = p.detune;
            v.fm_ratio = p.fm_ratio;
            v.fm_index = p.fm_index;
            v.phases = phases;
            v.freq = freq;
            // Velocity only: the track's gain is applied on the mix bus, from
            // the patch or a live ramp, so held notes follow fades exactly.
            v.amp = tr.accent;
            v.pan = p.pan;
            v.update_pan_gains();
            {
                let n = p.unison.clamp(1, 8) as usize;
                for i in 0..8 {
                    v.ratios[i] = if i < n && n > 1 {
                        let spread = p.detune * (i as f32 / (n - 1) as f32 - 0.5) * 2.0;
                        midi_pitch(spread)
                    } else {
                        1.0
                    };
                }
            }
            v.unison = p.unison;
            v.detune = p.detune;
            v.cut = p.cutoff;
            v.cut_val = p.cutoff;
            v.cut_hold = 0;
            v.res = p.res;
            v.fenv = p.fenv;
            v.drive = p.drive;
            v.lfo_hz = p.lfo;
            v.lfo_depth = p.lfo_depth;
            v.lfo_cut = p.lfo_cut;
            v.lfo_phase = self.rng.unipolar();
            v.lfo_shape = p.lfo_shape;
            v.lfo_rand = phases[3] * 2.0 - 1.0;
            v.cut_set = p.cut_set;
            v.sample = sample.clone();
            v.looped = p.loop_sample;
            v.sample_start = 0.0;
            v.sample_end = 0.0;
            v.pos = 0.0;
            v.step = 1.0;
            if let Some(smp) = &sample {
                let total = smp.data.len() as f64;
                let off = p.sample_offset.clamp(0.0, 1.0) as f64 * total;
                let span = (p.sample_span.clamp(0.001, 1.0) as f64 * total)
                    .min((total - off).max(1.0))
                    .max(1.0);
                let (start, end) = if p.sample_cuts.len() >= 2 {
                    let nc = p.sample_cuts.len() - 1;
                    let si = tr.slice % nc;
                    let a = p.sample_cuts[si].clamp(0.0, 1.0) as f64;
                    let b = p.sample_cuts[si + 1].clamp(0.0, 1.0) as f64;
                    let s0 = off + span * a;
                    let s1 = off + span * b;
                    (s0, s1.max(s0 + 1.0).min(total))
                } else {
                    let nslices = p.slice_count.max(1) as usize;
                    let each = span / nslices as f64;
                    let si = tr.slice % nslices;
                    let s0 = off + si as f64 * each;
                    (s0, (s0 + each).min(total).max(s0 + 1.0))
                };
                v.sample_start = start;
                v.sample_end = end;
                v.pos = start;
                v.step = (smp.rate / self.sr) as f64 * midi_pitch(semis) as f64;
            }
            v.glide_from = glide_from;
            v.glide_dur = p.glide;
            v.glide_t = 0.0;
            last_hz = freq;
            v.send_delay = p.send_delay;
            v.send_rev = p.send_rev;
            v.send_conv = p.send_conv;
            // Samples play transparently by default; an explicit ADSR shapes them.
            v.env = if is_sample && !p.env_set {
                Adsr::new(0.0005, 0.001, 1.0, 0.02)
            } else {
                Adsr::new(p.attack, p.decay, p.sustain, p.release)
            };
            v.env.gate_on();
            v.filt = Svf::default();
            v.filt_r = Svf::default();
            v.hp = Onepole::default();
            v.fmt = [Svf::default(); 3];
            v.crush_level = p.crush;
            v.crush_steps = if p.crush > 0.0 {
                let bits = 16.0 - 13.0 * p.crush.clamp(0.0, 1.0);
                2.0f32.powf((bits - 1.0).max(1.0))
            } else {
                1.0
            };
            v.crush_phase = 0.0;
            v.crush_held = 0.0;
            v.crush_phase_r = 0.0;
            v.crush_held_r = 0.0;
            v.chorus = p.chorus;
            v.chorus_phase = self.rng.unipolar();
            v.chorus_phase_r = phases[2];
            if p.chorus > 0.0 {
                v.chorus_buf.iter_mut().for_each(|s| *s = 0.0);
                v.chorus_buf_r.iter_mut().for_each(|s| *s = 0.0);
                v.chorus_pos = 0;
                v.chorus_pos_r = 0;
            }
            v.rng = Rng::new(seed);
            v.t = 0.0;
            v.delay = tr.delay_s;
            // A one-shot sample plays to its end unless `len` or `loop 1` asks
            // for a gate; looped samples are gated by the note length.
            v.len = if is_sample && p.len.is_none() && !p.loop_sample {
                f32::INFINITY
            } else {
                (len_beats * spb) as f32
            };
            v.gate_done = false;

            // Automation wins over the patch for the life of a ramp.
            for r in &self.ramps {
                // A ramp with no track name targets every track (that is how
                // `automate` writes a global move).
                if !r.is_active(self.clock)
                    || !(r.track.is_none() || r.track.as_deref() == Some(trk.name.as_str()))
                {
                    continue;
                }
                let val = r.value_at(self.clock);
                match r.param {
                    // Gains are mix-time faders (see `update_faders`), so a
                    // fade stays smooth even on a note held across it.
                    Param::Gain => {}
                    Param::Cutoff => {
                        v.cut = val;
                        v.cut_val = val;
                        v.cut_hold = 0;
                        v.cut_set = true;
                    }
                    Param::Res => v.res = val.clamp(0.0, 1.0),
                    Param::Pan => {
                        v.pan = val.clamp(-1.0, 1.0);
                        v.update_pan_gains();
                    }
                    Param::Fenv => v.fenv = val,
                    Param::SendDelay => v.send_delay = val.clamp(0.0, 1.0),
                    Param::SendRev => v.send_rev = val.clamp(0.0, 1.0),
                    Param::SendConv => v.send_conv = val.clamp(0.0, 1.0),
                    Param::Lfo => v.lfo_hz = val.clamp(0.0, 20.0),
                    Param::LfoDepth => v.lfo_depth = val.clamp(-24.0, 24.0),
                    Param::LfoCut => v.lfo_cut = val.clamp(0.0, 6.0),
                    Param::Drive => v.drive = val.clamp(0.0, 8.0),
                    Param::Glide => v.glide_dur = val.clamp(0.0, 2.0),
                    Param::Pitch => {
                        let semis = semis + val;
                        v.freq = (root * midi_pitch(semis)).clamp(8.0, 18000.0);
                        if let Some(smp) = &v.sample {
                            v.step = (smp.rate / self.sr) as f64 * midi_pitch(semis) as f64;
                        }
                    }
                    Param::Crush => {
                        let lvl = val.clamp(0.0, 1.0);
                        v.crush_level = lvl;
                        v.crush_steps = if lvl > 0.0 {
                            let bits = 16.0 - 13.0 * lvl;
                            2.0f32.powf((bits - 1.0).max(1.0))
                        } else {
                            1.0
                        };
                    }
                    Param::Chorus => {
                        if v.chorus <= 0.0 && val > 0.0 {
                            v.chorus_buf.iter_mut().for_each(|s| *s = 0.0);
                            v.chorus_buf_r.iter_mut().for_each(|s| *s = 0.0);
                            v.chorus_pos = 0;
                            v.chorus_pos_r = 0;
                        }
                        v.chorus = val.clamp(0.0, 1.0);
                    }
                    Param::Master => {}
                }
            }
        }
        if last_hz > 0.0 {
            if let Some(rt) = self.track_rt.get_mut(ti) {
                rt.last_hz = last_hz;
            }
        }
    }

    /// Pulls in ramps scheduled by the agent and forgets finished ones.
    fn accept_ramps(&mut self) {
        let incoming = self
            .shared
            .pending_ramps
            .try_lock()
            .ok()
            .map(|mut g| std::mem::take(&mut *g))
            .filter(|list| !list.is_empty());
        if let Some(list) = incoming {
            for r in list {
                // Only overlapping ramps are superseded: a newer sweep wins,
                // but a sequence of abutting ramps (fade out, hold, fade in)
                // survives intact.
                self.ramps.retain(|old| {
                    !(old.track == r.track
                        && old.param == r.param
                        && old.start < r.end
                        && r.start < old.end)
                });
                self.ramps.push(r);
            }
            if let Ok(mut g) = self.shared.ramps.lock() {
                *g = self.ramps.clone();
            }
        }
        if !self.ramps.is_empty() {
            let cutoff = self.clock - 2.0;
            if self.ramps.iter().any(|r| r.end < cutoff) {
                self.ramps.retain(|r| r.end >= cutoff);
            }
        }
    }

    /// Track gain lives on the mix bus: either the patch's value or a live
    /// ramp, whichever is active. That makes fades continuous and independent
    /// of when a voice happened to start.
    fn update_faders(&mut self) {
        // These are per-track and the patch can grow at any time (a cue, the
        // agent, the critic's fill). Size every one of them before indexing:
        // an unchecked index here panics inside the audio callback, and a
        // panic there aborts the process.
        let n = self.patch.tracks.len();
        if self.track_faders.len() != n {
            self.track_faders.resize(n, 1.0);
        }
        if self.track_duck.len() != n {
            self.track_duck.resize(n, 0.0);
        }
        if self.arrange_gain.len() != n {
            self.arrange_gain.resize(n, 1.0);
        }
        if self.track_l.len() != n {
            self.track_l.resize(n, 0.0);
            self.track_r.resize(n, 0.0);
            self.trk_lo_l.resize(n, Onepole::default());
            self.trk_lo_r.resize(n, Onepole::default());
            self.trk_hi_l.resize(n, Onepole::default());
            self.trk_hi_r.resize(n, Onepole::default());
            self.trk_comp.resize(n, 1.0);
        }
        // Arrangement membership only changes on bar lines; scanning the
        // arrangement per track every 64 samples is pure overhead otherwise.
        let bar = self.clock / 4.0;
        let bar_i = bar.floor() as i64;
        if self.arr_targets.len() != n {
            self.arr_targets.resize(n, true);
            self.arr_bar = -1;
        }
        if self.arr_bar != bar_i {
            self.arr_bar = bar_i;
            for i in 0..n {
                let name = self.patch.tracks[i].name.as_str();
                self.arr_targets[i] = self.patch.arranged(name, bar);
            }
        }
        for i in 0..n {
            let name = self.patch.tracks[i].name.as_str();
            let mut g = self.patch.tracks[i].params.gain;
            for r in &self.ramps {
                if r.param == Param::Gain
                    && (r.track.is_none() || r.track.as_deref() == Some(name))
                    && r.is_active(self.clock)
                {
                    g = r.value_at(self.clock);
                }
            }
            self.track_faders[i] = g.clamp(0.0, 4.0);
            self.track_duck[i] = self.patch.tracks[i].params.duck.clamp(0.0, 1.0);

            // Written arrangement: on or off, smoothed over ~40 ms.
            let target = if self.arr_targets[i] { 1.0 } else { 0.0 };
            self.arrange_gain[i] += (target - self.arrange_gain[i]) * 0.03;
            if self.arrange_gain[i] < 0.0005 && target == 0.0 {
                self.arrange_gain[i] = 0.0;
            }
        }
    }

    fn pick_voice(&self) -> usize {
        if let Some(i) = self.voices.iter().position(|v| !v.active) {
            return i;
        }
        let mut best = 0;
        let mut best_level = f32::MAX;
        for (i, v) in self.voices.iter().enumerate() {
            if v.env.level < best_level {
                best_level = v.env.level;
                best = i;
            }
        }
        best
    }

    /// Swaps in a new patch without restarting the music. Each track keeps its
    /// place in the bar and in its own pattern: restarting every track on the
    /// same step sounds like the whole band flamming on the downbeat, and
    /// resetting the step index jumps the melody's position in the phrase.
    fn adopt(&mut self, patch: Patch) {
        let mut rt = Vec::with_capacity(patch.tracks.len());
        for t in patch.tracks.iter() {
            let s = t.step_beats.max(1e-4);
            let cycle = t.len_steps().max(1);
            let old = self.track_rt.iter().find(|r| r.name == t.name);
            // Absolute time of the step this track would fire next.
            let next = old
                .map(|r| r.base_time + r.step as f64 * r.step_beats)
                .unwrap_or(self.clock)
                .max(self.clock);
            // Snap that moment to the (possibly new) step grid, then express it
            // as base + step so the scheduler fires it exactly once.
            let k = (next / s - 1e-6).ceil() as i64;
            let step = k.rem_euclid(cycle as i64) as usize;
            rt.push(TrackRt {
                name: t.name.clone(),
                step_beats: s,
                step,
                base_time: (k - step as i64) as f64 * s,
                last_deg: old.map(|r| r.last_deg).unwrap_or(0),
                last_hz: old.map(|r| r.last_hz).unwrap_or(0.0),
                rr: old.map(|r| r.rr).unwrap_or(0),
                cached_bar: -1,
                sel: None,
                cycle,
            });
        }
        self.track_rt = rt;
        self.arr_bar = -1;
        let names: Vec<String> = patch.tracks.iter().map(|t| t.name.clone()).collect();
        let n = names.len().max(1);
        self.amp_acc = vec![0.0; n];
        self.meter_amp = vec![0.0; n];
        self.hit_flag = vec![0.0; n];
        for x in self.spec_buf.iter_mut() {
            *x = 0.0;
        }
        self.spec_pos = 0;
        let meters = Arc::new(Meters::new(names));
        self.arrange_gain = vec![1.0; n];
        self.track_faders = vec![1.0; n];
        self.track_duck = vec![0.0; n];
        self.track_l = vec![0.0; n];
        self.track_r = vec![0.0; n];
        self.trk_lo_l = vec![Onepole::default(); n];
        self.trk_lo_r = vec![Onepole::default(); n];
        self.trk_hi_l = vec![Onepole::default(); n];
        self.trk_hi_r = vec![Onepole::default(); n];
        self.trk_comp = vec![1.0; n];
        if let Ok(mut g) = self.shared.meters.lock() {
            *g = meters.clone();
        }
        self.meters = meters;
        // A new song brings its own moves; old ones would be absolute beats
        // from another arrangement. The same goes for a convolution IR.
        self.ramps = automation_ramps(&patch);
        self.conv = patch.ir.as_ref().map(|ir| {
            ConvReverb::new(&ir.data, ir.data_r.as_deref(), ir.rate, self.sr)
        });
        // Keep the shared view in step: the UI and the cue/scene logic read it.
        if let Ok(mut slot) = self.shared.patch.lock() {
            *slot = Some(patch.clone());
        }
        let sr = self.sr;
        self.eq_lo_k = 10f32.powf(patch.eq_low as f32 / 20.0) - 1.0;
        self.eq_hi_k = 10f32.powf(patch.eq_high as f32 / 20.0) - 1.0;
        self.comp_atk = (-1.0 / (sr * 0.008)).exp();
        self.comp_rel = (-1.0 / (sr * 0.15)).exp();
        self.lim_rel = (-1.0 / (sr * 0.06)).exp();
        self.patch = patch;
        self.shared.swaps.fetch_add(1, Ordering::Relaxed);
        self.publish_meta();
    }

    /// Runs cheap Goertzel transforms over the 1024-sample capture: 32
    /// log-spaced bands and a 32-point waveform, both normalised for the UI.
    fn analyze_spectrum(&self) {
        let n = self.spec_buf.len();
        let sr = self.sr;
        let win_sum: f32 = self.spec_win.iter().sum();
        for b in 0..BANDS {
            let t = b as f32 / (BANDS - 1) as f32;
            let f = 35.0 * (16_000.0f32 / 35.0).powf(t);
            let w = std::f32::consts::TAU * f / sr;
            let coeff = 2.0 * w.cos();
            let (mut s1, mut s2) = (0.0f32, 0.0f32);
            for i in 0..n {
                let x = self.spec_buf[i] * self.spec_win[i];
                let s0 = x + coeff * s1 - s2;
                s2 = s1;
                s1 = s0;
            }
            let power = (s1 * s1 + s2 * s2 - coeff * s1 * s2).max(0.0);
            let mag = power.sqrt() * 2.0 / win_sum.max(1e-6);
            let db = 20.0 * mag.max(1e-6).log10();
            let norm = ((db + 58.0) / 58.0).clamp(0.0, 1.0);
            let prev = Meters::get_f32(&self.meters.bands[b]);
            Meters::set_f32(&self.meters.bands[b], prev * 0.42 + norm * 0.58);
        }
        let step = (n / WAVE).max(1);
        for i in 0..WAVE {
            let v = (self.spec_buf[(i * step).min(n - 1)] * 2.2).clamp(-1.0, 1.0);
            Meters::set_f32(&self.meters.wave[i], v * 0.5 + 0.5);
        }
    }

    fn publish_meta(&self) {
        let bar = (self.clock / 4.0) as f32;
        let beat = (self.clock % 4.0) as f32;
        Meters::set_f32(&self.meters.bar, bar);
        Meters::set_f32(&self.meters.beat, beat);
        Meters::set_f32(&self.meters.time, self.time as f32);
        Meters::set_f32(&self.meters.bpm, self.patch.bpm as f32);
    }

    fn publish_levels(&mut self) {
        for i in 0..self.amp_acc.len().min(self.meters.amps.len()) {
            let raw = (self.amp_acc[i] / 64.0).min(1.5);
            self.meter_amp[i] = self.meter_amp[i] * 0.82 + raw * 0.18;
            Meters::set_f32(&self.meters.amps[i], self.meter_amp[i]);
            self.amp_acc[i] = 0.0;
            // Hits decay here, on the audio thread, so they glow for ~90 ms
            // even when no visual client is connected.
            let prev = Meters::get_f32(&self.meters.hits[i]);
            let hit = self.hit_flag[i];
            Meters::set_f32(&self.meters.hits[i], (prev * 0.984).max(hit));
            self.hit_flag[i] = 0.0;
        }
        self.publish_meta();
    }

    pub fn hush(&mut self) {
        for v in &mut self.voices {
            v.active = false;
        }
        self.active_voices.clear();
    }
}

/// Turns a patch's `automate` lines into absolute, beat-timed ramps.
pub fn automation_ramps(p: &crate::patch::Patch) -> Vec<Ramp> {
    p.automation
        .iter()
        .map(|a| {
            Ramp::new(
                a.track.as_deref(),
                a.param,
                a.from,
                a.to,
                a.start * 4.0,
                a.end * 4.0,
            )
        })
        .collect()
}

/// Renders a patch to interleaved stereo samples, offline and deterministically.
pub fn render_offline(patch: Patch, seconds: f64, sr: f32) -> (Vec<f32>, Arc<Meters>) {
    let shared = Shared::new(&patch);
    let mut engine = Engine::new(patch, sr, shared.clone());
    let frames = (seconds * sr as f64) as usize;
    let mut out = Vec::with_capacity(frames * 2);
    for _ in 0..frames {
        let (l, r) = engine.next_stereo();
        out.push(l);
        out.push(r);
    }
    (out, engine.meters())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::patch;

    #[test]
    fn automation_opens_a_filter_over_a_range() {
        let src = r#"
bpm 120
master 0.8
track lead {
  osc saw
  seq "xxxxxxxxxxxxxxxx"
  step 1/16
  cutoff 220
  gain 0.8
  len 1/16
}
automate {
  bars "0-4 cutoff 220 -> 6000"
}
"#;
        let p = patch::compile(src).unwrap();
        assert_eq!(p.automation.len(), 1);
        let (buf, _) = render_offline(p, 8.0, 48000.0);
        // Brightness per bar: a first-difference energy rises as the filter opens.
        let mono: Vec<f32> = buf.chunks(2).map(|c| c[0]).collect();
        let per_bar = |bar: usize| {
            let a = bar * 96_000; // 120 bpm: 2 s per bar, mono frames
            let b = (a + 96_000).min(mono.len());
            let s: f32 = mono[a..b].windows(2).map(|w| (w[1] - w[0]).powi(2)).sum();
            (s / (b - a) as f32).sqrt()
        };
        let first = per_bar(0);
        let last = per_bar(3);
        assert!(
            last > first * 2.0,
            "the filter should open: bar 0 {first:.5} bar 3 {last:.5}"
        );
    }

    #[test]
    fn a_ducked_track_dips_under_the_kick() {
        let src = |duck: f32| {
            format!(
                "bpm 120\nmaster 0.8\ntrack kick {{\n  seq \"x\"\n  step 1/1\n  sound kick\n  gain 0.25\n}}\ntrack bass {{\n  osc sine\n  seq \"xxxxxxxxxxxxxxxx\"\n  step 1/16\n  notes \"0\"\n  len 1/16\n  gain 1.2\n  duck {duck}\n}}"
            )
        };
        // The kick lands on every bar line; a ducked bass is quieter in the
        // 80 ms after each hit than an unducked one.
        let energy = |p: crate::patch::Patch| {
            let (buf, _) = render_offline(p, 4.5, 48000.0);
            let mono: Vec<f32> = buf.chunks(2).map(|c| c[0]).collect();
            let mut s = 0.0f64;
            let mut n = 0;
            for bar in 0..2 {
                let start = bar * 96_000 + 960; // 20 ms after the bar line
                for v in &mono[start..(start + 2880).min(mono.len())] {
                    s += (*v as f64) * (*v as f64);
                    n += 1;
                }
            }
            (s / n as f64).sqrt()
        };
        let dry = energy(patch::compile(&src(0.0)).unwrap());
        let ducked = energy(patch::compile(&src(0.85)).unwrap());
        assert!(
            ducked < dry * 0.8,
            "sidechain should duck the bass: dry {dry:.4} ducked {ducked:.4}"
        );
    }

    #[test]
    fn an_arrangement_can_switch_patterns() {
        let src = r#"
bpm 120
master 0.8
track hat {
  seq "x..."
  step 1/4
  sound hat
  gain 0.4
  seq "xxxx"
}
arrange {
  bars "0-2 hat"
  bars "2-4 hat#2"
}
"#;
        let p = patch::compile(src).unwrap();
        assert_eq!(p.tracks[0].variants.len(), 2);
        assert_eq!(p.variant_at("hat", 1.0), None, "default in the first bars");
        assert_eq!(p.variant_at("hat", 3.0), Some(2), "the second rhythm later");
        let (buf, _) = render_offline(p, 8.0, 48000.0);
        let mono: Vec<f32> = buf.chunks(2).map(|c| c[0]).collect();
        let rms = |a: usize, b: usize| {
            let s: f64 = mono[a..b].iter().map(|v| (*v as f64) * (*v as f64)).sum();
            (s / (b - a) as f64).sqrt()
        };
        let sparse = rms(48_000, 192_000); // bars 1-2
        let dense = rms(240_000, 384_000); // bars 3-4
        assert!(
            dense > sparse * 1.4,
            "the second variant has four times the hits: {sparse:.4} vs {dense:.4}"
        );
    }

    #[test]
    fn the_master_limiter_holds_the_ceiling() {
        let src = r#"
bpm 120
master 1.4
ceiling 0.9
track a { osc saw
  seq "xxxxxxxx"
  step 1/8
  gain 4.0
}
"#;
        let p = patch::compile(src).unwrap();
        let (buf, _) = render_offline(p, 2.0, 48000.0);
        for s in &buf {
            assert!(s.is_finite());
            assert!(s.abs() <= 0.9 + 1e-6, "peak escaped the ceiling: {s}");
        }
    }

    #[test]
    fn a_drum_track_with_cutoff_is_filtered() {
        let src = |extra: &str| {
            format!(
                "bpm 120\ntrack k {{\n  seq \"xxxx\"\n  step 1/4\n  sound hat\n  gain 0.9\n{extra}}}"
            )
        };
        let bright = |p: crate::patch::Patch| {
            let (buf, _) = render_offline(p, 1.0, 48000.0);
            let m: Vec<f32> = buf.chunks(2).map(|c| c[0]).collect();
            let s: f32 = m.windows(2).map(|w| (w[1] - w[0]).powi(2)).sum();
            (s / m.len() as f32).sqrt()
        };
        let open = bright(patch::compile(&src("")).unwrap());
        let muffled = bright(patch::compile(&src("  cutoff 200\n  res 0.3\n")).unwrap());
        assert!(open > 0.001, "the open hat should be audible: {open:.5}");
        assert!(
            open > muffled * 3.0,
            "cutoff must muffle a drum: open {open:.4} filtered {muffled:.4}"
        );
    }

    #[test]
    fn lfo_sweeps_pitch() {
        let src = r#"
bpm 120
master 0.8
track lead {
  osc sine
  seq "x"
  step 1/1
  notes "12"
  len 1/1
  lfo 0.5
  lfo_depth 12
  gain 1.0
}
"#;
        let p = patch::compile(src).unwrap();
        let (buf, _) = render_offline(p, 2.0, 48000.0);
        let mono: Vec<f32> = buf.chunks(2).map(|c| c[0]).collect();
        // Zero crossings of a sine are its frequency. A ±12 semitone sweep has
        // to move it by ~4x across the LFO cycle.
        let mut rates = Vec::new();
        for w in mono.chunks(2400) {
            let zc = w
                .windows(2)
                .filter(|p| (p[0] < 0.0) != (p[1] < 0.0))
                .count();
            rates.push(zc as f32 / (w.len() as f32 / 48000.0) / 2.0);
        }
        let max = rates.iter().cloned().fold(0.0f32, f32::max);
        let min = rates.iter().cloned().fold(f32::MAX, f32::min);
        assert!(min > 5.0, "no signal: {rates:?}");
        assert!(
            max > min * 2.0,
            "pitch should sweep, min {min:.0} Hz max {max:.0} Hz"
        );
    }

    const MINIMAL: &str = r#"
bpm 128
seed 3
track kick { euclid(4, 16)
  sound kick }
track bass { seq "x..x..x.x..x...."
  notes "0 0 3 0 5 3 -1 0"
  osc saw
  cutoff 400
  gain 0.6 }
stage { shader bars
  hue <- bass.amp }
"#;

    #[test]
    fn one_kick_per_beat() {
        let p =
            patch::compile("bpm 120\ntrack k {\n seq \"x\"\n step 1/4\n sound kick\n}").unwrap();
        let shared = Shared::new(&p);
        let mut e = Engine::new(p, 48000.0, shared);
        for _ in 0..48000 {
            e.next_stereo();
        }
        assert!(
            (2..=3).contains(&e.voices_started),
            "expected 2 kicks in one second, started {}",
            e.voices_started
        );
    }

    #[test]
    fn renders_audio_without_nans() {
        let p = patch::compile(MINIMAL).unwrap();
        let (samples, meters) = render_offline(p, 2.0, 48000.0);
        assert_eq!(samples.len(), 2 * 96000);
        let stats = crate::wav::analyse(&samples);
        assert_eq!(stats.nan, 0);
        assert!(stats.peak > 0.05, "should make sound, peak={}", stats.peak);
        assert!(stats.peak <= 1.0, "must not clip, peak={}", stats.peak);
        assert!(stats.rms > 0.005, "rms={}", stats.rms);
        assert!(meters.bar() >= 0.5, "clock advanced, bar={}", meters.bar());
        assert_eq!(meters.names, vec!["kick", "bass"]);
    }

    #[test]
    fn is_deterministic() {
        let src = MINIMAL.replace("seed 3", "seed 9");
        let p1 = patch::compile(&src).unwrap();
        let p2 = patch::compile(&src).unwrap();
        let (a, _) = render_offline(p1, 1.0, 48000.0);
        let (b, _) = render_offline(p2, 1.0, 48000.0);
        assert_eq!(a, b);
    }

    #[test]
    fn tracks_have_levels() {
        let p = patch::compile(MINIMAL).unwrap();
        let (_s, meters) = render_offline(p, 1.0, 48000.0);
        assert!(meters.amp(0) > 0.0 || meters.amp(1) > 0.0);
        assert!(meters.hit(0) > 0.0);
    }

    #[test]
    fn a_patch_that_grows_mid_set_does_not_panic() {
        // The crash: a cue (or the critic's fill) adds a track, and a per-track
        // array that was never resized is indexed one past its end — inside the
        // audio callback, where a panic aborts the process.
        let p = patch::compile(MINIMAL).unwrap();
        let shared = Shared::new(&p);
        let mut engine = Engine::new(p, 48000.0, shared.clone());
        for _ in 0..4800 {
            engine.next_stereo();
        }
        let mut grown = String::from(MINIMAL);
        for name in ["hat", "clap", "shaker", "tom"] {
            grown.push_str(&format!(
                "track {name} {{\n  seq \"x...x...\"\n  sound {}\n  gain 0.2\n}}\n",
                if name == "hat" { "hat" } else { "rim" }
            ));
        }
        let next = patch::compile(&grown).unwrap();
        assert_eq!(next.tracks.len(), 6);
        shared.queue_patch(next);
        let mut peak = 0.0f32;
        for _ in 0..48000 {
            let (l, r) = engine.next_stereo();
            peak = peak.max(l.abs()).max(r.abs());
        }
        assert_eq!(engine.patch().tracks.len(), 6);
        assert!(peak > 0.02, "still sounding after the patch grew, peak={peak}");
    }

    #[test]
    fn hot_swap_keeps_playing() {
        let p = patch::compile(MINIMAL).unwrap();
        let shared = Shared::new(&p);
        let mut engine = Engine::new(p, 48000.0, shared.clone());
        for _ in 0..24000 {
            engine.next_stereo();
        }
        let next = patch::compile(&MINIMAL.replace("bpm 128", "bpm 140")).unwrap();
        shared.queue_patch(next);
        let mut peak = 0.0f32;
        for _ in 0..48000 {
            let (l, r) = engine.next_stereo();
            peak = peak.max(l.abs()).max(r.abs());
        }
        assert!(shared.swaps.load(Ordering::Relaxed) == 1, "patch swapped");
        assert_eq!(engine.patch().bpm, 140.0);
        assert!(peak > 0.02, "still sounding after swap, peak={peak}");
    }

    fn sine_wav(path: &std::path::Path, amp: f32, secs: f32, hz: f32) {
        let sr = 48000u32;
        let n = (secs * sr as f32) as usize;
        let mut v = Vec::with_capacity(n * 2);
        for i in 0..n {
            let t = i as f32 / sr as f32;
            let s = (std::f32::consts::TAU * hz * t).sin() * amp;
            v.push(s);
            v.push(s);
        }
        crate::wav::write_wav(path, &v, sr, 2).unwrap();
    }

    fn noise_wav(path: &std::path::Path, amp: f32, secs: f32) {
        let sr = 48000u32;
        let n = (secs * sr as f32) as usize;
        let mut rng = Rng::new(12345);
        let mut v = Vec::with_capacity(n * 2);
        for _ in 0..n {
            let s = rng.bipolar() * amp;
            v.push(s);
            v.push(s);
        }
        crate::wav::write_wav(path, &v, sr, 2).unwrap();
    }

    fn mono(buf: &[f32]) -> Vec<f32> {
        buf.chunks(2).map(|c| (c[0] + c[1]) * 0.5).collect()
    }

    fn rms_at(x: &[f32], sr: f32, a: f32, b: f32) -> f32 {
        let i = (a * sr) as usize;
        let j = ((b * sr) as usize).min(x.len());
        if j <= i {
            return 0.0;
        }
        let s: f32 = x[i..j].iter().map(|v| v * v).sum();
        (s / (j - i) as f32).sqrt()
    }

    fn peak_at(x: &[f32], sr: f32, a: f32, b: f32) -> f32 {
        let i = (a * sr) as usize;
        let j = ((b * sr) as usize).min(x.len());
        x[i..j.min(x.len())].iter().fold(0.0f32, |m, v| m.max(v.abs()))
    }

    fn bright_at(x: &[f32], sr: f32, a: f32, b: f32) -> f32 {
        let i = (a * sr) as usize;
        let j = ((b * sr) as usize).min(x.len());
        if j <= i + 1 {
            return 0.0;
        }
        let s: f32 = x[i..j].windows(2).map(|w| (w[1] - w[0]).powi(2)).sum();
        (s / (j - i - 1) as f32).sqrt()
    }

    #[test]
    fn sample_gate_env_and_filter_shape_the_playback() {
        let dir = std::env::temp_dir().join("algorust-engine-sample-tests");
        std::fs::create_dir_all(&dir).unwrap();
        let tone = dir.join("tone.wav");
        sine_wav(&tone, 0.5, 1.0, 440.0);
        let tpath = tone.to_string_lossy();
        let make = |extra: &str| {
            patch::compile(&format!(
                "bpm 120\nmaster 0.8\ntrack s {{\n  sample \"{tpath}\"\n  seq \"x\"\n  step 1/1\n  gain 0.8\n{extra}}}\n"
            ))
            .unwrap()
        };
        let sr = 48000.0;
        let (open, _) = render_offline(make(""), 0.6, sr);
        let (gated, _) = render_offline(make("  len 1/16\n  attack 0.001\n  release 0.01\n"), 0.6, sr);
        let open_m = mono(&open);
        let gated_m = mono(&gated);
        assert!(
            rms_at(&open_m, sr, 0.40, 0.50) > 0.05,
            "an ungated one-shot should still be ringing at 0.4s"
        );
        assert!(
            rms_at(&gated_m, sr, 0.40, 0.50) < 0.02,
            "`len` + release should have closed the sample: {:.4}",
            rms_at(&gated_m, sr, 0.40, 0.50)
        );

        // Filtering: a cutoff on a sample track low-passes it like a synth.
        let noise = dir.join("noise.wav");
        noise_wav(&noise, 0.4, 0.5);
        let npath = noise.to_string_lossy();
        let filtered = |cut: f32| {
            patch::compile(&format!(
                "bpm 120\nmaster 0.8\ntrack s {{\n  sample \"{npath}\"\n  seq \"x\"\n  step 1/1\n  cutoff {cut}\n  res 0.2\n  gain 0.8\n}}\n"
            ))
            .unwrap()
        };
        let (lo, _) = render_offline(filtered(200.0), 0.4, sr);
        let (hi, _) = render_offline(filtered(12000.0), 0.4, sr);
        let lo_b = bright_at(&mono(&lo), sr, 0.05, 0.30);
        let hi_b = bright_at(&mono(&hi), sr, 0.05, 0.30);
        assert!(
            hi_b > lo_b * 3.0,
            "cutoff 200 should remove the highs: low {lo_b:.4} high {hi_b:.4}"
        );
    }

    #[test]
    fn sample_slices_pick_the_requested_region() {
        let dir = std::env::temp_dir().join("algorust-engine-sample-tests");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("slices.wav");
        // Four 0.2 s slices, each a 1 kHz tone at double the amplitude of the last.
        let sr = 48000u32;
        let amps = [0.1f32, 0.2, 0.4, 0.8];
        let seg = (0.2 * sr as f32) as usize;
        let mut v = Vec::new();
        for a in amps {
            for i in 0..seg {
                let t = i as f32 / sr as f32;
                let s = (std::f32::consts::TAU * 1000.0 * t).sin() * a;
                v.push(s);
                v.push(s);
            }
        }
        crate::wav::write_wav(&path, &v, sr, 2).unwrap();
        let src = format!(
            "bpm 120\nmaster 0.8\ntrack s {{\n  sample \"{}\"\n  slice 4\n  slices \"3 2 1 0\"\n  seq \"xxxx\"\n  step 1/4\n  gain 0.5\n}}\n",
            path.display()
        );
        let p = patch::compile(&src).unwrap();
        let (buf, _) = render_offline(p, 2.1, 48000.0);
        let x = mono(&buf);
        let peaks: Vec<f32> = (0..4)
            .map(|k| peak_at(&x, 48000.0, k as f32 * 0.5 + 0.01, k as f32 * 0.5 + 0.15))
            .collect();
        assert!(
            peaks[0] > peaks[1] * 1.4 && peaks[1] > peaks[2] * 1.4 && peaks[2] > peaks[3] * 1.4,
            "slices 3,2,1,0 should fall in amplitude: {peaks:?}"
        );
    }

    #[test]
    fn sample_banks_round_robin_and_velocity_scale_samples() {
        let dir = std::env::temp_dir().join("algorust-engine-sample-tests");
        std::fs::create_dir_all(&dir).unwrap();
        let lo = dir.join("lo.wav");
        let hi = dir.join("hi.wav");
        sine_wav(&lo, 0.2, 0.5, 1000.0);
        sine_wav(&hi, 0.8, 0.5, 1000.0);
        let bank = format!(
            "bpm 120\nmaster 0.8\ntrack s {{\n  sample \"{}\"\n  sample \"{}\"\n  seq \"xx\"\n  step 1/4\n  len 1/8\n  attack 0.001\n  release 0.02\n  gain 0.5\n}}\n",
            lo.display(),
            hi.display()
        );
        let p = patch::compile(&bank).unwrap();
        let (buf, _) = render_offline(p, 0.95, 48000.0);
        let x = mono(&buf);
        let first = peak_at(&x, 48000.0, 0.01, 0.20);
        let second = peak_at(&x, 48000.0, 0.51, 0.70);
        assert!(
            second > first * 2.5,
            "round-robin should alternate lo/hi samples: first {first:.3} second {second:.3}"
        );

        let vel = format!(
            "bpm 120\nmaster 0.8\ntrack s {{\n  sample \"{}\"\n  seq \"xx\"\n  step 1/4\n  len 1/8\n  vel \"1 0.25\"\n  attack 0.001\n  release 0.02\n  gain 0.5\n}}\n",
            hi.display()
        );
        let vp = patch::compile(&vel).unwrap();
        let (vbuf, _) = render_offline(vp, 0.95, 48000.0);
        let vx = mono(&vbuf);
        let loud = peak_at(&vx, 48000.0, 0.01, 0.20);
        let soft = peak_at(&vx, 48000.0, 0.51, 0.70);
        assert!(
            loud > soft * 2.5,
            "velocity should scale samples: loud {loud:.3} soft {soft:.3}"
        );
    }

    #[test]
    fn a_sampled_kick_with_pump_drives_the_sidechain() {
        let dir = std::env::temp_dir().join("algorust-engine-sample-tests");
        std::fs::create_dir_all(&dir).unwrap();
        let kick = dir.join("kick.wav");
        sine_wav(&kick, 0.6, 0.06, 300.0);
        let src = |pump: &str| {
            format!(
                "bpm 120\nmaster 0.8\ntrack kick {{\n  sample \"{}\"\n  seq \"x\"\n  step 1/1\n  gain 0.6\n{pump}}}\ntrack bass {{\n  osc sine\n  seq \"xxxxxxxxxxxxxxxx\"\n  step 1/16\n  notes \"0\"\n  len 1/16\n  gain 1.2\n  duck 0.85\n}}\n",
                kick.display()
            )
        };
        let energy = |pump: &str| {
            let p = patch::compile(&src(pump)).unwrap();
            let (buf, _) = render_offline(p, 4.5, 48000.0);
            let x = mono(&buf);
            let mut s = 0.0f64;
            let mut n = 0;
            for bar in 0..2 {
                let start = bar * 96_000 + 960;
                for v in &x[start..(start + 2880).min(x.len())] {
                    s += (*v as f64) * (*v as f64);
                    n += 1;
                }
            }
            (s / n as f64).sqrt()
        };
        let dry = energy("");
        let pumped = energy("  pump 1\n");
        assert!(
            pumped < dry * 0.85,
            "a pumped sample kick should duck the bass: dry {dry:.4} pumped {pumped:.4}"
        );
    }

    #[test]
    fn convolution_ir_replaces_the_reverb_bus() {
        let dir = std::env::temp_dir().join("algorust-engine-sample-tests");
        std::fs::create_dir_all(&dir).unwrap();
        let ir_path = dir.join("ir.wav");
        // Short decaying noise IR, same format the loader expects.
        let sr = 48000u32;
        let n = sr as usize / 2;
        let mut rng = Rng::new(777);
        let mut v = Vec::new();
        for i in 0..n {
            let t = i as f32 / sr as f32;
            let s = rng.bipolar() * (-t / 0.12).exp() * 0.5;
            v.push(s);
            v.push(s); // stereo file, loader downmixes
        }
        crate::wav::write_wav(&ir_path, &v, sr, 2).unwrap();
        let base = r#"
bpm 120
master 0.8
track lead {
  osc saw
  seq "x..."
  step 1/4
  len 1/16
  conv 0.9
  gain 0.6
}
"#;
        let dry = patch::compile(base).unwrap();
        assert!(dry.ir.is_none());
        let with = patch::compile(&format!("ir \"{}\"\n{base}", ir_path.display())).unwrap();
        assert!(with.ir.is_some(), "the ir global loads the impulse response");
        let (a, _) = render_offline(dry, 1.6, 48000.0);
        let (b, _) = render_offline(with, 1.6, 48000.0);
        assert!(b.iter().all(|v| v.is_finite()), "convolution output is finite");
        let diff: f32 = a
            .iter()
            .zip(b.iter())
            .map(|(x, y)| (x - y).powi(2))
            .sum::<f32>()
            .sqrt();
        assert!(diff > 0.01, "convolution should change the reverb: diff {diff}");

        let bad = patch::compile("ir \"does-not-exist.wav\"\ntrack a { seq \"x\" sound hat }");
        assert!(bad.is_err(), "a missing IR is a compile error");
    }

    #[test]
    fn stereo_samples_play_left_and_right_separately() {
        let dir = std::env::temp_dir().join("algorust-engine-sample-tests");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("stereo.wav");
        let sr = 48000u32;
        let n = sr as usize / 2;
        let mut v = Vec::new();
        for i in 0..n {
            let t = i as f32 / sr as f32;
            let s = (std::f32::consts::TAU * 440.0 * t).sin();
            v.push(s * 0.6);
            v.push(s * 0.1);
        }
        crate::wav::write_wav(&path, &v, sr, 2).unwrap();
        let src = format!(
            "bpm 120\nmaster 0.8\ntrack s {{\n  sample \"{}\"\n  seq \"x\"\n  step 1/1\n  gain 0.5\n}}\n",
            path.display()
        );
        let p = patch::compile(&src).unwrap();
        let (buf, _) = render_offline(p, 0.4, 48000.0);
        let l: f32 = buf.iter().step_by(2).map(|v| v * v).sum::<f32>().sqrt();
        let r: f32 = buf.iter().skip(1).step_by(2).map(|v| v * v).sum::<f32>().sqrt();
        assert!(l > r * 2.5, "left should be the louder channel: L {l:.3} R {r:.3}");
    }

    #[test]
    fn track_compressor_and_eq_run_cleanly() {
        let src = r#"
bpm 120
master 0.8
track bass {
  osc saw
  seq "xxxxxxxxxxxxxxxx"
  step 1/16
  len 1/16
  gain 0.9
  eq_low 4
  eq_high 3
  comp 0.8
}
"#;
        let p = patch::compile(src).unwrap();
        let (buf, _) = render_offline(p, 1.0, 48000.0);
        assert!(buf.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
        let peak = buf.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(peak > 0.02, "still sounds after comp/EQ: peak {peak:.4}");
    }

    #[test]
    fn new_automation_targets_and_lfo_shapes_compile_and_run() {
        let src = r#"
bpm 128
master 0.8
track a {
  osc saw
  seq "x.x.x.x."
  step 1/8
  lfo 3
  lfo_depth 2
  lfo_cut 0.5
  lfo_shape random
  drive 0.5
  crush 0.2
  chorus 0.3
  gain 0.5
}
automate {
  bars "0-4 drive 0 -> 4"
  bars "0-4 pitch 0 -> 12"
  bars "0-4 lfo_depth 0.5 -> 4"
  bars "0-4 lfo_cut 0 -> 1.5"
  bars "0-4 crush 0 -> 0.6"
  bars "0-4 chorus 0 -> 0.5"
  bars "0-4 conv 0 -> 0.4"
}
"#;
        let p = patch::compile(src).unwrap();
        assert_eq!(p.tracks[0].params.lfo_shape, crate::patch::LfoShape::Random);
        let (buf, _) = render_offline(p, 1.0, 48000.0);
        assert!(buf.iter().all(|v| v.is_finite()));
        let peak = buf.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(peak > 0.01, "peak {peak:.4}");
    }

    #[test]
    fn vox_crush_and_chorus_render_cleanly() {
        let src = r#"
bpm 120
master 0.8
track v {
  osc vox
  seq "x.x.x.x."
  step 1/8
  notes "0 2 4 2"
  len 1/8
  cutoff 900
  res 0.5
  chorus 0.4
  crush 0.2
  gain 0.5
}
"#;
        let p = patch::compile(src).unwrap();
        let (buf, _) = render_offline(p, 1.5, 48000.0);
        let x = mono(&buf);
        let peak = x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(x.iter().all(|v| v.is_finite()), "no NaN/inf");
        assert!(peak > 0.02, "the formant voice should sound: peak {peak:.4}");
    }
}

#[cfg(test)]
mod critic_observe {
    use super::Critic;

    #[test]
    fn quiet_until_the_set_has_started() {
        let mut c = Critic::default();
        for bar in [0.0, 2.0, 4.0, 7.0] {
            assert_eq!(c.observe(bar, "intro|3|2"), None);
        }
    }

    #[test]
    fn speaks_after_sixteen_static_bars() {
        let mut c = Critic::default();
        assert_eq!(c.observe(8.0, "intro|3|2"), None); // first sighting
        assert_eq!(c.observe(20.0, "intro|3|2"), None); // 12 bars: too early
        assert_eq!(c.observe(24.0, "intro|3|2"), Some(0)); // 16 bars
        // and it does not nag
        assert_eq!(c.observe(26.0, "intro|3|2"), None);
        assert_eq!(c.observe(41.0, "intro|3|2"), Some(1));
    }

    #[test]
    fn a_change_resets_the_clock() {
        let mut c = Critic::default();
        c.observe(8.0, "intro|3|2");
        assert_eq!(c.observe(30.0, "drop|5|2"), None); // the patch moved
        assert_eq!(c.observe(40.0, "drop|5|2"), None); // 10 bars since the move
        assert_eq!(c.observe(47.0, "drop|5|2"), Some(0));
    }
}


#[cfg(test)]
mod spectrum_tests {
    use super::*;

    #[test]
    fn meters_expose_spectrum_and_waveform() {
        let src = "bpm 120\ntrack kick {\n  seq \"x...x...\"\n  sound kick\n}\n";
        let p = crate::patch::compile(src).unwrap();
        let (samples, meters) = render_offline(p, 1.0, 48_000.0);
        assert!(!samples.is_empty());
        let peak_band = (0..BANDS).map(|i| meters.band(i)).fold(0.0f32, f32::max);
        assert!(peak_band > 0.0, "no spectral energy captured");
        let wave_energy: f32 = (0..WAVE).map(|i| meters.wave(i)).sum();
        assert!(wave_energy > 0.0, "no waveform captured");
    }
}
