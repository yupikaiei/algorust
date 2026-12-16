//! Live audio output via cpal.

use std::sync::Arc;

use crate::engine::{Engine, Shared};
use crate::patch::Patch;

pub struct AudioHandle {
    pub sr: u32,
    pub channels: u16,
    pub device: String,
    _stream: Box<dyn std::any::Any>,
}

/// Renders the patch in real time into nothing — keeps meters, the clock and
/// the visuals alive on machines without an audio device.
pub fn start_virtual(shared: Arc<Shared>, patch: Patch) {
    std::thread::spawn(move || {
        let sr = 48000.0f32;
        let mut engine = Engine::new(patch, sr, shared);
        let block = 512usize;
        let period = std::time::Duration::from_secs_f64(block as f64 / sr as f64);
        let mut next = std::time::Instant::now();
        loop {
            for _ in 0..block {
                let _ = engine.next_stereo();
            }
            next += period;
            let now = std::time::Instant::now();
            if next > now {
                std::thread::sleep(next - now);
            } else {
                next = now;
            }
        }
    });
}

pub fn start(shared: Arc<Shared>, patch: Patch) -> Result<AudioHandle, String> {
    #[cfg(not(feature = "audio"))]
    {
        let _ = (shared, patch);
        return Err("this build was compiled without the `audio` feature".into());
    }
    #[cfg(feature = "audio")]
    {
        use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
        use cpal::{FromSample, SampleFormat, SizedSample};

        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or_else(|| "no audio output device found".to_string())?;
        let name = device.name().unwrap_or_else(|_| "default output".into());
        let supported = device
            .default_output_config()
            .map_err(|e| format!("no default output config: {e}"))?;
        let sr = supported.sample_rate().0;
        let channels = supported.channels();
        let fmt = supported.sample_format();
        let config: cpal::StreamConfig = supported.into();

        let engine = Engine::new(patch, sr as f32, shared.clone());
        let err_status = shared.clone();
        let err_fn = move |e: cpal::StreamError| {
            if let Ok(mut s) = err_status.status.lock() {
                *s = format!("audio error: {e}");
            }
        };

        fn build<T>(
            device: &cpal::Device,
            config: &cpal::StreamConfig,
            engine: Engine,
            err_fn: impl FnMut(cpal::StreamError) + Send + 'static,
        ) -> Result<cpal::Stream, cpal::BuildStreamError>
        where
            T: SizedSample + FromSample<f32>,
        {
            let channels = config.channels as usize;
            let mut engine = engine;
            device.build_output_stream(
                config,
                move |data: &mut [T], _| {
                    // Realtime code inside an extern "C" callback: a panic here
                    // cannot unwind, so it aborts the whole process. A dropped
                    // block of silence is an annoyance; an abort is a dead set.
                    let filled = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        let mut i = 0;
                        while i < data.len() {
                            let (l, r) = engine.next_stereo();
                            for c in 0..channels {
                                let v = match c {
                                    0 => l,
                                    1 => r,
                                    _ => (l + r) * 0.5,
                                };
                                data[i + c] = T::from_sample(v);
                            }
                            i += channels;
                        }
                    }));
                    if filled.is_err() {
                        for s in data.iter_mut() {
                            *s = T::from_sample(0.0);
                        }
                        static ONCE: std::sync::Once = std::sync::Once::new();
                        ONCE.call_once(|| {
                            eprintln!("audio callback panicked — dropped the block, still running");
                        });
                    }
                },
                err_fn,
                None,
            )
        }

        let stream = match fmt {
            SampleFormat::F32 => build::<f32>(&device, &config, engine, err_fn),
            SampleFormat::I16 => build::<i16>(&device, &config, engine, err_fn),
            SampleFormat::U16 => build::<u16>(&device, &config, engine, err_fn),
            SampleFormat::I32 => build::<i32>(&device, &config, engine, err_fn),
            other => return Err(format!("unsupported sample format {other:?}")),
        }
        .map_err(|e| format!("could not open output stream: {e}"))?;

        stream
            .play()
            .map_err(|e| format!("could not start stream: {e}"))?;

        if let Ok(mut s) = shared.status.lock() {
            *s = format!("{name} · {sr} Hz · {} ch", channels);
        }

        Ok(AudioHandle {
            sr,
            channels,
            device: name,
            _stream: Box::new(stream),
        })
    }
}
