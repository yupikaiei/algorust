//! DSP building blocks: oscillators, envelopes, filters, delay and reverb.

use crate::patch::{Drum, Wave};

/// Deterministic xorshift RNG (small, fast, good enough for noise + sequencing).
#[derive(Debug, Clone, Copy)]
pub struct Rng(pub u32);

impl Rng {
    pub fn new(seed: u32) -> Self {
        Rng(if seed == 0 { 0x9E37_79B9 } else { seed })
    }

    #[inline]
    pub fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }

    /// Uniform in [-1, 1).
    #[inline]
    pub fn bipolar(&mut self) -> f32 {
        (self.next_u32() as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    /// Uniform in [0, 1).
    #[inline]
    pub fn unipolar(&mut self) -> f32 {
        self.next_u32() as f32 / u32::MAX as f32
    }
}

#[inline]
pub fn poly_blep(t: f32, dt: f32) -> f32 {
    if dt <= 0.0 {
        return 0.0;
    }
    if t < dt {
        let t = t / dt;
        t + t - t * t - 1.0
    } else if t > 1.0 - dt {
        let t = (t - 1.0) / dt;
        t * t + t + t + 1.0
    } else {
        0.0
    }
}

/// One oscillator cycle sample. `phase` in [0,1), `dt` = cycles per sample.
#[inline]
pub fn osc_sample(wave: Wave, phase: f32, dt: f32) -> f32 {
    match wave {
        Wave::Sine => (phase * std::f32::consts::TAU).sin(),
        Wave::Saw => 2.0 * phase - 1.0 - poly_blep(phase, dt),
        Wave::Square => {
            let naive = if phase < 0.5 { 1.0 } else { -1.0 };
            naive + poly_blep(phase, dt) - poly_blep((phase + 0.5) % 1.0, dt)
        }
        Wave::Tri => {
            // Naive triangle: its harmonics roll off fast enough to stay clean.
            1.0 - 4.0 * (phase - 0.5).abs()
        }
        Wave::Fm => (phase * std::f32::consts::TAU).sin(),
        Wave::Supersaw => 2.0 * phase - 1.0 - poly_blep(phase, dt),
        Wave::Noise => 0.0,
        // The formant voice feeds its saw source through three parallel
        // band-passes in the engine; the raw oscillator is just the saw.
        Wave::Vox => 2.0 * phase - 1.0 - poly_blep(phase, dt),
    }
}

/// Linear-attack / exponential-decay ADSR.
#[derive(Debug, Clone, Copy)]
pub struct Adsr {
    pub a: f32,
    pub d: f32,
    pub s: f32,
    pub r: f32,
    pub level: f32,
    stage: u8, // 0 attack, 1 decay, 2 sustain, 3 release, 4 idle
    k_d: f32,
    k_r: f32,
    cached_sr: f32,
    coeff_ready: bool,
}

impl Adsr {
    pub fn new(a: f32, d: f32, s: f32, r: f32) -> Self {
        Self {
            a,
            d,
            s,
            r,
            level: 0.0,
            stage: 0,
            k_d: 0.0,
            k_r: 0.0,
            cached_sr: 0.0,
            coeff_ready: false,
        }
    }

    #[inline]
    fn refresh_coeffs(&mut self, sr: f32) {
        if !self.coeff_ready || (self.cached_sr - sr).abs() > 0.01 {
            self.k_d = coeff(self.d, sr);
            self.k_r = coeff(self.r, sr);
            self.cached_sr = sr;
            self.coeff_ready = true;
        }
    }

    pub fn gate_on(&mut self) {
        self.stage = 0;
    }

    pub fn gate_off(&mut self) {
        if self.stage < 3 {
            self.stage = 3;
        }
    }

    pub fn is_idle(&self) -> bool {
        self.stage == 4
    }

    #[inline]
    pub fn process(&mut self, sr: f32) -> f32 {
        match self.stage {
            0 => {
                self.level += 1.0 / (self.a.max(0.0005) * sr);
                if self.level >= 1.0 {
                    self.level = 1.0;
                    self.stage = 1;
                }
            }
            1 => {
                self.refresh_coeffs(sr);
                let k = self.k_d;
                self.level += (self.s - self.level) * k;
                if (self.level - self.s).abs() < 0.001 {
                    self.level = self.s;
                    self.stage = 2;
                }
            }
            2 => {
                self.level = self.s;
            }
            3 => {
                self.refresh_coeffs(sr);
                let k = self.k_r;
                self.level += (0.0 - self.level) * k;
                if self.level < 0.0004 {
                    self.level = 0.0;
                    self.stage = 4;
                }
            }
            _ => {
                self.level = 0.0;
            }
        }
        self.level
    }
}

#[inline]
fn coeff(time: f32, sr: f32) -> f32 {
    // Reaches ~63% of the target in `time` seconds.
    let t = time.max(0.0005);
    1.0 - (-1.0 / (t * sr)).exp()
}

/// Topology-preserving state-variable filter (Zavalishin/Simper).
///
/// The coefficients depend on cutoff/res/sr and are cached: recomputing
/// `tan()` every sample for every voice was the single biggest CPU cost in
/// the engine. Cutoff moves smaller than ~0.2% (inaudible) reuse the cache.
#[derive(Debug, Clone, Copy, Default)]
pub struct Svf {
    ic1: f32,
    ic2: f32,
    a1: f32,
    a2: f32,
    a3: f32,
    k: f32,
    cached_cut: f32,
    cached_res: f32,
    cached_sr: f32,
    valid: bool,
}

impl Svf {
    pub fn reset(&mut self) {
        self.ic1 = 0.0;
        self.ic2 = 0.0;
    }

    #[inline]
    pub fn process(&mut self, x: f32, cutoff: f32, res: f32, sr: f32) -> (f32, f32, f32) {
        let cutoff = cutoff.clamp(20.0, sr * 0.45);
        let res = res.clamp(0.0, 1.0);
        let tol = self.cached_cut * 0.002 + 0.15;
        if !self.valid
            || (cutoff - self.cached_cut).abs() > tol
            || (res - self.cached_res).abs() > 0.003
            || (sr - self.cached_sr).abs() > 0.5
        {
            let g = (std::f32::consts::PI * cutoff / sr).tan();
            let q = 0.5 + 9.0 * res;
            let k = 1.0 / q;
            let a1 = 1.0 / (1.0 + g * (g + k));
            self.k = k;
            self.a1 = a1;
            self.a2 = g * a1;
            self.a3 = g * self.a2;
            self.cached_cut = cutoff;
            self.cached_res = res;
            self.cached_sr = sr;
            self.valid = true;
        }
        let (a1, a2, a3, k) = (self.a1, self.a2, self.a3, self.k);
        let v3 = x - self.ic2;
        let v1 = a1 * self.ic1 + a2 * v3;
        let v2 = self.ic2 + a2 * self.ic1 + a3 * v3;
        self.ic1 = 2.0 * v1 - self.ic1;
        self.ic2 = 2.0 * v2 - self.ic2;
        let lp = v2;
        let bp = v1;
        let hp = x - k * v1 - v2;
        (lp, bp, hp)
    }
}

/// Stereo ping-pong-ish delay with a damping filter.
pub struct Delay {
    bl: Vec<f32>,
    br: Vec<f32>,
    idx: usize,
    damp_l: f32,
    damp_r: f32,
}

impl Delay {
    pub fn new(sr: f32, max_seconds: f32) -> Self {
        let n = (sr * max_seconds) as usize + 4;
        Self {
            bl: vec![0.0; n],
            br: vec![0.0; n],
            idx: 0,
            damp_l: 0.0,
            damp_r: 0.0,
        }
    }

    /// `time_s` delay length, `fb` feedback 0..0.95.
    #[inline]
    pub fn process(&mut self, l: f32, r: f32, time_s: f32, fb: f32, sr: f32) -> (f32, f32) {
        let n = self.bl.len();
        if n < 8 {
            return (l, r);
        }
        let d = ((time_s * sr) as usize).clamp(4, n - 2);
        let read = (self.idx + n - d) % n;
        let dl = self.bl[read];
        let dr = self.br[read];
        self.damp_l = dl * 0.6 + self.damp_l * 0.4;
        self.damp_r = dr * 0.6 + self.damp_r * 0.4;
        self.bl[self.idx] = (l + self.damp_r) * fb;
        self.br[self.idx] = (r + self.damp_l) * fb;
        self.idx = (self.idx + 1) % n;
        (dl, dr)
    }
}

/// Small Schroeder reverb: 4 damped combs + 2 allpasses per channel.
pub struct Reverb {
    combs_l: Vec<Comb>,
    combs_r: Vec<Comb>,
    aps_l: Vec<Allpass>,
    aps_r: Vec<Allpass>,
    pub mix: f32,
}

struct Comb {
    buf: Vec<f32>,
    idx: usize,
    store: f32,
}

impl Comb {
    fn new(n: usize) -> Self {
        Self {
            buf: vec![0.0; n.max(8)],
            idx: 0,
            store: 0.0,
        }
    }
    #[inline]
    fn process(&mut self, x: f32, feedback: f32, damp: f32) -> f32 {
        let n = self.buf.len();
        let y = self.buf[self.idx];
        self.store = y * (1.0 - damp) + self.store * damp;
        self.buf[self.idx] = x + self.store * feedback;
        self.idx = (self.idx + 1) % n;
        y
    }
}

struct Allpass {
    buf: Vec<f32>,
    idx: usize,
}

impl Allpass {
    fn new(n: usize) -> Self {
        Self {
            buf: vec![0.0; n.max(8)],
            idx: 0,
        }
    }
    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        let n = self.buf.len();
        let y = self.buf[self.idx];
        self.buf[self.idx] = x + y * 0.5;
        self.idx = (self.idx + 1) % n;
        y - x
    }
}

impl Reverb {
    pub fn new(sr: f32) -> Self {
        let scale = sr / 44100.0;
        let mk = |tunings: [usize; 4], spread: usize| -> Vec<Comb> {
            tunings
                .iter()
                .map(|t| Comb::new(((*t + spread) as f32 * scale) as usize))
                .collect()
        };
        Self {
            combs_l: mk([1116, 1188, 1277, 1356], 0),
            combs_r: mk([1116, 1188, 1277, 1356], 23),
            aps_l: vec![
                Allpass::new((556.0 * scale) as usize),
                Allpass::new((441.0 * scale) as usize),
            ],
            aps_r: vec![
                Allpass::new((579.0 * scale) as usize),
                Allpass::new((464.0 * scale) as usize),
            ],
            mix: 0.32,
        }
    }

    #[inline]
    pub fn process(&mut self, l: f32, r: f32) -> (f32, f32) {
        let input = (l + r) * 0.5;
        let damp = 0.25;
        let fb = 0.86;
        let mut wl = 0.0;
        let mut wr = 0.0;
        for c in &mut self.combs_l {
            wl += c.process(input, fb, damp);
        }
        for c in &mut self.combs_r {
            wr += c.process(input, fb, damp);
        }
        wl *= 0.25;
        wr *= 0.25;
        for ap in &mut self.aps_l {
            wl = ap.process(wl);
        }
        for ap in &mut self.aps_r {
            wr = ap.process(wr);
        }
        (l + wl * self.mix, r + wr * self.mix)
    }
}

/// A one-pole high-pass used for hats / noise shaping.
#[derive(Debug, Clone, Copy, Default)]
pub struct Onepole {
    x1: f32,
    y1: f32,
    a: f32,
    cached_cut: f32,
    cached_sr: f32,
    valid: bool,
}

impl Onepole {
    pub fn reset(&mut self) {
        self.x1 = 0.0;
        self.y1 = 0.0;
    }
    #[inline]
    pub fn hp(&mut self, x: f32, cutoff: f32, sr: f32) -> f32 {
        let cutoff = cutoff.max(10.0);
        if !self.valid || (cutoff - self.cached_cut).abs() > 0.01 || (sr - self.cached_sr).abs() > 0.5 {
            let rc = 1.0 / (std::f32::consts::TAU * cutoff);
            let dt = 1.0 / sr;
            self.a = rc / (rc + dt);
            self.cached_cut = cutoff;
            self.cached_sr = sr;
            self.valid = true;
        }
        let a = self.a;
        let y = a * (self.y1 + x - self.x1);
        self.x1 = x;
        self.y1 = y;
        y
    }
    #[inline]
    pub fn lp(&mut self, x: f32, cutoff: f32, sr: f32) -> f32 {
        let rc = 1.0 / (std::f32::consts::TAU * cutoff.max(10.0));
        let dt = 1.0 / sr;
        let a = dt / (rc + dt);
        self.y1 += a * (x - self.y1);
        self.y1
    }
}

/// Cheap sine for modulation (LFOs, chorus): max error ~0.001, no libm call.
#[inline]
pub fn fast_sin(x: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    let mut x = x - (x / TAU).floor() * TAU;
    if x > PI {
        x -= TAU;
    }
    let y = 1.273_239_5 * x - 0.405_284_74 * x * x.abs();
    0.225 * (y * y.abs() - y) + y
}

pub fn midi_pitch(semitones: f32) -> f32 {
    2.0f32.powf(semitones / 12.0)
}

#[inline]
pub fn soft_clip(x: f32) -> f32 {
    x.tanh()
}

/// Cheap tanh approximation that stays musical when pushed.
#[inline]
pub fn saturate(x: f32, drive: f32) -> f32 {
    let g = 1.0 + drive.max(0.0) * 6.0;
    let v = (x * g).clamp(-3.0, 3.0);
    v * (27.0 + v * v) / (27.0 + 9.0 * v * v)
}

pub fn drum_name(d: Drum) -> &'static str {
    match d {
        Drum::Kick => "kick",
        Drum::Snare => "snare",
        Drum::Hat => "hat",
        Drum::OpenHat => "openhat",
        Drum::Clap => "clap",
        Drum::Tom => "tom",
        Drum::Rim => "rim",
        Drum::Sub => "sub",
        Drum::Crash => "crash",
        Drum::Zap => "zap",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn envelope_shapes() {
        let mut e = Adsr::new(0.01, 0.1, 0.5, 0.1);
        e.gate_on();
        let sr = 48000.0;
        let mut peak = 0.0f32;
        for _ in 0..(sr * 0.02) as usize {
            peak = peak.max(e.process(sr));
        }
        assert!(peak > 0.9, "attack should reach full level, got {peak}");
        for _ in 0..(sr * 0.3) as usize {
            e.process(sr);
        }
        assert!(
            (e.level - 0.5).abs() < 0.05,
            "decays to sustain, got {}",
            e.level
        );
        e.gate_off();
        for _ in 0..(sr * 1.5) as usize {
            e.process(sr);
        }
        assert!(e.level < 0.005, "release should decay, got {}", e.level);
        assert!(e.is_idle(), "release should finish");
    }

    #[test]
    fn filter_is_stable_at_high_resonance() {
        let mut f = Svf::default();
        let mut peak = 0.0f32;
        for i in 0..48000 {
            let x = (i as f32 * 0.01).sin();
            let (lp, _, _) = f.process(x, 400.0, 1.0, 48000.0);
            peak = peak.max(lp.abs());
        }
        assert!(peak.is_finite(), "filter must not blow up");
    }

    #[test]
    fn delay_and_reverb_stay_bounded() {
        let mut d = Delay::new(48000.0, 1.0);
        let mut max = 0.0f32;
        for i in 0..48000 {
            let x = if i % 4800 == 0 { 0.9 } else { 0.0 };
            let (l, r) = d.process(x, x, 0.13, 0.4, 48000.0);
            max = max.max(l.abs()).max(r.abs());
        }
        assert!(max < 2.0, "delay peak {max}");
        let mut rev = Reverb::new(48000.0);
        for _ in 0..48000 {
            let (l, r) = rev.process(0.5, 0.5);
            assert!(l.is_finite() && r.is_finite());
        }
    }

    #[test]
    fn rng_is_deterministic() {
        let mut a = Rng::new(42);
        let mut b = Rng::new(42);
        for _ in 0..10 {
            assert_eq!(a.next_u32(), b.next_u32());
        }
    }
}

// --- convolution reverb ------------------------------------------------------

/// Radix-2 complex FFT. `inverse` runs the unnormalised inverse and scales by 1/n.
#[derive(Clone, Copy, Default)]
struct Complex {
    re: f32,
    im: f32,
}

fn fft(a: &mut [Complex], inverse: bool) {
    let n = a.len();
    if n < 2 || !n.is_power_of_two() {
        return;
    }
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            a.swap(i, j);
        }
    }
    let mut len = 2usize;
    while len <= n {
        let ang = (if inverse { 1.0f32 } else { -1.0f32 }) * std::f32::consts::TAU / len as f32;
        let wlen = Complex {
            re: ang.cos(),
            im: ang.sin(),
        };
        let half = len / 2;
        for start in (0..n).step_by(len) {
            let mut w = Complex { re: 1.0, im: 0.0 };
            for k in 0..half {
                let u = a[start + k];
                let v = a[start + k + half];
                let t = Complex {
                    re: v.re * w.re - v.im * w.im,
                    im: v.re * w.im + v.im * w.re,
                };
                a[start + k] = Complex {
                    re: u.re + t.re,
                    im: u.im + t.im,
                };
                a[start + k + half] = Complex {
                    re: u.re - t.re,
                    im: u.im - t.im,
                };
                w = Complex {
                    re: w.re * wlen.re - w.im * wlen.im,
                    im: w.re * wlen.im + w.im * wlen.re,
                };
            }
        }
        len <<= 1;
    }
    if inverse {
        let inv = 1.0 / n as f32;
        for c in a.iter_mut() {
            c.re *= inv;
            c.im *= inv;
        }
    }
}

const CONV_N: usize = 1024;
const CONV_FFT: usize = CONV_N * 2;

struct ConvChannel {
    in_buf: [f32; CONV_N],
    in_pos: usize,
    /// Ring of the last `parts` input spectra, each CONV_FFT bins.
    hist: Vec<Complex>,
    hist_pos: usize,
    out: [f32; CONV_N],
    out_pos: usize,
    tail: [f32; CONV_N],
    y_spec: Vec<Complex>,
}

impl ConvChannel {
    fn new(parts: usize) -> Self {
        Self {
            in_buf: [0.0; CONV_N],
            in_pos: 0,
            hist: vec![Complex::default(); parts.max(1) * CONV_FFT],
            hist_pos: 0,
            out: [0.0; CONV_N],
            out_pos: CONV_N,
            tail: [0.0; CONV_N],
            y_spec: vec![Complex::default(); CONV_FFT],
        }
    }

    #[inline]
    fn process(&mut self, x: f32, h: &[Complex], parts: usize) -> f32 {
        let y = if self.out_pos < CONV_N {
            let v = self.out[self.out_pos];
            self.out_pos += 1;
            v
        } else {
            0.0
        };
        self.in_buf[self.in_pos] = x;
        self.in_pos += 1;
        if self.in_pos >= CONV_N {
            self.in_pos = 0;
            self.render_block(h, parts);
        }
        y
    }

    fn render_block(&mut self, h: &[Complex], parts: usize) {
        let slot = self.hist_pos;
        let base = slot * CONV_FFT;
        for i in 0..CONV_N {
            self.hist[base + i] = Complex {
                re: self.in_buf[i],
                im: 0.0,
            };
        }
        for i in CONV_N..CONV_FFT {
            self.hist[base + i] = Complex::default();
        }
        fft(&mut self.hist[base..base + CONV_FFT], false);
        for y in self.y_spec.iter_mut() {
            *y = Complex::default();
        }
        for k in 0..parts {
            let src = (slot + parts - k) % parts;
            let sbase = src * CONV_FFT;
            let hbase = k * CONV_FFT;
            for i in 0..CONV_FFT {
                let x = self.hist[sbase + i];
                let hk = h[hbase + i];
                let y = &mut self.y_spec[i];
                y.re += x.re * hk.re - x.im * hk.im;
                y.im += x.re * hk.im + x.im * hk.re;
            }
        }
        fft(&mut self.y_spec, true);
        for i in 0..CONV_N {
            self.out[i] = self.y_spec[i].re + self.tail[i];
            self.tail[i] = self.y_spec[i + CONV_N].re;
        }
        self.out_pos = 0;
        self.hist_pos = (slot + 1) % parts;
    }
}

/// Partitioned FFT convolution reverb. The impulse response is loaded from a
/// 16-bit WAV, resampled to the engine rate, energy-normalised and split into
/// 1024-sample partitions. The right channel uses a 3 ms delayed copy of the
/// IR so a mono file still gives a wide stereo tail.
pub struct ConvReverb {
    parts: usize,
    h_l: Vec<Complex>,
    h_r: Vec<Complex>,
    ch_l: ConvChannel,
    ch_r: ConvChannel,
}

impl ConvReverb {
    /// `ir_r` carries the right channel of a stereo impulse response. When it
    /// is None the right channel is a 3 ms delayed copy of the left, which
    /// still gives a mono IR a wide stereo tail.
    pub fn new(ir_l: &[f32], ir_r: Option<&[f32]>, ir_rate: f32, sr: f32) -> Self {
        let src_rate = if ir_rate.is_finite() && ir_rate > 1.0 {
            ir_rate
        } else {
            sr
        };
        let max_len = (sr * 4.0) as usize;
        let out_len = ((ir_l.len() as f32 * sr / src_rate).ceil() as usize)
            .clamp(1, max_len.max(1));
        let resample = |src: &[f32]| -> Vec<f32> {
            let mut data = vec![0.0f32; out_len];
            for (i, v) in data.iter_mut().enumerate() {
                let pos = i as f64 * src_rate as f64 / sr as f64;
                let i0 = pos.floor() as usize;
                if i0 >= src.len() {
                    break;
                }
                let frac = (pos - i0 as f64) as f32;
                let a = src[i0];
                let b = if i0 + 1 < src.len() { src[i0 + 1] } else { 0.0 };
                *v = a * (1.0 - frac) + b * frac;
            }
            data
        };
        let mut data_l = resample(ir_l);
        let stereo_r = ir_r.map(resample);
        let mut data_r = stereo_r.unwrap_or_else(|| data_l.clone());
        // Energy-normalise with the average channel energy so stereo image is kept.
        let e_l: f32 = data_l.iter().map(|x| x * x).sum();
        let e_r: f32 = data_r.iter().map(|x| x * x).sum();
        let energy = 0.5 * (e_l + e_r);
        if energy > 1e-12 {
            let g = 1.0 / energy.sqrt();
            for v in data_l.iter_mut() {
                *v *= g;
            }
            for v in data_r.iter_mut() {
                *v *= g;
            }
        }
        let parts = ((out_len + CONV_N - 1) / CONV_N).clamp(1, 200);
        let delay = ((sr * 0.003) as isize).max(0);
        let left_is_mono = ir_r.is_none();
        let mut h_l = vec![Complex::default(); parts * CONV_FFT];
        let mut h_r = vec![Complex::default(); parts * CONV_FFT];
        let mut buf = vec![Complex::default(); CONV_FFT];
        for p in 0..parts {
            for (i, c) in buf.iter_mut().enumerate() {
                c.re = 0.0;
                c.im = 0.0;
                if i < CONV_N {
                    let idx = p * CONV_N + i;
                    if idx < data_l.len() {
                        c.re = data_l[idx];
                    }
                }
            }
            fft(&mut buf, false);
            h_l[p * CONV_FFT..(p + 1) * CONV_FFT].copy_from_slice(&buf);

            for (i, c) in buf.iter_mut().enumerate() {
                c.re = 0.0;
                c.im = 0.0;
                if i < CONV_N {
                    if left_is_mono {
                        let idx = (p * CONV_N + i) as isize - delay;
                        if idx >= 0 && (idx as usize) < data_r.len() {
                            c.re = data_r[idx as usize] * 0.96;
                        }
                    } else {
                        let idx = p * CONV_N + i;
                        if idx < data_r.len() {
                            c.re = data_r[idx];
                        }
                    }
                }
            }
            fft(&mut buf, false);
            h_r[p * CONV_FFT..(p + 1) * CONV_FFT].copy_from_slice(&buf);
        }
        Self {
            parts,
            h_l,
            h_r,
            ch_l: ConvChannel::new(parts),
            ch_r: ConvChannel::new(parts),
        }
    }

    /// One stereo frame. Like `Reverb::process`, the returned pair is the dry
    /// input plus the wet tail, so the engine can add it to the mix bus.
    #[inline]
    pub fn process(&mut self, l: f32, r: f32) -> (f32, f32) {
        let parts = self.parts;
        let wl = self.ch_l.process(l, &self.h_l, parts);
        let wr = self.ch_r.process(r, &self.h_r, parts);
        (l + wl, r + wr)
    }
}

#[cfg(test)]
mod conv_tests {
    use super::*;

    #[test]
    fn convolution_impulse_lands_at_ir_offset_after_block_latency() {
        let mut ir = vec![0.0f32; 64];
        ir[10] = 0.5; // energy 0.25 -> normalised to 1.0
        let mut conv = ConvReverb::new(&ir, None, 48000.0, 48000.0);
        let n = CONV_N * 2 + 128;
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            let x = if i == 0 { 1.0 } else { 0.0 };
            out.push(conv.process(x, x).0);
        }
        assert!((out[0] - 1.0).abs() < 1e-4, "dry passes through");
        let expected = CONV_N + 10;
        assert!(
            (out[expected] - 1.0).abs() < 1e-3,
            "wet impulse at {expected} = {}",
            out[expected]
        );
        let energy: f32 = out.iter().skip(1).map(|v| v * v).sum();
        assert!(
            (energy - 1.0).abs() < 0.02,
            "energy-normalised IR should preserve impulse energy, got {energy}"
        );
    }

    #[test]
    fn stereo_ir_drives_left_and_right_differently() {
        let mut il = vec![0.0f32; 64];
        let mut ir = vec![0.0f32; 64];
        il[10] = 0.5;
        ir[20] = 0.5;
        let mut conv = ConvReverb::new(&il, Some(&ir), 48000.0, 48000.0);
        let n = CONV_N * 2 + 128;
        let mut out_l = Vec::with_capacity(n);
        let mut out_r = Vec::with_capacity(n);
        for i in 0..n {
            let x = if i == 0 { 1.0 } else { 0.0 };
            let (l, r) = conv.process(x, x);
            out_l.push(l);
            out_r.push(r);
        }
        assert!(
            (out_l[CONV_N + 10] - 1.0).abs() < 1e-3,
            "left impulse at 10: {}",
            out_l[CONV_N + 10]
        );
        assert!(
            (out_r[CONV_N + 20] - 1.0).abs() < 1e-3,
            "right impulse at 20: {}",
            out_r[CONV_N + 20]
        );
    }
}


#[cfg(test)]
mod fast_sin_tests {
    use super::fast_sin;

    #[test]
    fn fast_sin_stays_close_everywhere() {
        for i in 0..200 {
            let x = i as f32 * 0.1 - 10.0;
            let err = (fast_sin(x) - x.sin()).abs();
            assert!(err < 0.002, "x={x} fast={} sin={} err={err}", fast_sin(x), x.sin());
        }
    }
}
