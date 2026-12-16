//! Loudness and section analysis — the numbers a mix engineer would ask for.
//!
//! Integrated loudness follows ITU-R BS.1770-4 (K-weighting, 400 ms blocks,
//! absolute and relative gating). The K-weighting biquads are the 48 kHz ones,
//! which is the render rate this engine defaults to.

use crate::dsp::Onepole;
use crate::patch::Patch;

/// One block of the song, as the arrangement defines it.
#[derive(Debug, Clone)]
pub struct Section {
    pub label: String,
    pub start: f64,
    pub end: f64,
    pub rms_db: f32,
    pub low_db: f32,
    pub mid_db: f32,
    pub high_db: f32,
    pub peak_db: f32,
}

impl Section {
    pub fn crest_db(&self) -> f32 {
        self.peak_db - self.rms_db
    }
}

fn db(x: f32) -> f32 {
    if x <= 1e-9 { -120.0 } else { 20.0 * x.log10() }
}

/// Band energy of the mono sum, with two cascaded one-poles per edge.
fn band_rms(samples: &[f32], sr: f32, lo: f32, hi: f32) -> f32 {
    let mut a = Onepole::default();
    let mut b = Onepole::default();
    let mut sum = 0.0f64;
    let mut n = 0usize;
    for pair in samples.chunks_exact(2) {
        let x = (pair[0] + pair[1]) * 0.5;
        let high = a.hp(x, lo.max(20.0), sr);
        let band = b.hp(high, hi.max(30.0), sr);
        let v = high - band;
        sum += (v as f64) * (v as f64);
        n += 1;
    }
    (sum / n.max(1) as f64).sqrt() as f32
}

fn peak_of(samples: &[f32]) -> f32 {
    samples.iter().fold(0.0f32, |m, s| m.max(s.abs()))
}

fn rms_of(samples: &[f32]) -> f32 {
    let s: f64 = samples.iter().map(|x| (*x as f64) * (*x as f64)).sum();
    (s / samples.len().max(1) as f64).sqrt() as f32
}

/// A two-pole-highpass cascade used as a band-pass pair for band energies.
pub fn sections(patch: &Patch, samples: &[f32], sr: f32, seconds: f64) -> Vec<Section> {
    let bar_secs = 4.0 * 60.0 / patch.bpm;
    let mut ranges: Vec<(String, f64, f64)> = patch
        .arrangement
        .iter()
        .map(|a| (a.label(), a.start, a.end))
        .collect();
    if ranges.is_empty() {
        // No arrangement: report in 8-bar phrases, so the table still says
        // something about the shape of the track.
        let total = (seconds / bar_secs).ceil().max(8.0);
        let mut b = 0.0;
        while b < total {
            let e = (b + 8.0).min(total);
            ranges.push((format!("{:.0}-{:.0}", b, e), b, e));
            b = e;
        }
    }
    let mut out = Vec::new();
    for (label, start, end) in ranges {
        let a = (start * bar_secs * sr as f64) as usize * 2;
        let b = ((end * bar_secs * sr as f64) as usize * 2).min(samples.len());
        if b <= a {
            continue;
        }
        let slice = &samples[a..b];
        let rms = rms_of(slice);
        out.push(Section {
            label,
            start,
            end,
            rms_db: db(rms),
            low_db: db(band_rms(slice, sr, 40.0, 250.0)),
            mid_db: db(band_rms(slice, sr, 300.0, 3000.0)),
            high_db: db(band_rms(slice, sr, 4000.0, 12000.0)),
            peak_db: db(peak_of(slice)),
        });
    }
    out
}

/// A biquad, for the K-weighting stages.
struct Biquad {
    b: [f64; 3],
    a: [f64; 3],
    z1: f64,
    z2: f64,
}

impl Biquad {
    fn new(b: [f64; 3], a: [f64; 3]) -> Biquad {
        Biquad {
            b,
            a,
            z1: 0.0,
            z2: 0.0,
        }
    }

    #[inline]
    fn process(&mut self, x: f64) -> f64 {
        let y = self.b[0] * x + self.z1;
        self.z1 = self.b[1] * x - self.a[1] * y + self.z2;
        self.z2 = self.b[2] * x - self.a[2] * y;
        y
    }
}

/// Integrated loudness in LUFS (BS.1770-4).
pub fn lufs(samples: &[f32], sr: f32) -> f32 {
    if samples.is_empty() {
        return -120.0;
    }
    // K-weighting: shelf then high-pass, 48 kHz coefficients.
    let shelf = (
        [1.535_124_9, -2.691_696_2, 1.198_392_8],
        [1.0, -1.690_659_3, 0.732_480_77],
    );
    let hpf = ([1.0, -2.0, 1.0], [1.0, -1.990_047_5, 0.990_072_25]);
    let mut s_l = Biquad::new(shelf.0, shelf.1);
    let mut h_l = Biquad::new(hpf.0, hpf.1);
    let mut s_r = Biquad::new(shelf.0, shelf.1);
    let mut h_r = Biquad::new(hpf.0, hpf.1);

    let frames = samples.len() / 2;
    let block = (0.4 * sr as f64) as usize;
    let hop = block / 4;
    let mut weighted = Vec::with_capacity(frames);
    for i in 0..frames {
        let l = samples[2 * i] as f64;
        let r = samples[2 * i + 1] as f64;
        let wl = h_l.process(s_l.process(l));
        let wr = h_r.process(s_r.process(r));
        weighted.push(wl * wl + wr * wr);
    }
    let mut blocks: Vec<f64> = Vec::new();
    let mut i = 0;
    while i + block <= weighted.len() {
        let m: f64 = weighted[i..i + block].iter().sum::<f64>() / block as f64;
        if m > 0.0 {
            blocks.push(m);
        }
        i += hop.max(1);
    }
    if blocks.is_empty() {
        return -120.0;
    }
    let loud = |m: f64| -0.691 + 10.0 * m.log10();
    // Absolute gate at -70 LUFS.
    let abs: Vec<f64> = blocks
        .iter()
        .copied()
        .filter(|m| loud(*m) > -70.0)
        .collect();
    if abs.is_empty() {
        return -120.0;
    }
    let mean: f64 = abs.iter().sum::<f64>() / abs.len() as f64;
    let rel_gate = loud(mean) - 10.0;
    let gated: Vec<f64> = abs.into_iter().filter(|m| loud(*m) > rel_gate).collect();
    if gated.is_empty() {
        return -120.0;
    }
    let mean: f64 = gated.iter().sum::<f64>() / gated.len() as f64;
    loud(mean) as f32
}

/// True peak approximated by 4x linear interpolation (conservative for a
/// limiter ceiling; it is not an oversampled filter, so treat it as a floor).
pub fn peak_db(samples: &[f32]) -> f32 {
    let mut peak = 0.0f32;
    for pair in samples.chunks_exact(2) {
        let m = pair[0].abs().max(pair[1].abs());
        peak = peak.max(m);
    }
    for w in samples.windows(2) {
        let a = w[0];
        let b = w[1];
        for k in 1..4 {
            let t = k as f32 / 4.0;
            peak = peak.max((a + (b - a) * t).abs());
        }
    }
    db(peak)
}

/// Scales to a loudness target and re-limits, so the peak ceiling still holds.
pub fn normalise(samples: &mut [f32], sr: f32, target_lufs: f32, ceiling: f32) -> f32 {
    let now = lufs(samples, sr);
    if !now.is_finite() || now <= -119.0 {
        return 0.0;
    }
    let gain = 10f32.powf((target_lufs - now) / 20.0);
    for s in samples.iter_mut() {
        *s *= gain;
    }
    limit(samples, sr, ceiling);
    // Re-measure and correct once: limiting costs a little loudness.
    let after = lufs(samples, sr);
    let fix = 10f32.powf((target_lufs - after) / 20.0).clamp(0.9, 1.1);
    if (fix - 1.0).abs() > 0.01 {
        for s in samples.iter_mut() {
            *s *= fix;
        }
        limit(samples, sr, ceiling);
    }
    after
}

/// Offline lookahead limiter: same rule as the engine's master stage.
pub fn limit(samples: &mut [f32], sr: f32, ceiling: f32) {
    let look = ((sr as usize) / 200).max(8);
    let mut buf_l = vec![0.0f32; look];
    let mut buf_r = vec![0.0f32; look];
    let mut pos = 0usize;
    let mut gain = 1.0f32;
    let rel = (-1.0 / (sr * 0.06)).exp();
    for pair in samples.chunks_exact_mut(2) {
        let (l, r) = (pair[0], pair[1]);
        let peak = l.abs().max(r.abs());
        if peak > ceiling {
            gain = gain.min(ceiling / peak);
        } else {
            gain += (1.0 - gain) * rel;
        }
        let dl = buf_l[pos];
        let dr = buf_r[pos];
        buf_l[pos] = l;
        buf_r[pos] = r;
        pos = (pos + 1) % look;
        pair[0] = (dl * gain).clamp(-ceiling, ceiling);
        pair[1] = (dr * gain).clamp(-ceiling, ceiling);
    }
}

/// The report: one table plus a short set of verdicts.
pub fn report(patch: &Patch, samples: &[f32], sr: f32, seconds: f64) -> String {
    let secs = sections(patch, samples, sr, seconds);
    let mut s = String::new();
    s.push_str("  section        rms      Δ     low     mid    high   crest\n");
    let mut prev: Option<f32> = None;
    for sec in &secs {
        let delta = match prev {
            Some(p) => format!("{:+.1}", sec.rms_db - p),
            None => "   —".to_string(),
        };
        prev = Some(sec.rms_db);
        s.push_str(&format!(
            "  {:<12} {:>6.1} {:>6} {:>6.1} {:>6.1} {:>6.1} {:>6.1}\n",
            sec.label.trim(),
            sec.rms_db,
            delta,
            sec.low_db,
            sec.mid_db,
            sec.high_db,
            sec.crest_db()
        ));
    }
    let l = lufs(samples, sr);
    let p = peak_db(samples);
    s.push_str(&format!(
        "\n  integrated {l:.1} LUFS · peak {p:.1} dBFS · {} sections\n",
        secs.len()
    ));

    // Verdicts: the things you would say out loud after listening.
    let mut notes: Vec<String> = Vec::new();
    if let (Some(loud), Some(quiet)) = (
        secs.iter().max_by(|a, b| a.rms_db.total_cmp(&b.rms_db)),
        secs.iter().min_by(|a, b| a.rms_db.total_cmp(&b.rms_db)),
    ) {
        notes.push(format!(
            "loudest is {} ({:.1} dB), quietest is {} ({:.1} dB) — {:.1} dB of range",
            loud.label.trim(),
            loud.rms_db,
            quiet.label.trim(),
            quiet.rms_db,
            loud.rms_db - quiet.rms_db
        ));
    }
    let flat = secs
        .windows(2)
        .filter(|w| (w[1].rms_db - w[0].rms_db).abs() < 0.5)
        .count();
    if flat > 0 {
        notes.push(format!(
            "{flat} section boundary(ies) move less than 0.5 dB — that reads as one long section"
        ));
    }
    if p > -0.6 {
        notes.push(format!(
            "peak {p:.1} dBFS is at the ceiling: the limiter is working on every bar"
        ));
    }
    if l < -16.0 {
        notes.push(format!(
            "{l:.1} LUFS is quiet for club or streaming — try --lufs -9"
        ));
    } else if l > -6.0 {
        notes.push(format!(
            "{l:.1} LUFS is very loud — check that the dynamics survived"
        ));
    }
    if !notes.is_empty() {
        s.push_str("\n");
        for n in notes {
            s.push_str(&format!("  · {n}\n"));
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sine_at_minus_20_dbfs_measures_near_its_rms() {
        let sr = 48_000.0;
        let mut v = Vec::new();
        for i in 0..(sr as usize * 4) {
            let x = 0.1 * (2.0 * std::f32::consts::PI * 1000.0 * i as f32 / sr).sin();
            v.push(x);
            v.push(x);
        }
        let l = lufs(&v, sr);
        // A 1 kHz tone at -20 dBFS reads about -20 LUFS (K-weighting is ~0 dB
        // at 1 kHz). Allow a little for gating and block edges.
        assert!((l - -20.0).abs() < 1.5, "got {l} LUFS");
        assert!((peak_db(&v) - -20.0).abs() < 0.5);
    }

    #[test]
    fn silence_measures_as_silence() {
        let v = vec![0.0f32; 9600];
        assert!(lufs(&v, 48_000.0) < -100.0);
        assert!(peak_db(&v) < -100.0);
    }

    #[test]
    fn the_limiter_holds_the_ceiling() {
        let mut v = Vec::new();
        for i in 0..9600 {
            let x = if i % 480 == 0 { 3.0 } else { 0.2 };
            v.push(x);
            v.push(x);
        }
        limit(&mut v, 48_000.0, 0.95);
        assert!(peak_db(&v) <= -0.4, "peaks must be under the ceiling");
    }
}
