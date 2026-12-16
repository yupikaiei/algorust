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
                let k = coeff(self.d, sr);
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
                let k = coeff(self.r, sr);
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
#[derive(Debug, Clone, Copy, Default)]
pub struct Svf {
    ic1: f32,
    ic2: f32,
}

impl Svf {
    pub fn reset(&mut self) {
        self.ic1 = 0.0;
        self.ic2 = 0.0;
    }

    #[inline]
    pub fn process(&mut self, x: f32, cutoff: f32, res: f32, sr: f32) -> (f32, f32, f32) {
        let cutoff = cutoff.clamp(20.0, sr * 0.45);
        let g = (std::f32::consts::PI * cutoff / sr).tan();
        let q = 0.5 + 9.0 * res.clamp(0.0, 1.0);
        let k = 1.0 / q;
        let a1 = 1.0 / (1.0 + g * (g + k));
        let a2 = g * a1;
        let a3 = g * a2;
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
}

impl Onepole {
    pub fn reset(&mut self) {
        self.x1 = 0.0;
        self.y1 = 0.0;
    }
    #[inline]
    pub fn hp(&mut self, x: f32, cutoff: f32, sr: f32) -> f32 {
        let rc = 1.0 / (std::f32::consts::TAU * cutoff.max(10.0));
        let dt = 1.0 / sr;
        let a = rc / (rc + dt);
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

#[inline]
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
