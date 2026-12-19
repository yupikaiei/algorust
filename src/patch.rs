//! Compiles a parsed Pulse program into a runtime [`Patch`].

use std::collections::BTreeMap;
use std::fmt;

use crate::ast::{Expr, Param, Program, Value};
use crate::lexer::Error;
use crate::parser;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wave {
    Sine,
    Saw,
    Square,
    Tri,
    Supersaw,
    Fm,
    Noise,
    Vox,
}

impl Wave {
    pub fn parse(s: &str) -> Option<Wave> {
        Some(match s {
            "sine" | "sin" => Wave::Sine,
            "saw" => Wave::Saw,
            "square" | "sqr" => Wave::Square,
            "tri" | "triangle" => Wave::Tri,
            "supersaw" | "super" => Wave::Supersaw,
            "fm" => Wave::Fm,
            "noise" => Wave::Noise,
            "vox" | "voice" | "formant" => Wave::Vox,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LfoShape {
    Sine,
    Tri,
    Saw,
    Square,
    Random,
}

impl LfoShape {
    pub fn parse(s: &str) -> Option<LfoShape> {
        Some(match s {
            "sine" | "sin" => LfoShape::Sine,
            "tri" | "triangle" => LfoShape::Tri,
            "saw" | "ramp" => LfoShape::Saw,
            "square" | "sqr" => LfoShape::Square,
            "random" | "sample" | "sh" => LfoShape::Random,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Drum {
    Kick,
    Snare,
    Hat,
    OpenHat,
    Clap,
    Tom,
    Rim,
    Sub,
    Crash,
    Zap,
}

impl Drum {
    pub fn parse(s: &str) -> Option<Drum> {
        Some(match s {
            "kick" | "bd" | "bassdrum" => Drum::Kick,
            "snare" | "sd" => Drum::Snare,
            "hat" | "hh" | "closedhat" => Drum::Hat,
            "openhat" | "oh" | "ohat" => Drum::OpenHat,
            "clap" | "cp" => Drum::Clap,
            "tom" => Drum::Tom,
            "rim" | "click" => Drum::Rim,
            "sub" => Drum::Sub,
            "crash" | "cymbal" => Drum::Crash,
            "zap" | "laser" => Drum::Zap,
            _ => return None,
        })
    }
}

/// One instrument's sound design. Drum tracks set `drum`; melodic tracks use
/// the oscillator/filter fields.
#[derive(Debug, Clone)]
pub struct VoiceParams {
    pub drum: Option<Drum>,
    pub wave: Wave,
    pub unison: u32,
    pub detune: f32,
    pub fm_ratio: f32,
    pub fm_index: f32,
    pub cutoff: f32,
    /// Set when the patch actually asked for a cutoff, so drums (which bypass
    /// the filter by default) can be filtered on purpose.
    pub cut_set: bool,
    pub res: f32,
    pub fenv: f32,
    pub drive: f32,
    pub attack: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32,
    pub gain: f32,
    pub pan: f32,
    pub pitch: f32,
    /// Sidechain depth: 0 = never ducks, 0.6 = loses 60% of level under a kick.
    pub duck: f32,
    /// Portamento time in seconds: 0 = none.
    pub glide: f32,
    /// Loaded WAVs this track plays instead of synthesising a voice. More than
    /// one turns the track into a round-robin bank, cycled hit by hit.
    pub samples: Vec<std::sync::Arc<crate::sample::Sample>>,
    /// Loop the sample (inside the selected slice) instead of playing once.
    pub loop_sample: bool,
    /// Play only a region of the sample: offset and span are fractions 0..1.
    pub sample_offset: f32,
    pub sample_span: f32,
    /// Divide the region into `slice_count` equal slices (0/1 = whole region).
    pub slice_count: u32,
    /// This track re-arms the sidechain envelope like a kick does.
    pub pump: bool,
    /// True when the patch explicitly set any ADSR stage.
    pub env_set: bool,
    /// Bitcrush amount 0..1 (sample-and-hold + bit-depth reduction).
    pub crush: f32,
    /// Per-voice chorus depth 0..1.
    pub chorus: f32,
    /// Pitch modulation rate in Hz and depth in semitones (siren, wobble).
    pub lfo: f32,
    pub lfo_depth: f32,
    /// Filter modulation depth, in octaves (a wah pedal).
    pub lfo_cut: f32,
    pub len: Option<f64>,
    pub send_delay: f32,
    pub send_rev: f32,
    /// Convolution-reverb send (needs a top-level `ir`).
    pub send_conv: f32,
    /// Shape of the pitch/filter LFO.
    pub lfo_shape: LfoShape,
    /// Per-track mix: shelves in dB and a gentle compressor 0..1.
    pub eq_low: f32,
    pub eq_high: f32,
    pub comp: f32,
    /// Optional transient-derived slice cuts as fractions 0..1 (`autoslice`).
    pub sample_cuts: Vec<f32>,
}

impl Default for VoiceParams {
    fn default() -> Self {
        Self {
            drum: None,
            wave: Wave::Saw,
            unison: 1,
            detune: 0.08,
            fm_ratio: 2.0,
            fm_index: 2.0,
            cutoff: 2400.0,
            cut_set: false,
            res: 0.25,
            fenv: 0.0,
            drive: 0.0,
            attack: 0.004,
            decay: 0.18,
            sustain: 0.55,
            release: 0.16,
            gain: 0.8,
            pan: 0.0,
            pitch: 0.0,
            duck: 0.0,
            glide: 0.0,
            samples: Vec::new(),
            loop_sample: false,
            sample_offset: 0.0,
            sample_span: 1.0,
            slice_count: 0,
            pump: false,
            env_set: false,
            crush: 0.0,
            chorus: 0.0,
            lfo: 0.0,
            lfo_depth: 0.0,
            lfo_cut: 0.0,
            len: None,
            send_delay: 0.0,
            send_rev: 0.08,
            send_conv: 0.0,
            lfo_shape: LfoShape::Sine,
            eq_low: 0.0,
            eq_high: 0.0,
            comp: 0.0,
            sample_cuts: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Step {
    pub on: bool,
    pub accent: f32,
}

impl Step {
    pub const OFF: Step = Step {
        on: false,
        accent: 1.0,
    };
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NoteStep {
    Rest,
    Hold,
    Deg(i32),
}

#[derive(Debug, Clone)]
pub struct Track {
    pub name: String,
    pub steps: Vec<Step>,
    /// Extra rhythms the arrangement can ask for: `hat#2` plays `variants[1]`.
    pub variants: Vec<(Vec<Step>, Option<Vec<NoteStep>>)>,
    pub notes: Option<Vec<NoteStep>>,
    /// Per-step velocity multipliers, if the patch gave a `vel` list.
    pub vel: Vec<f32>,
    /// Per-step slice index for sample slicing, if the patch gave `slices`.
    pub slices: Vec<i32>,
    pub chord: Vec<i32>,
    pub step_beats: f64,
    /// Overrides the global swing for this track (0.5 = straight).
    pub swing: Option<f64>,
    pub params: VoiceParams,
    pub chance: f32,
    pub humanize: f32,
}

impl Track {
    pub fn len_steps(&self) -> usize {
        let a = self.steps.len();
        let b = self.notes.as_ref().map(|n| n.len()).unwrap_or(0);
        a.max(b).max(1)
    }

    /// The steps for a chosen variant (None or an unknown index = default).
    pub fn variant_steps(&self, sel: Option<usize>) -> &[Step] {
        match sel.and_then(|i| self.variants.get(i)) {
            Some((s, _)) => s,
            None => &self.steps,
        }
    }

    pub fn variant_notes(&self, sel: Option<usize>) -> Option<&[NoteStep]> {
        match sel.and_then(|i| self.variants.get(i)) {
            Some((_, n)) => n.as_deref(),
            None => self.notes.as_deref(),
        }
    }

    pub fn variant_len(&self, sel: Option<usize>) -> usize {
        let a = self.variant_steps(sel).len();
        let b = self.variant_notes(sel).map(|n| n.len()).unwrap_or(0);
        a.max(b).max(1)
    }

    pub fn variant_step(&self, sel: Option<usize>, i: usize) -> Step {
        let s = self.variant_steps(sel);
        s[i % s.len().max(1)]
    }

    pub fn variant_note(&self, sel: Option<usize>, i: usize) -> NoteStep {
        match self.variant_notes(sel) {
            Some(n) if !n.is_empty() => n[i % n.len()],
            _ => NoteStep::Deg(0),
        }
    }

    pub fn step_at(&self, i: usize) -> Step {
        let s = self.steps[i % self.steps.len().max(1)];
        s
    }

    pub fn note_at(&self, i: usize) -> NoteStep {
        match &self.notes {
            None => NoteStep::Deg(0),
            Some(n) if n.is_empty() => NoteStep::Deg(0),
            Some(n) => n[i % n.len()],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scale {
    Chromatic,
    Major,
    Minor,
    Dorian,
    Phrygian,
    Lydian,
    Mixolydian,
    HarmonicMinor,
    PentaMajor,
    PentaMinor,
}

impl Scale {
    pub fn parse(s: &str) -> Option<Scale> {
        Some(match s {
            "chromatic" => Scale::Chromatic,
            "major" | "ionian" => Scale::Major,
            "minor" | "aeolian" => Scale::Minor,
            "dorian" => Scale::Dorian,
            "phrygian" => Scale::Phrygian,
            "lydian" => Scale::Lydian,
            "mixolydian" => Scale::Mixolydian,
            "harmonic" | "harmonicminor" => Scale::HarmonicMinor,
            "penta" | "pentamajor" => Scale::PentaMajor,
            "pentaminor" | "pentatonic" => Scale::PentaMinor,
            _ => return None,
        })
    }

    pub const fn intervals(self) -> &'static [i32] {
        match self {
            Scale::Chromatic => &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
            Scale::Major => &[0, 2, 4, 5, 7, 9, 11],
            Scale::Minor => &[0, 2, 3, 5, 7, 8, 10],
            Scale::Dorian => &[0, 2, 3, 5, 7, 9, 10],
            Scale::Phrygian => &[0, 1, 3, 5, 7, 8, 10],
            Scale::Lydian => &[0, 2, 4, 6, 7, 9, 11],
            Scale::Mixolydian => &[0, 2, 4, 5, 7, 9, 10],
            Scale::HarmonicMinor => &[0, 2, 3, 5, 7, 8, 11],
            Scale::PentaMajor => &[0, 2, 4, 7, 9],
            Scale::PentaMinor => &[0, 3, 5, 7, 10],
        }
    }

    /// Maps a (possibly negative, possibly beyond one octave) scale degree to
    /// semitones above the root.
    pub fn semitone(self, degree: i32) -> i32 {
        let iv = self.intervals();
        let oct = iv.len() as i32;
        let o = degree.div_euclid(oct);
        let i = degree.rem_euclid(oct) as usize;
        o * 12 + iv[i]
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum StageValue {
    Num(f64),
    Text(String),
    Route(Expr),
}

#[derive(Debug, Clone)]
pub struct StageParam {
    pub key: String,
    pub value: StageValue,
}

#[derive(Debug, Clone)]
pub struct Stage {
    pub shader: String,
    pub palette: String,
    pub params: Vec<StageParam>,
}

impl Default for Stage {
    fn default() -> Self {
        Self {
            shader: "tunnel".into(),
            palette: "ultraviolet".into(),
            params: Vec::new(),
        }
    }
}

impl Stage {
    pub fn num(&self, key: &str) -> Option<f64> {
        self.params
            .iter()
            .find(|p| p.key == key)
            .and_then(|p| match &p.value {
                StageValue::Num(n) => Some(*n),
                _ => None,
            })
    }
    pub fn text(&self, key: &str) -> Option<&str> {
        self.params
            .iter()
            .find(|p| p.key == key)
            .and_then(|p| match &p.value {
                StageValue::Text(s) => Some(s.as_str()),
                _ => None,
            })
    }
}

#[derive(Debug, Clone)]
pub struct Patch {
    pub title: String,
    pub bpm: f64,
    pub seed: u64,
    pub swing: f64,
    pub master: f64,
    pub root_hz: f64,
    pub scale: Scale,
    pub tracks: Vec<Track>,
    /// Written song structure: bar ranges and the tracks that play in them.
    /// Empty means every track plays all the time (a loop).
    pub arrangement: Vec<Arrange>,
    /// Global parameter moves: risers, filter sweeps, fades.
    pub automation: Vec<AutoLine>,
    /// Master bus: a gentle 2-band shelf pair and glue compression.
    pub eq_low: f32,
    pub eq_high: f32,
    pub glue: f32,
    /// Limiter ceiling, linear (0.95 ≈ -0.4 dBFS).
    pub ceiling: f32,
    /// Optional convolution-reverb impulse response WAV.
    pub ir: Option<std::sync::Arc<crate::sample::Sample>>,
    /// Delay time in beats (default 0.1875 when absent).
    pub delay_sync: Option<f64>,
    pub stage: Stage,
}

/// One line of the `arrange` block: bars [start, end) play exactly these tracks.
#[derive(Debug, Clone, PartialEq)]
pub struct Arrange {
    pub start: f64,
    pub end: f64,
    pub tracks: Vec<String>,
    /// `(track, variant)` overrides for this range; variant 0 is the default.
    pub variants: Vec<(String, usize)>,
}

/// One line of the `automate` block: a parameter glides across a bar range.
#[derive(Debug, Clone, PartialEq)]
pub struct AutoLine {
    pub start: f64,
    pub end: f64,
    /// `None` means every track (or the master bus, for `Param::Master`).
    pub track: Option<String>,
    pub param: crate::automation::Param,
    pub from: f32,
    pub to: f32,
}

impl Arrange {
    pub fn label(&self) -> String {
        format!("{:.0}-{:.0}", self.start, self.end)
    }
}

impl Patch {
    /// Which tracks the written arrangement lets play at this bar.
    ///
    /// No arrangement means everything plays. Bars covered by no entry are
    /// silent, which is how you write a breakdown or an ending.
    pub fn arranged(&self, track: &str, bar: f64) -> bool {
        if self.arrangement.is_empty() {
            return true;
        }
        match self
            .arrangement
            .iter()
            .rev()
            .find(|a| bar >= a.start && bar < a.end)
        {
            Some(a) => a.tracks.iter().any(|t| t == track),
            None => false,
        }
    }

    /// Which rhythm variant a track should play at this bar (0 = default).
    pub fn variant_at(&self, track: &str, bar: f64) -> Option<usize> {
        self.arrange_at(bar)
            .and_then(|a| {
                a.variants
                    .iter()
                    .find(|(name, _)| name == track)
                    .map(|(_, v)| *v)
            })
            .filter(|v| *v > 0)
    }

    /// The arrangement entry covering this bar, if any.
    pub fn arrange_at(&self, bar: f64) -> Option<&Arrange> {
        self.arrangement
            .iter()
            .rev()
            .find(|a| bar >= a.start && bar < a.end)
    }
    pub fn track_index(&self, name: &str) -> Option<usize> {
        self.tracks.iter().position(|t| t.name == name)
    }

    /// How loud and busy the patch is, on a 0..1 scale. Used by the agent to
    /// steer a set and shown by `algorust check`.
    ///
    /// The divisor is calibrated so a four-on-the-floor patch with a full kit
    /// lands around 0.6, i.e. most of the 0..1 range is musically reachable.
    pub fn energy(&self) -> f64 {
        if self.tracks.is_empty() {
            return 0.0;
        }
        let mut total = 0.0;
        for t in &self.tracks {
            let density =
                t.steps.iter().filter(|s| s.on).count() as f64 / t.steps.len().max(1) as f64;
            let bright = (t.params.cutoff as f64 / 5000.0).clamp(0.1, 1.4);
            let chord = 1.0 + (t.chord.len().saturating_sub(1)) as f64 * 0.06;
            let drum = if t.params.drum.is_some() { 0.85 } else { 1.0 };
            total += t.params.gain as f64 * (0.3 + density) * (0.35 + bright) * chord * drum;
        }
        (total / self.tracks.len() as f64 / 0.42).clamp(0.0, 1.0)
    }

    pub fn summary(&self) -> String {
        let mut s = String::new();
        s.push_str(&format!(
            "{}  •  {} BPM  •  {}  •  swing {:.0}%  •  master {:.2}\n",
            if self.title.is_empty() {
                "untitled"
            } else {
                &self.title
            },
            self.bpm,
            scale_name(self.scale),
            (self.swing - 0.5).max(0.0) * 200.0,
            self.master
        ));
        for t in &self.tracks {
            let sound = match t.params.drum {
                Some(d) => format!("drum:{d}"),
                None => format!("{:?}", t.params.wave).to_lowercase(),
            };
            let bars = step_pattern(t).chars().take(32).collect::<String>();
            s.push_str(&format!(
                "  {:<10} {:<10} {:>3} steps  {:<2} note{}  {}\n",
                t.name,
                sound,
                t.len_steps(),
                if t.notes.is_some() { "on" } else { "off" },
                if t.chord.len() > 1 {
                    format!(" chord({})", t.chord.len())
                } else {
                    String::new()
                },
                bars
            ));
        }
        if !self.arrangement.is_empty() {
            for a in &self.arrangement {
                s.push_str(&format!(
                    "  bars {:>4}-{:<4} {}\n",
                    a.start,
                    a.end,
                    a.tracks.join(" ")
                ));
            }
        }
        s.push_str(&format!(
            "  stage    {} / {}\n  energy   {:.2}\n",
            self.stage.shader,
            self.stage.palette,
            self.energy()
        ));
        s
    }
}

impl fmt::Display for Drum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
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
        };
        f.write_str(s)
    }
}

fn scale_name(s: Scale) -> &'static str {
    match s {
        Scale::Chromatic => "chromatic",
        Scale::Major => "major",
        Scale::Minor => "minor",
        Scale::Dorian => "dorian",
        Scale::Phrygian => "phrygian",
        Scale::Lydian => "lydian",
        Scale::Mixolydian => "mixolydian",
        Scale::HarmonicMinor => "harmonic minor",
        Scale::PentaMajor => "pentatonic major",
        Scale::PentaMinor => "pentatonic minor",
    }
}

#[cfg(test)]
mod arrange_tests {
    use super::*;

    const SONG: &str = r#"
bpm 140
track kick {
  seq "x..."
  sound kick
}
track hat {
  seq "x.x."
  sound hat
}
arrange {
  bars "0-4 kick"
  bars "4-8 kick hat"
}
"#;

    #[test]
    fn arrangement_gates_bars() {
        let p = compile(SONG).unwrap();
        assert_eq!(p.arrangement.len(), 2);
        assert!(p.arranged("kick", 0.0));
        assert!(p.arranged("kick", 7.9));
        assert!(
            !p.arranged("hat", 1.0),
            "hat must be out in the first section"
        );
        assert!(p.arranged("hat", 4.0), "hat must be in after bar 4");
        assert!(!p.arranged("hat", 99.0), "bars outside the map are silent");
        assert!(!p.arranged("kick", 99.0));
        assert!(p.arrange_at(5.0).is_some());
    }

    #[test]
    fn a_loop_without_arrangement_plays_everything() {
        let src = "track kick {\n  seq \"x...\"\n  sound kick\n}";
        let p = compile(src).unwrap();
        assert!(p.arrangement.is_empty());
        assert!(p.arranged("anything", 123.0));
    }

    #[test]
    fn overlapping_ranges_are_rejected() {
        let src = "track kick {\n  seq \"x...\"\n  sound kick\n}\narrange {\n  bars \"0-8 kick\"\n  bars \"4-8 kick\"\n}";
        let err = compile(src).unwrap_err();
        assert!(err.iter().any(|e| e.msg.contains("overlap")), "{err:?}");
    }

    #[test]
    fn unknown_tracks_are_rejected() {
        let src = "track kick {\n  seq \"x...\"\n  sound kick\n}\narrange {\n  bars \"0-8 kick nosuch\"\n}";
        let err = compile(src).unwrap_err();
        assert!(
            err.iter().any(|e| e.msg.contains("unknown track `nosuch`")),
            "{err:?}"
        );
    }

    #[test]
    fn bad_ranges_are_rejected() {
        for bad in ["0", "8-4", "x-y", "0-4-8"] {
            let src = format!(
                "track kick {{\n  seq \"x...\"\n  sound kick\n}}\narrange {{\n  bars \"{bad} kick\"\n}}"
            );
            assert!(compile(&src).is_err(), "range `{bad}` should not parse");
        }
    }

    #[test]
    fn modulation_parameters_land() {
        let src = "track a {\n  seq \"x...\"\n  lfo 2\n  lfo_depth 7\n  lfo_cut 1.5\n}";
        let p = compile(src).unwrap();
        assert_eq!(p.tracks[0].params.lfo, 2.0);
        assert_eq!(p.tracks[0].params.lfo_depth, 7.0);
        assert_eq!(p.tracks[0].params.lfo_cut, 1.5);
    }
}

fn step_pattern(t: &Track) -> String {
    let mut s = String::new();
    for st in t.steps.iter().take(32) {
        s.push(if st.on {
            if st.accent > 1.0 { 'X' } else { 'x' }
        } else {
            '.'
        });
    }
    s
}

pub const TRACK_PARAMS: &[&str] = &[
    "seq",
    "euclid",
    "notes",
    "chord",
    "step",
    "sound",
    "inst",
    "osc",
    "unison",
    "detune",
    "fm",
    "fmi",
    "cutoff",
    "res",
    "fenv",
    "drive",
    "attack",
    "decay",
    "sustain",
    "release",
    "gain",
    "pan",
    "pitch",
    "len",
    "chance",
    "humanize",
    "delay",
    "reverb",
    "mute",
    "lfo",
    "lfo_depth",
    "lfo_cut",
    "duck",
    "glide",
    "sample",
    "loop",
    "slices",
    "slice",
    "offset",
    "span",
    "pump",
    "crush",
    "chorus",
    "lfo_shape",
    "stretch",
    "tempo",
    "autoslice",
    "conv",
    "eq_low",
    "eq_high",
    "comp",
    "vel",
    "swing",
];

pub const GLOBALS: &[&str] = &[
    "bpm", "seed", "swing", "master", "root", "scale", "title", "eq_low", "eq_high", "glue",
    "ceiling", "ir", "delay_sync",
];

pub const STAGE_PARAMS: &[&str] = &[
    "shader", "palette", "hue", "sat", "bright", "speed", "zoom", "warp", "glow", "grain", "flash",
    "spin", "size", "bloom", "trails", "glitch", "aberration", "scan", "particles", "layer",
    "layer_mix", "overlay",
];

/// Compiles Pulse source into a [`Patch`].
pub fn compile(src: &str) -> Result<Patch, Vec<Error>> {
    let prog = parser::parse(src)?;
    let mut c = Compiler::default();
    match c.run(&prog) {
        Ok(patch) => Ok(patch),
        Err(errs) => Err(errs),
    }
}

#[derive(Default)]
struct Compiler {
    errors: Vec<Error>,
    bpm: f64,
}

impl Compiler {
    fn run(&mut self, prog: &Program) -> Result<Patch, Vec<Error>> {
        let mut patch = Patch {
            title: String::new(),
            bpm: 128.0,
            seed: 1,
            swing: 0.5,
            master: 0.85,
            root_hz: 55.0,
            scale: Scale::Minor,
            tracks: Vec::new(),
            arrangement: Vec::new(),
            automation: Vec::new(),
            eq_low: 0.0,
            eq_high: 0.0,
            glue: 0.0,
            ceiling: 0.95,
            ir: None,
            delay_sync: None,
            stage: Stage::default(),
        };

        for g in &prog.globals {
            match g.key.as_str() {
                "bpm" => match self.num(g) {
                    Ok(v) if (20.0..=400.0).contains(&v) => patch.bpm = v,
                    Ok(v) => self
                        .errors
                        .push(Error::new(g.line, format!("bpm {v} is out of range (20..=400)"))),
                    Err(e) => self.errors.push(e),
                },
                "seed" => match self.num(g) {
                    Ok(v) => patch.seed = v as u64,
                    Err(e) => self.errors.push(e),
                },
                "swing" => match self.num(g) {
                    Ok(v) if (0.0..=0.95).contains(&v) => patch.swing = v,
                    Ok(v) => self.errors.push(Error::new(
                        g.line,
                        format!("swing {v} is out of range (0.0..=0.95, 0.5 = straight)"),
                    )),
                    Err(e) => self.errors.push(e),
                },
                "master" => match self.num(g) {
                    Ok(v) => patch.master = v.clamp(0.0, 1.5),
                    Err(e) => self.errors.push(e),
                },
                "eq_low" => match self.num(g) {
                    Ok(v) => patch.eq_low = v.clamp(-12.0, 12.0) as f32,
                    Err(e) => self.errors.push(e),
                },
                "eq_high" => match self.num(g) {
                    Ok(v) => patch.eq_high = v.clamp(-12.0, 12.0) as f32,
                    Err(e) => self.errors.push(e),
                },
                "glue" => match self.num(g) {
                    Ok(v) => patch.glue = v.clamp(0.0, 1.0) as f32,
                    Err(e) => self.errors.push(e),
                },
                "ceiling" => match self.num(g) {
                    Ok(v) if (0.5..=1.0).contains(&v) => patch.ceiling = v as f32,
                    Ok(v) => self
                        .errors
                        .push(Error::new(g.line, format!("ceiling {v} is out of range (0.5..=1.0)"))),
                    Err(e) => self.errors.push(e),
                },
                "root" => match self.num(g) {
                    Ok(v) if (20.0..=2000.0).contains(&v) => patch.root_hz = v,
                    Ok(v) => self
                        .errors
                        .push(Error::new(g.line, format!("root {v} Hz is out of range (20..2000)"))),
                    Err(e) => self.errors.push(e),
                },
                "scale" => match g.value.text() {
                    Some(t) => match Scale::parse(t) {
                        Some(s) => patch.scale = s,
                        None => self.errors.push(Error::new(
                            g.line,
                            format!("unknown scale `{t}` (try major, minor, dorian, phrygian, lydian, mixolydian, penta, pentaminor)"),
                        )),
                    },
                    None => self
                        .errors
                        .push(Error::new(g.line, "scale expects a name, e.g. `scale minor`")),
                },
                "title" => match g.value.text() {
                    Some(t) => patch.title = t.to_string(),
                    None => self.errors.push(Error::new(g.line, "title expects a quoted string")),
                },
                "ir" => match g.value.text() {
                    Some(t) => match crate::sample::load(std::path::Path::new(t)) {
                        Ok(s) => patch.ir = Some(std::sync::Arc::new(s)),
                        Err(e) => self.errors.push(Error::new(g.line, e)),
                    },
                    None => self
                        .errors
                        .push(Error::new(g.line, "ir expects a quoted WAV path")),
                },
                "delay_sync" => match self.num(g) {
                    Ok(v) if v > 0.0 => patch.delay_sync = Some(v.clamp(0.03125, 16.0)),
                    Ok(v) => self.errors.push(Error::new(
                        g.line,
                        format!("delay_sync {v} must be positive (beats)"),
                    )),
                    Err(e) => self.errors.push(e),
                },
                other => self.errors.push(Error::new(
                    g.line,
                    format!("unknown setting `{other}` — expected one of {}", GLOBALS.join(", ")),
                )),
            }
        }

        self.bpm = patch.bpm;
        let mut presets: BTreeMap<String, VoiceParams> = BTreeMap::new();
        for inst in &prog.insts {
            let mut p = VoiceParams::default();
            for param in &inst.params {
                self.apply_voice(param, &mut p, &format!("instrument `{}`", inst.name));
            }
            if presets.insert(inst.name.clone(), p).is_some() {
                self.errors.push(Error::new(
                    inst.line,
                    format!("instrument `{}` is defined twice", inst.name),
                ));
            }
        }

        let mut seen = BTreeMap::new();
        for t in &prog.tracks {
            if seen.insert(t.name.clone(), t.line).is_some() {
                self.errors.push(Error::new(
                    t.line,
                    format!("track `{}` is defined twice", t.name),
                ));
            }
            if let Some(track) = self.compile_track(t, &presets) {
                patch.tracks.push(track);
            }
        }

        if let Some(stage) = &prog.stage {
            patch.stage = self.compile_stage(stage);
        }

        if let Some(block) = &prog.arrange {
            self.compile_arrange(block, &mut patch);
        }

        if let Some(block) = &prog.automate {
            self.compile_automate(block, &mut patch);
        }

        // A patch with no tracks is a legitimate blank slate: the editor opens
        // on one and it plays silence until you write something.
        if self.errors.is_empty() {
            Ok(patch)
        } else {
            Err(std::mem::take(&mut self.errors))
        }
    }

    /// `automate { bars "0-16 cutoff 180 -> 2400" }` — risers, sweeps, fades.
    ///
    /// A line is: range, then either `param from [-> to]` (every track) or
    /// `track param from [-> to]`. `master` as a track targets the mix bus.
    fn compile_automate(&mut self, block: &crate::ast::Block, patch: &mut Patch) {
        use crate::automation::Param;
        for p in &block.params {
            if p.key != "bars" {
                self.errors.push(Error::new(
                    p.line,
                    "an `automate` line is: bars \"0-16 cutoff 180 -> 2400\"",
                ));
                continue;
            }
            let Some(text) = p.value.text() else {
                self.errors.push(Error::new(
                    p.line,
                    "`bars` expects a quoted automation line",
                ));
                continue;
            };
            let toks: Vec<&str> = text.split_whitespace().collect();
            if toks.len() < 2 {
                self.errors.push(Error::new(
                    p.line,
                    format!("`{text}` needs at least a range and a parameter"),
                ));
                continue;
            }
            let (start, end) = match parse_bar_range(toks[0]) {
                Ok(v) => v,
                Err(e) => {
                    self.errors.push(Error::new(p.line, e));
                    continue;
                }
            };
            // Shape 1: range param from [-> to]   Shape 2: range track param from [-> to]
            let (target, rest) = match Param::from_name(toks[1]) {
                Some(_) => (None, &toks[1..]),
                None => (Some(toks[1].to_string()), &toks[2..]),
            };
            let Some(param) = rest.first().and_then(|n| Param::from_name(n)) else {
                self.errors.push(Error::new(
                    p.line,
                    format!(
                        "unknown parameter `{}` — one of {}",
                        rest.first().copied().unwrap_or(""),
                        Param::NAMES.join(", ")
                    ),
                ));
                continue;
            };
            if let Some(name) = &target {
                if !patch.tracks.iter().any(|t| &t.name == name) && name != "master" {
                    self.errors.push(Error::new(
                        p.line,
                        format!("automation names unknown track `{name}`"),
                    ));
                    continue;
                }
            }
            let nums: Vec<f32> = rest[1..]
                .iter()
                .filter(|t| **t != "->")
                .filter_map(|t| t.parse::<f32>().ok())
                .collect();
            if nums.is_empty() {
                self.errors.push(Error::new(
                    p.line,
                    format!("`{text}` has no value — write e.g. `cutoff 180 -> 2400`"),
                ));
                continue;
            }
            let from = nums[0];
            let to = *nums.get(1).unwrap_or(&from);
            if !from.is_finite() || !to.is_finite() {
                self.errors
                    .push(Error::new(p.line, "automation values must be finite"));
                continue;
            }
            // `master` with the Master param: one target, no per-track lines.
            let track = match target.as_deref() {
                Some("master") => None,
                other => other.map(|s| s.to_string()),
            };
            let param = if target.as_deref() == Some("master") {
                Param::Master
            } else {
                param
            };
            patch.automation.push(AutoLine {
                start,
                end,
                track,
                param,
                from,
                to,
            });
        }
        patch.automation.sort_by(|a, b| {
            a.start
                .partial_cmp(&b.start)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
    }

    /// `arrange { bars "8-24 kick snare" }` — the written song map.
    fn compile_arrange(&mut self, block: &crate::ast::Block, patch: &mut Patch) {
        for p in &block.params {
            if p.key != "bars" {
                self.errors.push(Error::new(
                    p.line,
                    "an `arrange` line is: bars \"8-24 kick snare hat bass\"",
                ));
                continue;
            }
            let Some(text) = p.value.text() else {
                self.errors.push(Error::new(
                    p.line,
                    "`bars` expects a quoted range and track names",
                ));
                continue;
            };
            let mut words = text.split_whitespace();
            let Some(range) = words.next() else {
                self.errors.push(Error::new(
                    p.line,
                    "`bars` is missing its range, e.g. \"0-8\"",
                ));
                continue;
            };
            let (start, end) = match parse_bar_range(range) {
                Ok(v) => v,
                Err(e) => {
                    self.errors.push(Error::new(p.line, e));
                    continue;
                }
            };
            let mut tracks: Vec<String> = Vec::new();
            let mut variants: Vec<(String, usize)> = Vec::new();
            for w in words {
                match w.split_once('#') {
                    Some((name, n)) => {
                        let idx: usize = n.parse().unwrap_or(0);
                        if idx == 0 {
                            self.errors.push(Error::new(
                                p.line,
                                format!(
                                    "`{w}`: variants are numbered from 1 (`{name}#1` is the first)"
                                ),
                            ));
                            continue;
                        }
                        tracks.push(name.to_string());
                        variants.push((name.to_string(), idx));
                    }
                    None => tracks.push(w.to_string()),
                }
            }
            if tracks.is_empty() {
                self.errors.push(Error::new(
                    p.line,
                    format!("bars \"{range}\" names no tracks — list at least one"),
                ));
                continue;
            }
            for name in &tracks {
                if !patch.tracks.iter().any(|t| &t.name == name) {
                    self.errors.push(Error::new(
                        p.line,
                        format!("arrangement names unknown track `{name}`"),
                    ));
                }
            }
            for (name, idx) in &variants {
                match patch.tracks.iter().find(|t| &t.name == name) {
                    Some(t) if *idx > t.variants.len().max(1) => {
                        self.errors.push(Error::new(
                            p.line,
                            format!(
                                "`{name}#{idx}` has no such variant ({} defined)",
                                t.variants.len().max(1)
                            ),
                        ));
                    }
                    None => {}
                    _ => {}
                }
            }
            patch.arrangement.push(Arrange {
                start,
                end,
                tracks,
                variants,
            });
        }
        patch.arrangement.sort_by(|a, b| {
            a.start
                .partial_cmp(&b.start)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        // Overlaps make the map ambiguous, and the later line silently wins.
        for w in patch.arrangement.windows(2) {
            if w[1].start < w[0].end {
                self.errors.push(Error::new(
                    block.line,
                    format!(
                        "bars {} and {} overlap — every bar must belong to one section",
                        w[0].label(),
                        w[1].label()
                    ),
                ));
            }
        }
    }

    fn compile_track(
        &mut self,
        block: &crate::ast::Block,
        presets: &BTreeMap<String, VoiceParams>,
    ) -> Option<Track> {
        let mut params = VoiceParams::default();
        let mut steps: Option<Vec<Step>> = None;
        let mut notes: Option<Vec<NoteStep>> = None;
        let mut chord: Vec<i32> = vec![0];
        let mut step_beats = 0.25; // a sixteenth note
        let mut chance = 1.0f32;
        let mut humanize = 0.0f32;
        let mut muted = false;
        let mut vel: Vec<f32> = Vec::new();
        let mut slices: Vec<i32> = Vec::new();
        let mut stretch_ratio: Option<f32> = None;
        let mut source_tempo: Option<f32> = None;
        let mut autoslice = false;
        let mut swing: Option<f64> = None;
        let mut seqs: Vec<Vec<Step>> = Vec::new();
        let mut notes_list: Vec<Vec<NoteStep>> = Vec::new();

        // A preset must be resolved before any overrides are applied.
        if let Some(p) = block.params.iter().find(|p| p.key == "inst") {
            match p.value.text() {
                Some(name) => match presets.get(name) {
                    Some(pre) => params = pre.clone(),
                    None => {
                        self.errors.push(Error::new(
                            p.line,
                            format!("unknown instrument `{name}` (define it with `inst {name} {{ ... }}`)"),
                        ));
                    }
                },
                None => self
                    .errors
                    .push(Error::new(p.line, "`inst` expects an instrument name")),
            }
        }

        for p in &block.params {
            match p.key.as_str() {
                "seq" => match p.value.text() {
                    Some(s) => {
                        let pat = parse_seq(s);
                        seqs.push(pat.clone());
                        steps = Some(pat);
                    }
                    None => self.errors.push(Error::new(
                        p.line,
                        "`seq` expects a quoted pattern like \"x..x..x.\"",
                    )),
                },
                "euclid" => match &p.value {
                    Value::Const(Expr::Call(name, args)) if name == "euclid" => {
                        match euclid_args(args) {
                            Ok((k, n, rot)) => {
                                let mut pat = euclid_pattern(k, n);
                                if rot > 0 {
                                    let by = rot as usize % pat.len().max(1);
                                    pat.rotate_left(by);
                                }
                                steps = Some(
                                    pat.into_iter().map(|on| Step { on, accent: 1.0 }).collect(),
                                );
                            }
                            Err(e) => self.errors.push(Error::new(p.line, e)),
                        }
                    }
                    _ => self.errors.push(Error::new(
                        p.line,
                        "expected `euclid(hits, steps)` or `euclid(hits, steps, rotation)`",
                    )),
                },
                "notes" => match p.value.text() {
                    Some(s) => match parse_notes(s) {
                        Ok(n) => {
                            notes_list.push(n.clone());
                            notes = Some(n);
                        }
                        Err(e) => self.errors.push(Error::new(p.line, e)),
                    },
                    None => self
                        .errors
                        .push(Error::new(p.line, "`notes` expects a quoted pattern")),
                },
                "chord" => match parse_chord(&p.value) {
                    Ok(c) => chord = c,
                    Err(e) => self.errors.push(Error::new(p.line, e)),
                },
                "step" => match self.num(p) {
                    Ok(v) if v > 0.0 => step_beats = note_to_beats(v),
                    Ok(v) => self
                        .errors
                        .push(Error::new(p.line, format!("step {v} must be positive"))),
                    Err(e) => self.errors.push(e),
                },
                "chance" => match self.num(p) {
                    Ok(v) => chance = v.clamp(0.0, 1.0) as f32,
                    Err(e) => self.errors.push(e),
                },
                "humanize" => match self.num(p) {
                    Ok(v) => humanize = v.max(0.0) as f32,
                    Err(e) => self.errors.push(e),
                },
                "mute" => match self.num(p) {
                    Ok(v) => muted = v != 0.0,
                    Err(e) => self.errors.push(e),
                },
                "stretch" => match self.num(p) {
                    Ok(v) if v > 0.0 => stretch_ratio = Some((v as f32).clamp(0.25, 4.0)),
                    Ok(v) => self.errors.push(Error::new(
                        p.line,
                        format!("stretch {v} must be positive (1 = unchanged)"),
                    )),
                    Err(e) => self.errors.push(e),
                },
                "tempo" => match self.num(p) {
                    Ok(v) if v > 0.0 => source_tempo = Some(v as f32),
                    Ok(v) => self.errors.push(Error::new(
                        p.line,
                        format!("tempo {v} must be a positive source BPM"),
                    )),
                    Err(e) => self.errors.push(e),
                },
                "autoslice" => match self.num(p) {
                    Ok(v) => autoslice = v != 0.0,
                    Err(e) => self.errors.push(e),
                },
                "slices" => match p.value.text() {
                    Some(text) => {
                        let mut parsed: Vec<i32> = Vec::new();
                        let mut bad: Option<String> = None;
                        for w in text.split(|c: char| c.is_whitespace() || c == ',') {
                            if w.is_empty() {
                                continue;
                            }
                            match w.parse::<i32>() {
                                Ok(v) if v >= 0 => parsed.push(v),
                                _ => {
                                    bad = Some(w.to_string());
                                    break;
                                }
                            }
                        }
                        if let Some(w) = bad {
                            self.errors.push(Error::new(
                                p.line,
                                format!("`slices` expects whole numbers >= 0, got `{w}`"),
                            ));
                        } else if parsed.is_empty() {
                            self.errors.push(Error::new(
                                p.line,
                                "`slices` expects a list like \"0 2 1 3\"",
                            ));
                        } else {
                            slices = parsed;
                        }
                    }
                    None => self.errors.push(Error::new(
                        p.line,
                        "`slices` expects a quoted list like \"0 2 1 3\"",
                    )),
                },
                "sample" => match p.value.text() {
                    Some(text) => {
                        let path = std::path::Path::new(text);
                        match crate::sample::load(path) {
                            Ok(s) => params.samples.push(std::sync::Arc::new(s)),
                            Err(e) => self.errors.push(Error::new(p.line, e)),
                        }
                    }
                    None => self
                        .errors
                        .push(Error::new(p.line, "`sample` expects a quoted WAV path")),
                },
                "loop" => match self.num(p) {
                    Ok(v) => params.loop_sample = v != 0.0,
                    Err(e) => self.errors.push(e),
                },
                "vel" | "velocity" => match p.value.text() {
                    Some(s) => {
                        vel = s
                            .split(|c: char| c.is_whitespace() || c == ',')
                            .filter(|w| !w.is_empty())
                            .map(|w| w.parse::<f32>().unwrap_or(1.0).clamp(0.0, 2.0))
                            .collect();
                        if vel.is_empty() {
                            self.errors
                                .push(Error::new(p.line, "`vel` expects numbers"));
                        }
                    }
                    None => self.errors.push(Error::new(
                        p.line,
                        "`vel` expects a quoted list like \"1 .6 1 .8\"",
                    )),
                },
                "swing" => match self.num(p) {
                    Ok(v) if (0.0..=0.95).contains(&v) => swing = Some(v),
                    Ok(v) => self.errors.push(Error::new(
                        p.line,
                        format!("swing {v} is out of range (0.0..=0.95)"),
                    )),
                    Err(e) => self.errors.push(e),
                },
                "inst" => {}
                _ => self.apply_voice(p, &mut params, &format!("track `{}`", block.name)),
            }
        }

        // Offline sample processing that depends on more than one parameter:
        // time-stretch to the patch tempo (or explicit ratio), then auto-slice.
        let mut stretch_factor = stretch_ratio.unwrap_or(1.0);
        if let Some(src_bpm) = source_tempo {
            if self.bpm > 1.0 {
                stretch_factor *= src_bpm / self.bpm as f32;
            }
        }
        if (stretch_factor - 1.0).abs() > 1e-4 && !params.samples.is_empty() {
            for s in params.samples.iter_mut() {
                let stretched = crate::sample::stretch(s, stretch_factor);
                *s = std::sync::Arc::new(stretched);
            }
        }
        if autoslice {
            if let Some(first) = params.samples.first() {
                let cuts = crate::sample::detect_cuts(first);
                params.slice_count = (cuts.len().saturating_sub(1)).max(1) as u32;
                params.sample_cuts = cuts;
            } else {
                self.errors.push(Error::new(
                    block.line,
                    format!("track `{}` sets `autoslice` without a `sample`", block.name),
                ));
            }
        }

        if !slices.is_empty() && params.slice_count < 2 {
            self.errors.push(Error::new(
                block.line,
                format!(
                    "track `{}` uses `slices` without `slice N` — add `slice N` (N >= 2) to divide the sample",
                    block.name
                ),
            ));
        }

        // The first `seq`/`notes` pair is the default; later pairs are
        // alternates the arrangement can name as `track#n`.
        let mut variants: Vec<(Vec<Step>, Option<Vec<NoteStep>>)> = Vec::new();
        if !seqs.is_empty() {
            steps = Some(seqs[0].clone());
            for (i, seq) in seqs.iter().enumerate() {
                let notes_for = notes_list
                    .get(i)
                    .cloned()
                    .or_else(|| notes_list.first().cloned());
                variants.push((seq.clone(), notes_for));
            }
        }

        if steps.is_none() {
            match &notes {
                Some(n) => {
                    steps = Some(
                        n.iter()
                            .map(|ns| match ns {
                                NoteStep::Deg(_) => Step {
                                    on: true,
                                    accent: 1.0,
                                },
                                _ => Step::OFF,
                            })
                            .collect(),
                    );
                }
                None => {
                    self.errors.push(Error::new(
                        block.line,
                        format!(
                            "track `{}` has no rhythm: add `seq \"x...x...\"` or `euclid(4, 16)`",
                            block.name
                        ),
                    ));
                    return None;
                }
            }
        }

        if muted {
            params.gain = 0.0;
        }

        let steps = steps.unwrap();
        if steps.iter().all(|s| !s.on) {
            self.errors.push(Error::new(
                block.line,
                format!(
                    "track `{}` never triggers — its pattern is empty",
                    block.name
                ),
            ));
        }

        Some(Track {
            name: block.name.clone(),
            steps,
            variants,
            notes,
            vel,
            slices,
            chord,
            step_beats,
            swing,
            params,
            chance,
            humanize,
        })
    }

    fn apply_voice(&mut self, p: &Param, v: &mut VoiceParams, ctx: &str) {
        let key = p.key.as_str();
        macro_rules! num {
            () => {
                match self.num(p) {
                    Ok(x) => x as f32,
                    Err(e) => {
                        self.errors.push(e);
                        return;
                    }
                }
            };
        }
        match key {
            "sound" => match p.value.text() {
                Some(s) => match Drum::parse(s) {
                    Some(d) => v.drum = Some(d),
                    None => self.errors.push(Error::new(
                        p.line,
                        format!("unknown drum `{s}` (try kick, snare, hat, openhat, clap, tom, rim, sub, crash, zap)"),
                    )),
                },
                None => self.errors.push(Error::new(p.line, "`sound` expects a drum name")),
            },
            "osc" => match p.value.text() {
                Some(s) => match Wave::parse(s) {
                    Some(w) => v.wave = w,
                    None => self.errors.push(Error::new(
                        p.line,
                        format!("unknown oscillator `{s}` (try sine, saw, square, tri, supersaw, fm, noise, vox)"),
                    )),
                },
                None => self.errors.push(Error::new(p.line, "`osc` expects an oscillator name")),
            },
            "unison" => v.unison = num!().clamp(1.0, 8.0) as u32,
            "detune" => v.detune = num!(),
            "fm" => v.fm_ratio = num!(),
            "fmi" => v.fm_index = num!(),
            "cutoff" => {
                v.cutoff = num!().clamp(20.0, 20000.0);
                v.cut_set = true;
            }
            "res" => v.res = num!().clamp(0.0, 1.0),
            "fenv" => v.fenv = num!().clamp(-4.0, 6.0),
            "drive" => v.drive = num!().clamp(0.0, 8.0),
            "attack" => {
                v.attack = num!().max(0.0005);
                v.env_set = true;
            }
            "decay" => {
                v.decay = num!().max(0.001);
                v.env_set = true;
            }
            "sustain" => {
                v.sustain = num!().clamp(0.0, 1.0);
                v.env_set = true;
            }
            "release" => {
                v.release = num!().max(0.005);
                v.env_set = true;
            }
            "gain" => v.gain = num!().clamp(0.0, 4.0),
            "pan" => v.pan = num!().clamp(-1.0, 1.0),
            "duck" | "sidechain" => v.duck = num!().clamp(0.0, 1.0),
            "glide" | "portamento" => v.glide = num!().clamp(0.0, 2.0),
            "lfo" => v.lfo = num!().clamp(0.0, 20.0),
            "lfo_depth" | "wobble" => v.lfo_depth = num!().clamp(-24.0, 24.0),
            "lfo_cut" => v.lfo_cut = num!().clamp(0.0, 6.0),
            "pitch" => v.pitch = num!(),
            "len" => match self.num(p) {
                Ok(x) if x > 0.0 => v.len = Some(note_to_beats(x)),
                Ok(x) => self
                    .errors
                    .push(Error::new(p.line, format!("len {x} must be positive"))),
                Err(e) => self.errors.push(e),
            },
            "slice" => v.slice_count = num!().clamp(0.0, 64.0) as u32,
            "offset" => v.sample_offset = num!().clamp(0.0, 1.0),
            "span" => v.sample_span = num!().clamp(0.001, 1.0),
            "pump" => v.pump = num!() != 0.0,
            "crush" => v.crush = num!().clamp(0.0, 1.0),
            "chorus" => v.chorus = num!().clamp(0.0, 1.0),
            "conv" => v.send_conv = num!().clamp(0.0, 1.0),
            "eq_low" => v.eq_low = num!().clamp(-12.0, 12.0),
            "eq_high" => v.eq_high = num!().clamp(-12.0, 12.0),
            "comp" => v.comp = num!().clamp(0.0, 1.0),
            "lfo_shape" => match p.value.text() {
                Some(s) => match LfoShape::parse(s) {
                    Some(sh) => v.lfo_shape = sh,
                    None => self.errors.push(Error::new(
                        p.line,
                        format!("unknown lfo_shape `{s}` (try sine, tri, saw, square, random)"),
                    )),
                },
                None => self
                    .errors
                    .push(Error::new(p.line, "`lfo_shape` expects a shape name")),
            },
            "delay" => v.send_delay = num!().clamp(0.0, 1.0),
            "reverb" => v.send_rev = num!().clamp(0.0, 1.0),
            other => self.errors.push(Error::new(
                p.line,
                format!("unknown parameter `{other}` in {ctx} — expected one of {}", TRACK_PARAMS.join(", ")),
            )),
        }
    }

    fn compile_stage(&mut self, block: &crate::ast::Block) -> Stage {
        let mut stage = Stage::default();
        for p in &block.params {
            match p.key.as_str() {
                "shader" => match p.value.text() {
                    Some(s) => stage.shader = s.to_string(),
                    None => self
                        .errors
                        .push(Error::new(p.line, "`shader` expects a name")),
                },
                "palette" => match p.value.text() {
                    Some(s) => stage.palette = s.to_string(),
                    None => self
                        .errors
                        .push(Error::new(p.line, "`palette` expects a name")),
                },
                key if STAGE_PARAMS.contains(&key) => {
                    let value = match &p.value {
                        Value::Signal(e) => StageValue::Route(e.clone()),
                        Value::Const(e) => match e.text() {
                            Some(t) => StageValue::Text(t.to_string()),
                            None => match self.num(p) {
                                Ok(v) => StageValue::Num(v),
                                Err(err) => {
                                    self.errors.push(err);
                                    continue;
                                }
                            },
                        },
                    };
                    stage.params.push(StageParam {
                        key: key.to_string(),
                        value,
                    });
                }
                other => self.errors.push(Error::new(
                    p.line,
                    format!(
                        "unknown stage parameter `{other}` — expected one of {}",
                        STAGE_PARAMS.join(", ")
                    ),
                )),
            }
        }
        stage
    }

    fn num(&mut self, p: &Param) -> Result<f64, Error> {
        match &p.value {
            Value::Signal(_) => Err(Error::new(
                p.line,
                format!(
                    "`{}` cannot be a signal here — signals only work in `stage`",
                    p.key
                ),
            )),
            Value::Const(e) => eval_const(e).map_err(|msg| Error::new(p.line, msg)),
        }
    }
}

/// Evaluates a constant expression (no signals).
pub fn eval_const(e: &Expr) -> Result<f64, String> {
    match e {
        Expr::Num(n) => Ok(*n),
        Expr::Neg(inner) => Ok(-eval_const(inner)?),
        Expr::Bin(op, a, b) => {
            let a = eval_const(a)?;
            let b = eval_const(b)?;
            match op {
                crate::ast::BinOp::Add => Ok(a + b),
                crate::ast::BinOp::Sub => Ok(a - b),
                crate::ast::BinOp::Mul => Ok(a * b),
                crate::ast::BinOp::Div => {
                    if b.abs() < f64::EPSILON {
                        Err("division by zero".into())
                    } else {
                        Ok(a / b)
                    }
                }
                crate::ast::BinOp::Mod => {
                    if b.abs() < f64::EPSILON {
                        Err("division by zero".into())
                    } else {
                        Ok(a.rem_euclid(b))
                    }
                }
            }
        }
        Expr::Call(name, args) => {
            let vals: Result<Vec<f64>, String> = args.iter().map(eval_const).collect();
            let vals = vals?;
            match (name.as_str(), vals.len()) {
                ("sin", 1) => Ok(vals[0].sin()),
                ("cos", 1) => Ok(vals[0].cos()),
                ("abs", 1) => Ok(vals[0].abs()),
                ("min", 2) => Ok(vals[0].min(vals[1])),
                ("max", 2) => Ok(vals[0].max(vals[1])),
                ("pow", 2) => Ok(vals[0].powf(vals[1])),
                ("round", 1) => Ok(vals[0].round()),
                (n, _) => Err(format!(
                    "`{n}()` is not a known function (try sin, cos, abs, min, max, pow, round)"
                )),
            }
        }
        Expr::Sym(s) => Err(format!("expected a number, found the word `{s}`")),
        Expr::Str(s) => Err(format!("expected a number, found the string \"{s}\"")),
        Expr::List(_) => Err("expected a number, found a list".into()),
        Expr::Member(v, f) => Err(format!(
            "`{v}.{f}` is a live signal and cannot be used here"
        )),
    }
}

pub fn note_to_beats(note_value: f64) -> f64 {
    note_value * 4.0
}

/// Parses an arrangement range: `"0-8"` or `"8..16"`, in bars, end exclusive.
pub fn parse_bar_range(s: &str) -> Result<(f64, f64), String> {
    let bad = || format!("bad bar range `{s}` — write it as 0-8 or 8..16");
    let s = s.replace("..", "-");
    let mut it = s.split('-');
    let (a, b) = (it.next().unwrap_or(""), it.next().unwrap_or(""));
    if it.next().is_some() || a.is_empty() || b.is_empty() {
        return Err(bad());
    }
    let start: f64 = a.trim().parse().map_err(|_| bad())?;
    let end: f64 = b.trim().parse().map_err(|_| bad())?;
    if !(start.is_finite() && end.is_finite()) || end <= start {
        return Err(format!("bar range `{s}` must end after it starts"));
    }
    Ok((start, end))
}

pub fn parse_seq(s: &str) -> Vec<Step> {
    let mut out = Vec::new();
    for ch in s.chars() {
        match ch {
            'x' | 'o' | '*' => out.push(Step {
                on: true,
                accent: 1.0,
            }),
            'X' | 'O' => out.push(Step {
                on: true,
                accent: 1.35,
            }),
            '.' | '-' | ' ' | '_' => out.push(Step::OFF),
            other => {
                // Unknown characters are rests, but keep the grid length honest.
                let _ = other;
                out.push(Step::OFF);
            }
        }
    }
    if out.is_empty() {
        out.push(Step::OFF);
    }
    out
}

pub fn parse_notes(s: &str) -> Result<Vec<NoteStep>, String> {
    let mut out = Vec::new();
    for tok in s.split_whitespace() {
        let ns = match tok {
            "." | "r" | "~" => NoteStep::Rest,
            "-" | "_" => NoteStep::Hold,
            t => match t.parse::<i32>() {
                Ok(d) => NoteStep::Deg(d),
                Err(_) => {
                    return Err(format!(
                        "`{t}` is not a scale degree (use integers, `.` for rest or `-` to hold)"
                    ));
                }
            },
        };
        out.push(ns);
    }
    if out.is_empty() {
        return Err("`notes` pattern is empty".into());
    }
    Ok(out)
}

pub fn parse_chord(v: &Value) -> Result<Vec<i32>, String> {
    match v {
        Value::Signal(_) => Err("`chord` cannot be a signal".into()),
        Value::Const(Expr::List(items)) => {
            let mut out = Vec::new();
            for it in items {
                out.push(eval_const(it)? as i32);
            }
            Ok(out)
        }
        Value::Const(e) => {
            let name = e
                .text()
                .ok_or("`chord` expects a name like `maj`, `min`, `m7` or a list of intervals")?;
            let iv: &[i32] = match name {
                "maj" | "major" | "triad" => &[0, 4, 7],
                "min" | "minor" => &[0, 3, 7],
                "m7" | "min7" => &[0, 3, 7, 10],
                "maj7" => &[0, 4, 7, 11],
                "dim" => &[0, 3, 6],
                "aug" => &[0, 4, 8],
                "sus2" => &[0, 2, 7],
                "sus4" => &[0, 5, 7],
                "pow" | "fifth" => &[0, 7],
                "oct" | "octave" => &[0, 12],
                _ => {
                    return Err(format!(
                        "unknown chord `{name}` (try maj, min, m7, maj7, sus2, sus4, pow, oct)"
                    ));
                }
            };
            Ok(iv.to_vec())
        }
    }
}

fn euclid_args(args: &[Expr]) -> Result<(u32, u32, u32), String> {
    if args.len() < 2 || args.len() > 3 {
        return Err("`euclid` takes (hits, steps) or (hits, steps, rotation)".into());
    }
    let k = eval_const(&args[0])?;
    let n = eval_const(&args[1])?;
    let rot = if args.len() == 3 {
        eval_const(&args[2])?
    } else {
        0.0
    };
    if n < 1.0 {
        return Err("`euclid` needs at least one step".into());
    }
    Ok((k.max(0.0) as u32, n as u32, rot.max(0.0) as u32))
}

/// Euclidean rhythm via the standard Bjorklund recursion, rotated to start on
/// a hit (so `euclid(4, 16)` is `x...x...x...x...`).
pub fn euclid_pattern(k: u32, n: u32) -> Vec<bool> {
    let n = n.max(1) as usize;
    let k = (k as usize).min(n);
    if k == 0 {
        return vec![false; n];
    }
    if k == n {
        return vec![true; n];
    }
    let mut counts: Vec<usize> = Vec::new();
    let mut remainders: Vec<usize> = vec![k];
    let mut divisor = n - k;
    let mut level = 0usize;
    while remainders[level] > 1 {
        counts.push(divisor / remainders[level]);
        remainders.push(divisor % remainders[level]);
        divisor = remainders[level];
        level += 1;
    }
    counts.push(divisor);

    fn build(level: isize, counts: &[usize], remainders: &[usize], out: &mut Vec<bool>) {
        if level == -1 {
            out.push(false);
        } else if level == -2 {
            out.push(true);
        } else {
            let l = level as usize;
            for _ in 0..counts[l] {
                build(level - 1, counts, remainders, out);
            }
            if remainders[l] != 0 {
                build(level - 2, counts, remainders, out);
            }
        }
    }

    let mut out = Vec::with_capacity(n);
    build(level as isize, &counts, &remainders, &mut out);
    out.truncate(n);
    while out.len() < n {
        out.push(false);
    }
    if let Some(first) = out.iter().position(|x| *x) {
        out.rotate_left(first);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEMO: &str = r#"
bpm 140
scale minor
track kick {
  euclid(4, 16)
  sound kick
  gain 1.0
}
track bass {
  seq "x..x..x.x..x...."
  notes "0 0 3 0 5 3 -1 0"
  osc saw
  cutoff 300
  inst lead
}
inst lead {
  cutoff 800
  res 0.6
}
"#;

    #[test]
    fn compiles_globals_and_tracks() {
        let p = compile(DEMO).unwrap();
        assert_eq!(p.bpm, 140.0);
        assert_eq!(p.scale, Scale::Minor);
        assert_eq!(p.tracks.len(), 2);
        assert_eq!(p.tracks[0].steps.iter().filter(|s| s.on).count(), 4);
        assert_eq!(p.tracks[1].steps.iter().filter(|s| s.on).count(), 5);
        assert_eq!(
            p.tracks[1].params.cutoff, 300.0,
            "track override wins over preset"
        );
        assert_eq!(p.tracks[1].params.res, 0.6, "preset value survives");
    }

    #[test]
    fn euclid_is_even() {
        assert_eq!(
            euclid_pattern(4, 16),
            vec![
                true, false, false, false, true, false, false, false, true, false, false, false,
                true, false, false, false
            ]
        );
        let p = euclid_pattern(3, 8);
        assert_eq!(p.iter().filter(|x| **x).count(), 3);
    }

    #[test]
    fn errors_are_collected() {
        let errs = compile("track a {\n gain \"loud\"\n bogus 1\n}").unwrap_err();
        assert!(errs.len() >= 2, "{errs:?}");
    }

    #[test]
    fn notes_rest_and_hold() {
        let n = parse_notes("0 - . 3").unwrap();
        assert_eq!(
            n,
            vec![
                NoteStep::Deg(0),
                NoteStep::Hold,
                NoteStep::Rest,
                NoteStep::Deg(3)
            ]
        );
    }

    #[test]
    fn step_is_a_note_value() {
        // 1/4 = a quarter note = one beat; 1/16 = a sixteenth = a quarter beat.
        let a = compile("track a {\n seq \"x\"\n step 1/4\n sound kick\n}").unwrap();
        assert!(
            (a.tracks[0].step_beats - 1.0).abs() < 1e-9,
            "{}",
            a.tracks[0].step_beats
        );
        let b = compile("track a {\n seq \"x\"\n step 1/16\n sound kick\n}").unwrap();
        assert!((b.tracks[0].step_beats - 0.25).abs() < 1e-9);
        let c = compile("track a {\n seq \"x\"\n sound kick\n}").unwrap();
        assert!(
            (c.tracks[0].step_beats - 0.25).abs() < 1e-9,
            "default is a 16th"
        );
    }

    #[test]
    fn scale_wraps_octaves() {
        assert_eq!(Scale::Minor.semitone(0), 0);
        assert_eq!(Scale::Minor.semitone(7), 12);
        assert_eq!(Scale::Minor.semitone(-1), -2);
    }

    #[test]
    fn chord_names() {
        let v = Value::Const(Expr::Sym("m7".into()));
        assert_eq!(parse_chord(&v).unwrap(), vec![0, 3, 7, 10]);
    }

    #[test]
    fn sample_banks_slicing_and_fx_parameters_land() {
        let src = r#"
track a {
  sample "samples/iron/bd_haus.wav"
  sample "samples/iron/sn_dolf.wav"
  seq "xxxxxxxxxxxxxxxx"
  slice 16
  slices "0 15 2 7"
  offset 0.25
  span 0.5
  cutoff 1200
  pump 1
  crush 0.4
  chorus 0.6
  len 1/16
  attack 0.001
}
"#;
        let p = compile(src).unwrap();
        let t = &p.tracks[0];
        assert_eq!(t.params.samples.len(), 2, "two samples are a bank");
        assert_eq!(t.params.slice_count, 16);
        assert_eq!(t.slices, vec![0, 15, 2, 7]);
        assert!((t.params.sample_offset - 0.25).abs() < 1e-6);
        assert!((t.params.sample_span - 0.5).abs() < 1e-6);
        assert!(t.params.pump);
        assert!((t.params.crush - 0.4).abs() < 1e-6);
        assert!((t.params.chorus - 0.6).abs() < 1e-6);
        assert!(t.params.env_set);
    }

    #[test]
    fn stretch_tempo_autoslice_and_delay_sync_parse() {
        let src = r#"
bpm 174
delay_sync 0.75
track a {
  sample "samples/iron/bd_haus.wav"
  stretch 1.5
  autoslice 1
  seq "xxxxxxxxxxxxxxxx"
}
"#;
        let p = compile(src).unwrap();
        assert_eq!(p.delay_sync, Some(0.75));
        assert!(p.tracks[0].params.sample_cuts.len() >= 2);
        assert!(p.tracks[0].params.slice_count >= 1);
        // bpm 174 with tempo 137 stretches by 137/174 < 1
        let src2 = "bpm 174\ntrack a {\n  sample \"samples/iron/bd_haus.wav\"\n  tempo 137\n  seq \"x\"\n}\n";
        let p2 = compile(src2).unwrap();
        assert!(p2.tracks[0].params.samples[0].data.len() < 9000);
    }

    #[test]
    fn slices_need_a_slice_count_and_vox_parses() {
        let bad = compile("track a {\n  sample \"samples/iron/bd_haus.wav\"\n  slices \"0 1\"\n  seq \"xx\"\n}\n");
        assert!(bad.is_err(), "`slices` without `slice N` must fail");
        let p = compile("track v {\n  osc vox\n  seq \"x\"\n  crush 0.2\n  chorus 0.3\n}\n").unwrap();
        assert_eq!(p.tracks[0].params.wave, Wave::Vox);
    }
}
