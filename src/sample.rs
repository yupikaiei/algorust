//! Sample loading and offline processing: 16-bit PCM WAV into f32, stereo
//! preserved, plus WSOLA time-stretching and transient detection for slicing.

use std::path::Path;

#[derive(Debug, Clone)]
pub struct Sample {
    /// Mono data, or the left channel of a stereo file.
    pub data: Vec<f32>,
    /// Right channel when the source WAV had two channels.
    pub data_r: Option<Vec<f32>>,
    pub rate: f32,
    pub looped: bool,
    pub path: String,
}

impl Sample {
    pub fn seconds(&self) -> f32 {
        self.data.len() as f32 / self.rate.max(1.0)
    }

    pub fn is_stereo(&self) -> bool {
        self.data_r.is_some()
    }
}

/// Reads a WAV file (PCM 16-bit, mono or stereo). Stereo files keep both
/// channels; mono files fill only `data`.
pub fn load(path: &Path) -> Result<Sample, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(format!("{} is not a WAV file", path.display()));
    }
    let mut pos = 12usize;
    let mut channels = 1u16;
    let mut rate = 44_100u32;
    let mut bits = 16u16;
    let mut data: Option<&[u8]> = None;
    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = u32::from_le_bytes([
            bytes[pos + 4],
            bytes[pos + 5],
            bytes[pos + 6],
            bytes[pos + 7],
        ]) as usize;
        let body = pos + 8;
        if body + size > bytes.len() {
            break;
        }
        match id {
            b"fmt " => {
                channels = u16::from_le_bytes([bytes[body + 2], bytes[body + 3]]).max(1);
                rate = u32::from_le_bytes([
                    bytes[body + 4],
                    bytes[body + 5],
                    bytes[body + 6],
                    bytes[body + 7],
                ])
                .max(1);
                bits = u16::from_le_bytes([bytes[body + 14], bytes[body + 15]]);
            }
            b"data" => data = Some(&bytes[body..body + size]),
            _ => {}
        }
        pos = body + size + (size & 1);
    }
    let Some(raw) = data else {
        return Err(format!("{} has no data chunk", path.display()));
    };
    if bits != 16 {
        return Err(format!(
            "{} is {bits}-bit; only 16-bit PCM is supported (export 16-bit)",
            path.display()
        ));
    }
    let ch = channels as usize;
    let frames = raw.len() / (ch * 2);
    let mut left = Vec::with_capacity(frames);
    let mut right = if ch >= 2 {
        Some(Vec::with_capacity(frames))
    } else {
        None
    };
    for f in 0..frames {
        let i = f * ch * 2;
        let l = i16::from_le_bytes([raw[i], raw[i + 1]]) as f32 / 32768.0;
        left.push(l);
        if let Some(r) = right.as_mut() {
            let j = (f * ch + 1) * 2;
            r.push(i16::from_le_bytes([raw[j], raw[j + 1]]) as f32 / 32768.0);
        }
    }
    Ok(Sample {
        data: left,
        data_r: right,
        rate: rate as f32,
        looped: false,
        path: path.display().to_string(),
    })
}

// --- WSOLA time-stretch ------------------------------------------------------

const WS_WIN: usize = 1024;
const WS_HOP: usize = 512;
const WS_SEARCH: usize = 256;

#[inline]
fn hann(i: usize, n: usize) -> f32 {
    0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / n as f32).cos()
}

fn stretch_starts(src: &[f32], ratio: f32) -> Vec<usize> {
    let out_len = ((src.len() as f64 * ratio as f64).round() as usize).max(1);
    let frames = out_len / WS_HOP + 3;
    let delta = WS_HOP as f64 / ratio.max(0.05) as f64;
    let overlap = WS_WIN - WS_HOP;
    let mut starts = Vec::with_capacity(frames);
    let mut prev: Option<usize> = None;
    for k in 0..frames {
        let nominal = (k as f64 * delta).floor() as isize;
        let mut best = nominal.max(0) as usize;
        if let Some(ps) = prev {
            // Align the new grain's first overlap with the natural continuation
            // of the previous grain so waveforms add coherently.
            let target_start = ps + WS_HOP;
            let search = WS_SEARCH as isize;
            let mut best_score = f32::NEG_INFINITY;
            for off in -search..=search {
                let c = (nominal + off).max(0) as usize;
                if c >= src.len() {
                    continue;
                }
                let mut dot = 0.0f32;
                let mut e = 0.0f32;
                for i in 0..overlap {
                    let t = src.get(target_start + i).copied().unwrap_or(0.0);
                    let s = src.get(c + i).copied().unwrap_or(0.0);
                    dot += t * s;
                    e += s * s;
                }
                let score = dot / (e.sqrt() + 1e-4);
                if score > best_score {
                    best_score = score;
                    best = c;
                }
            }
        }
        if best >= src.len() {
            best = src.len().saturating_sub(1);
        }
        starts.push(best);
        prev = Some(best);
    }
    starts
}

fn render_starts(src: &[f32], starts: &[usize], out_len: usize) -> Vec<f32> {
    let mut out = vec![0.0f32; out_len];
    for (k, &st) in starts.iter().enumerate() {
        let out_start = k * WS_HOP;
        if out_start >= out_len {
            break;
        }
        for i in 0..WS_WIN {
            let oi = out_start + i;
            if oi >= out_len {
                break;
            }
            let s = src.get(st + i).copied().unwrap_or(0.0);
            out[oi] += s * hann(i, WS_WIN);
        }
    }
    out
}

/// Time-stretch a sample by `factor` (>1 longer, <1 shorter) while keeping
/// its pitch, using WSOLA (waveform-similarity overlap-add). Stereo files use
/// the same splice positions on both channels.
pub fn stretch(src: &Sample, factor: f32) -> Sample {
    let ratio = factor.clamp(0.25, 4.0);
    if (ratio - 1.0).abs() < 1e-4 || src.data.is_empty() {
        return src.clone();
    }
    let mono: Vec<f32> = match &src.data_r {
        Some(r) => src
            .data
            .iter()
            .zip(r.iter())
            .map(|(a, b)| 0.5 * (a + b))
            .collect(),
        None => src.data.clone(),
    };
    let starts = stretch_starts(&mono, ratio);
    let out_len = ((src.data.len() as f64 * ratio as f64).round() as usize).max(1);
    let data = render_starts(&src.data, &starts, out_len);
    let data_r = src
        .data_r
        .as_ref()
        .map(|r| render_starts(r, &starts, out_len));
    Sample {
        data,
        data_r,
        rate: src.rate,
        looped: src.looped,
        path: src.path.clone(),
    }
}

/// Finds transient positions as fractions 0..1, always starting at 0 and
/// ending at 1. Used by `autoslice 1` so a break is cut on its hits.
pub fn detect_cuts(s: &Sample) -> Vec<f32> {
    let n = s.data.len();
    if n < 128 {
        return vec![0.0, 1.0];
    }
    let sr = s.rate.max(1.0) as usize;
    let hop = (sr / 200).max(16);
    let win = (sr / 50).max(32);
    if n <= win {
        return vec![0.0, 1.0];
    }
    let nfr = (n - win) / hop + 1;
    let mut env = Vec::with_capacity(nfr);
    for f in 0..nfr {
        let st = f * hop;
        let seg = &s.data[st..(st + win).min(n)];
        let e = (seg.iter().map(|x| x * x).sum::<f32>() / seg.len() as f32).sqrt();
        env.push(e);
    }
    let maxe = env.iter().cloned().fold(0.0f32, f32::max);
    if maxe < 1e-5 {
        return vec![0.0, 1.0];
    }
    let min_gap = (sr / 25).max(1); // 40 ms
    let mut cuts = vec![0.0f32];
    let mut last = 0usize;
    for i in 1..env.len() {
        let rise = env[i] > env[i - 1] * 1.45 && env[i] > maxe * 0.12;
        if rise {
            let pos = i * hop;
            if pos.saturating_sub(last) >= min_gap {
                cuts.push(pos as f32 / n as f32);
                last = pos;
            }
        }
    }
    if cuts.len() > 33 {
        let inner = cuts.len() - 1;
        let mut slim = Vec::with_capacity(33);
        slim.push(0.0f32);
        for k in 1..32 {
            let idx = 1 + k * inner / 32;
            slim.push(cuts[idx.min(cuts.len() - 1)]);
        }
        slim.push(1.0);
        cuts = slim;
    }
    cuts.push(1.0);
    cuts.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    cuts.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
    if let Some(last) = cuts.last_mut() {
        *last = 1.0;
    } else {
        return vec![0.0, 1.0];
    }
    cuts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_what_the_writer_writes() {
        let dir = std::env::temp_dir().join("algorust-sample-test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("tone.wav");
        let mut v = Vec::new();
        for i in 0..4800 {
            let x = (i as f32 / 48.0).sin() * 0.5;
            v.push(x);
            v.push(x);
        }
        crate::wav::write_wav(&path, &v, 48_000, 2).unwrap();
        let s = load(&path).unwrap();
        assert_eq!(s.rate, 48_000.0);
        assert!((s.data.len() as i32 - 4800).abs() <= 1);
        assert!(s.data.iter().any(|v| v.abs() > 0.3));
        assert!((s.seconds() - 0.1).abs() < 0.01);
        assert!(s.is_stereo());
    }

    #[test]
    fn stereo_channels_stay_separate() {
        let dir = std::env::temp_dir().join("algorust-sample-test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("lr.wav");
        let mut v = Vec::new();
        for i in 0..4800 {
            let t = i as f32 / 48_000.0;
            v.push((std::f32::consts::TAU * 440.0 * t).sin() * 0.5);
            v.push((std::f32::consts::TAU * 880.0 * t).sin() * 0.1);
        }
        crate::wav::write_wav(&path, &v, 48_000, 2).unwrap();
        let s = load(&path).unwrap();
        let r = s.data_r.as_ref().expect("stereo file keeps right channel");
        assert_eq!(r.len(), s.data.len());
        let l_peak = s.data.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        let r_peak = r.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(l_peak > r_peak * 2.5, "left {l_peak} right {r_peak}");
    }

    #[test]
    fn wsola_stretch_changes_length_not_pitch() {
        let sr = 48_000.0f32;
        let n = (sr * 0.5) as usize;
        let mut mono = Vec::with_capacity(n);
        for i in 0..n {
            let t = i as f32 / sr;
            mono.push((std::f32::consts::TAU * 440.0 * t).sin() * 0.5);
        }
        let s = Sample {
            data: mono,
            data_r: None,
            rate: sr,
            looped: false,
            path: "tone".into(),
        };
        let out = stretch(&s, 1.5);
        let expected = (n as f32 * 1.5).round() as usize;
        assert!((out.data.len() as i32 - expected as i32).abs() <= 2);
        // Count zero crossings in the middle: 440 Hz over 0.3 s ≈ 264 crossings.
        let mid = &out.data[out.data.len() / 4..out.data.len() * 3 / 4];
        let mut zc = 0;
        for w in mid.windows(2) {
            if (w[0] <= 0.0) != (w[1] <= 0.0) {
                zc += 1;
            }
        }
        let freq = zc as f32 * sr / (2.0 * mid.len() as f32);
        assert!((freq - 440.0).abs() < 30.0, "pitch drifted: {freq:.1} Hz");
        assert!(out.data.iter().any(|v| v.abs() > 0.2), "still audible");
    }

    #[test]
    fn detect_cuts_finds_transients() {
        let sr = 48_000.0;
        let n = (sr * 1.0) as usize;
        let mut data = vec![0.0f32; n];
        for &pos in &[0.25f32, 0.5, 0.75] {
            let start = (pos * sr) as usize;
            for i in 0..1200 {
                if start + i < n {
                    let t = i as f32 / sr;
                    data[start + i] += (std::f32::consts::TAU * 1000.0 * t).sin() * 0.4;
                }
            }
        }
        let s = Sample {
            data,
            data_r: None,
            rate: sr,
            looped: false,
            path: "clicks".into(),
        };
        let cuts = detect_cuts(&s);
        assert!(cuts.len() >= 4, "found cuts: {cuts:?}");
        for want in [0.25f32, 0.5, 0.75] {
            assert!(
                cuts.iter().any(|c| (c - want).abs() < 0.03),
                "missing transient {want} in {cuts:?}"
            );
        }
        assert_eq!(*cuts.first().unwrap(), 0.0);
        assert_eq!(*cuts.last().unwrap(), 1.0);
    }

    #[test]
    fn rejects_garbage() {
        let dir = std::env::temp_dir().join("algorust-sample-test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("bad.wav");
        std::fs::write(&path, b"not a wav at all").unwrap();
        assert!(load(&path).is_err());
    }
}
