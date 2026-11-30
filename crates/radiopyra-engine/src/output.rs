//! Audio output via cpal (WASAPI / CoreAudio / ALSA-PulseAudio-PipeWire).

use std::collections::VecDeque;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample};

use crate::PcmFormat;
use crate::cancel::Cancel;

#[derive(Debug, thiserror::Error)]
pub enum OutputError {
    #[error("no audio output device")]
    NoDevice,
    #[error("audio device error: {0}")]
    Device(String),
    #[error("unsupported device sample format {0:?}")]
    Format(SampleFormat),
}

struct Shared {
    queue: Mutex<VecDeque<f32>>,
    capacity: usize,
    volume: AtomicU32,
    underruns: AtomicU64,
    started: AtomicU32,
}

/// An open output stream with a sample queue in front of it.
///
/// `cpal::Stream` is not `Send` on every platform, so create and use the
/// output on one thread.
pub struct AudioOutput {
    _stream: cpal::Stream,
    shared: Arc<Shared>,
    pub format: PcmFormat,
    pub device_name: String,
}

impl AudioOutput {
    /// Open the default output device with its preferred format and a queue of
    /// `buffer_secs` seconds.
    pub fn open_default(buffer_secs: f32) -> Result<Self, OutputError> {
        let host = cpal::default_host();
        let device = host.default_output_device().ok_or(OutputError::NoDevice)?;
        let device_name = device
            .description()
            .map(|d| d.name().to_string())
            .unwrap_or_else(|_| "default".into());
        let supported = device
            .default_output_config()
            .map_err(|e| OutputError::Device(e.to_string()))?;
        let config = supported.config();
        let format = PcmFormat {
            rate: config.sample_rate,
            channels: config.channels,
        };
        let capacity =
            (buffer_secs.max(0.2) * format.rate as f32) as usize * usize::from(format.channels);
        let shared = Arc::new(Shared {
            queue: Mutex::new(VecDeque::with_capacity(capacity)),
            capacity,
            volume: AtomicU32::new(1.0f32.to_bits()),
            underruns: AtomicU64::new(0),
            started: AtomicU32::new(0),
        });

        let stream = match supported.sample_format() {
            SampleFormat::F32 => build::<f32>(&device, &config, shared.clone()),
            SampleFormat::I16 => build::<i16>(&device, &config, shared.clone()),
            SampleFormat::U16 => build::<u16>(&device, &config, shared.clone()),
            SampleFormat::I32 => build::<i32>(&device, &config, shared.clone()),
            other => return Err(OutputError::Format(other)),
        }?;
        stream
            .play()
            .map_err(|e| OutputError::Device(e.to_string()))?;

        Ok(Self {
            _stream: stream,
            shared,
            format,
            device_name,
        })
    }

    /// Queue samples in the device format. Blocks while the queue is full.
    /// Returns `false` if cancelled while waiting.
    pub fn push(&self, samples: &[f32], cancel: Option<&Arc<Cancel>>) -> bool {
        let mut offset = 0;
        while offset < samples.len() {
            if cancel.is_some_and(|c| c.is_cancelled()) {
                return false;
            }
            let pushed = {
                let mut q = self.shared.queue.lock().unwrap_or_else(|e| e.into_inner());
                let room = self.shared.capacity.saturating_sub(q.len());
                let n = room.min(samples.len() - offset);
                q.extend(&samples[offset..offset + n]);
                // Count underruns only once an initial buffer has built up.
                if q.len() >= self.shared.capacity / 4 {
                    self.shared.started.store(1, Ordering::Relaxed);
                }
                n
            };
            offset += pushed;
            if pushed == 0 {
                thread::sleep(Duration::from_millis(10));
            }
        }
        true
    }

    pub fn set_volume(&self, v: f32) {
        self.shared
            .volume
            .store(v.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    pub fn buffered_secs(&self) -> f32 {
        let len = self.shared.queue.lock().map(|q| q.len()).unwrap_or(0);
        len as f32 / (self.format.rate as f32 * f32::from(self.format.channels))
    }

    /// Number of device callbacks that found the queue empty after playback began.
    pub fn underruns(&self) -> u64 {
        self.shared.underruns.load(Ordering::Relaxed)
    }
}

fn build<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    shared: Arc<Shared>,
) -> Result<cpal::Stream, OutputError>
where
    T: SizedSample + FromSample<f32>,
{
    device
        .build_output_stream::<T, _, _>(
            *config,
            move |data: &mut [T], _| {
                let vol = f32::from_bits(shared.volume.load(Ordering::Relaxed));
                // Never block the audio thread: if the producer holds the lock,
                // play silence for this period.
                let Ok(mut q) = shared.queue.try_lock() else {
                    data.iter_mut().for_each(|s| *s = T::from_sample(0.0));
                    return;
                };
                let mut starved = false;
                for s in data.iter_mut() {
                    let v = match q.pop_front() {
                        Some(v) => v * vol,
                        None => {
                            starved = true;
                            0.0
                        }
                    };
                    *s = T::from_sample(v);
                }
                if starved && shared.started.load(Ordering::Relaxed) == 1 {
                    shared.underruns.fetch_add(1, Ordering::Relaxed);
                }
            },
            |e| eprintln!("audio stream error: {e}"),
            None,
        )
        .map_err(|e| OutputError::Device(e.to_string()))
}
