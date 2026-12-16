//! Sample loading: 16-bit PCM WAV into mono f32, so a track can play a real
//! break instead of a synthesised one.

use std::path::Path;

#[derive(Debug, Clone)]
pub struct Sample {
    pub data: Vec<f32>,
    pub rate: f32,
    pub looped: bool,
    pub path: String,
}

impl Sample {
    pub fn seconds(&self) -> f32 {
        self.data.len() as f32 / self.rate.max(1.0)
    }
}

/// Reads a WAV file (PCM 16-bit, mono or stereo) and downmixes to mono.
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
    let mut out = Vec::with_capacity(frames);
    for f in 0..frames {
        let mut acc = 0.0f32;
        for c in 0..ch {
            let i = (f * ch + c) * 2;
            let v = i16::from_le_bytes([raw[i], raw[i + 1]]) as f32 / 32768.0;
            acc += v;
        }
        out.push(acc / ch as f32);
    }
    Ok(Sample {
        data: out,
        rate: rate as f32,
        looped: false,
        path: path.display().to_string(),
    })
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
