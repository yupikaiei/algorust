//! Minimal 16-bit PCM WAV writers (one-shot and streaming) plus a little
//! analysis used to verify a render.

use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

fn header(w: &mut impl Write, frames: u32, sample_rate: u32, channels: u16) -> io::Result<()> {
    let data_len = frames * channels as u32 * 2;
    let byte_rate = sample_rate * channels as u32 * 2;
    let block_align = channels * 2;
    w.write_all(b"RIFF")?;
    w.write_all(&(36 + data_len).to_le_bytes())?;
    w.write_all(b"WAVE")?;
    w.write_all(b"fmt ")?;
    w.write_all(&16u32.to_le_bytes())?;
    w.write_all(&1u16.to_le_bytes())?; // PCM
    w.write_all(&channels.to_le_bytes())?;
    w.write_all(&sample_rate.to_le_bytes())?;
    w.write_all(&byte_rate.to_le_bytes())?;
    w.write_all(&block_align.to_le_bytes())?;
    w.write_all(&16u16.to_le_bytes())?;
    w.write_all(b"data")?;
    w.write_all(&data_len.to_le_bytes())?;
    Ok(())
}

fn sample_bytes(samples: &[f32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(samples.len() * 2);
    for s in samples {
        let v = (s.clamp(-1.0, 1.0) * 32767.0).round() as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

pub fn write_wav(path: &Path, samples: &[f32], sample_rate: u32, channels: u16) -> io::Result<()> {
    let file = File::create(path)?;
    let mut w = BufWriter::new(file);
    header(
        &mut w,
        (samples.len() / channels as usize) as u32,
        sample_rate,
        channels,
    )?;
    w.write_all(&sample_bytes(samples))?;
    w.flush()?;
    Ok(())
}

/// A WAV written frame by frame: the total length is known up front, so the
/// header is correct from the first byte and stems never sit in memory.
pub struct StreamWav {
    w: BufWriter<File>,
}

impl StreamWav {
    pub fn create(path: &Path, frames: u32, sample_rate: u32, channels: u16) -> io::Result<Self> {
        let file = File::create(path)?;
        let mut w = BufWriter::new(file);
        header(&mut w, frames, sample_rate, channels)?;
        Ok(StreamWav { w })
    }

    pub fn write(&mut self, samples: &[f32]) -> io::Result<()> {
        self.w.write_all(&sample_bytes(samples))
    }

    pub fn finish(mut self) -> io::Result<()> {
        self.w.flush()
    }
}

/// Stereo peak / RMS / DC stats, useful for verifying a render.
#[derive(Debug, Clone, Copy)]
pub struct Stats {
    pub peak: f32,
    pub rms: f32,
    pub nan: usize,
    pub silent_fraction: f32,
}

pub fn analyse(samples: &[f32]) -> Stats {
    let mut peak = 0.0f32;
    let mut sum_sq = 0.0f64;
    let mut nan = 0usize;
    let mut silent = 0usize;
    for &s in samples {
        if !s.is_finite() {
            nan += 1;
            continue;
        }
        peak = peak.max(s.abs());
        sum_sq += (s as f64) * (s as f64);
        if s.abs() < 1e-4 {
            silent += 1;
        }
    }
    let n = samples.len().max(1);
    Stats {
        peak,
        rms: (sum_sq / n as f64).sqrt() as f32,
        nan,
        silent_fraction: silent as f32 / n as f32,
    }
}
