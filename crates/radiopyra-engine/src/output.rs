//! Audio output via cpal (WASAPI / CoreAudio / ALSA-PulseAudio-PipeWire).

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample};

use crate::PcmFormat;
use crate::cancel::Cancel;
use crate::spectrum::SpectrumTap;

#[derive(Debug, thiserror::Error)]
pub enum OutputError {
    #[error("no audio output device")]
    NoDevice,
    #[error("audio device error: {0}")]
    Device(String),
    #[error("unsupported device sample format {0:?}")]
    Format(SampleFormat),
}

/// How a [`push`](AudioOutput::push) ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pushed {
    All,
    Cancelled,
    /// The device is gone or takes nothing any more: open it again.
    DeviceLost,
}

/// A device that takes nothing from a full queue for this many pauses of
/// 10 ms does not play. (Pauses are counted rather than time, so that a
/// computer that was asleep does not count.)
const MAX_PAUSES: u32 = 300;

struct Shared {
    queue: Mutex<VecDeque<f32>>,
    capacity: usize,
    volume: AtomicU32,
    underruns: AtomicU64,
    started: AtomicU32,
    lost: AtomicBool,
}

impl Shared {
    fn new(capacity: usize) -> Self {
        Self {
            queue: Mutex::new(VecDeque::with_capacity(capacity)),
            capacity,
            volume: AtomicU32::new(1.0f32.to_bits()),
            underruns: AtomicU64::new(0),
            started: AtomicU32::new(0),
            lost: AtomicBool::new(false),
        }
    }

    fn push(&self, samples: &[f32], cancel: Option<&Arc<Cancel>>) -> Pushed {
        let mut offset = 0;
        let mut pauses = 0;
        while offset < samples.len() {
            if cancel.is_some_and(|c| c.is_cancelled()) {
                return Pushed::Cancelled;
            }
            if self.lost.load(Ordering::Relaxed) || pauses > MAX_PAUSES {
                return Pushed::DeviceLost;
            }
            let pushed = {
                let mut q = self.queue.lock().unwrap_or_else(|e| e.into_inner());
                let room = self.capacity.saturating_sub(q.len());
                let n = room.min(samples.len() - offset);
                q.extend(&samples[offset..offset + n]);
                // Count underruns only once an initial buffer has built up.
                if q.len() >= self.capacity / 4 {
                    self.started.store(1, Ordering::Relaxed);
                }
                n
            };
            offset += pushed;
            if pushed == 0 {
                pauses += 1;
                thread::sleep(Duration::from_millis(10));
            } else {
                pauses = 0;
            }
        }
        Pushed::All
    }
}

/// Prepares the process environment for audio; call first thing in `main`,
/// before any other thread exists (it may set an environment variable).
///
/// Linux: PipeWire's PulseAudio server rejects a handshake without a
/// 256-byte cookie ("Invalid argument"). libpulse then sends zeros, but
/// the pure-Rust client cpal uses sends an empty one when it finds no
/// cookie file, which is always the case inside a Flatpak (no access to
/// ~/.config/pulse). So when none is found, point PULSE_COOKIE at a file
/// of zeros, as libpulse would send.
pub fn prepare_environment() {
    #[cfg(target_os = "linux")]
    {
        use std::path::PathBuf;
        let env_path = |name: &str| std::env::var_os(name).map(PathBuf::from);
        let home = env_path("HOME");
        let found = env_path("PULSE_COOKIE")
            .into_iter()
            .chain(home.iter().map(|h| h.join(".config/pulse/cookie")))
            .chain(home.iter().map(|h| h.join(".pulse-cookie")))
            .any(|p| p.exists());
        if found {
            return;
        }
        let path = std::env::temp_dir().join("radiopyra-pulse-cookie");
        if std::fs::write(&path, [0u8; 256]).is_ok() {
            // SAFETY: called at the start of main, before other threads run
            unsafe { std::env::set_var("PULSE_COOKIE", &path) };
        }
    }
}

/// The sound system to play through. Linux: PulseAudio/PipeWire directly
/// when a sound server answers, otherwise ALSA; the choice (and why
/// PulseAudio was not used) is printed once. `RADIOPYRA_AUDIO=alsa` or
/// `=pulse` forces one for testing.
fn audio_host() -> cpal::Host {
    #[cfg(target_os = "linux")]
    {
        static TOLD: AtomicBool = AtomicBool::new(false);
        let tell = |msg: String| {
            if !TOLD.swap(true, Ordering::Relaxed) {
                eprintln!("audio: {msg}");
            }
        };
        let want = std::env::var("RADIOPYRA_AUDIO").unwrap_or_default();
        if want != "alsa" {
            match cpal::host_from_id(cpal::HostId::PulseAudio) {
                Ok(host) => {
                    tell("PulseAudio/PipeWire".into());
                    return host;
                }
                Err(e) => tell(format!(
                    "PulseAudio/PipeWire unavailable ({e}; PULSE_SERVER={:?}, XDG_RUNTIME_DIR={:?}), using ALSA",
                    std::env::var("PULSE_SERVER").ok(),
                    std::env::var("XDG_RUNTIME_DIR").ok(),
                )),
            }
        } else {
            tell("ALSA (RADIOPYRA_AUDIO=alsa)".into());
        }
        if let Ok(host) = cpal::host_from_id(cpal::HostId::Alsa) {
            return host;
        }
    }
    cpal::default_host()
}

fn device_label(d: &cpal::Device) -> Option<String> {
    d.description().ok().map(|d| d.name().to_string())
}

/// Names of the output devices, for a device choice in the settings.
pub fn output_devices() -> Vec<String> {
    let host = audio_host();
    let mut names: Vec<String> = host
        .output_devices()
        .map(|it| it.filter_map(|d| device_label(&d)).collect())
        .unwrap_or_default();
    names.dedup();
    names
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
        Self::open_default_with_tap(buffer_secs, None)
    }

    /// Like [`open_default`](Self::open_default), also feeding what is played
    /// into a spectrum tap.
    pub fn open_default_with_tap(
        buffer_secs: f32,
        tap: Option<Arc<SpectrumTap>>,
    ) -> Result<Self, OutputError> {
        Self::open_with_tap(None, buffer_secs, tap)
    }

    /// Open the output device called `device` (as listed by
    /// [`output_devices`]); the system default if `None` or no longer present.
    pub fn open_with_tap(
        device: Option<&str>,
        buffer_secs: f32,
        tap: Option<Arc<SpectrumTap>>,
    ) -> Result<Self, OutputError> {
        let host = audio_host();
        let chosen = device.and_then(|want| {
            host.output_devices()
                .ok()?
                .find(|d| device_label(d).as_deref() == Some(want))
        });
        let device = match chosen {
            Some(d) => d,
            None => host.default_output_device().ok_or(OutputError::NoDevice)?,
        };
        let device_name = device_label(&device).unwrap_or_else(|| "default".into());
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
        let shared = Arc::new(Shared::new(capacity));

        if let Some(t) = &tap {
            t.set_rate(format.rate);
        }
        let stream = match supported.sample_format() {
            SampleFormat::F32 => build::<f32>(&device, &config, shared.clone(), tap),
            SampleFormat::I16 => build::<i16>(&device, &config, shared.clone(), tap),
            SampleFormat::U16 => build::<u16>(&device, &config, shared.clone(), tap),
            SampleFormat::I32 => build::<i32>(&device, &config, shared.clone(), tap),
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
    pub fn push(&self, samples: &[f32], cancel: Option<&Arc<Cancel>>) -> Pushed {
        self.shared.push(samples, cancel)
    }

    pub fn set_volume(&self, v: f32) {
        self.shared
            .volume
            .store(v.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    /// Queue fill level, 0..=1.
    pub fn buffer_fill(&self) -> f32 {
        let len = self.shared.queue.lock().map(|q| q.len()).unwrap_or(0);
        (len as f32 / self.shared.capacity.max(1) as f32).clamp(0.0, 1.0)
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
    tap: Option<Arc<SpectrumTap>>,
) -> Result<cpal::Stream, OutputError>
where
    T: SizedSample + FromSample<f32>,
{
    let channels = config.channels;
    let errors = shared.clone();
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
                let channels = usize::from(channels.max(1));
                let mut writer = tap.as_ref().and_then(|t| t.writer());
                for frame in data.chunks_mut(channels) {
                    let mut sum = 0.0;
                    for s in frame.iter_mut() {
                        let v = match q.pop_front() {
                            Some(v) => v,
                            None => {
                                starved = true;
                                0.0
                            }
                        };
                        sum += v;
                        *s = T::from_sample(v * vol);
                    }
                    if let Some(w) = writer.as_mut() {
                        w.push(sum / channels as f32);
                    }
                }
                if starved && shared.started.load(Ordering::Relaxed) == 1 {
                    shared.underruns.fetch_add(1, Ordering::Relaxed);
                }
            },
            move |e| {
                use cpal::ErrorKind::*;
                match e.kind() {
                    // the sound goes on
                    Xrun | RealtimeDenied | DeviceChanged => {}
                    DeviceNotAvailable | StreamInvalidated | HostUnavailable => {
                        errors.lost.store(true, Ordering::Relaxed);
                    }
                    // if this stops the sound, the full queue will tell
                    _ => eprintln!("audio stream error: {e}"),
                }
            },
            None,
        )
        .map_err(|e| OutputError::Device(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_device_that_stopped_is_noticed() {
        // one that takes its samples is fine, however slow the station
        let shared = Arc::new(Shared::new(100));
        let device = shared.clone();
        let plays = thread::spawn(move || {
            let mut taken = 0;
            while taken < 1000 {
                taken += device.queue.lock().unwrap().drain(..).count();
                thread::sleep(Duration::from_millis(1));
            }
        });
        assert_eq!(shared.push(&[0.0; 1000], None), Pushed::All);
        plays.join().unwrap();

        // nobody takes the samples any more
        assert_eq!(shared.push(&[0.0; 101], None), Pushed::DeviceLost);

        // the system says so
        let shared = Shared::new(100);
        shared.lost.store(true, Ordering::Relaxed);
        assert_eq!(shared.push(&[0.0; 10], None), Pushed::DeviceLost);

        let cancel = Cancel::new();
        cancel.cancel();
        let shared = Shared::new(100);
        assert_eq!(shared.push(&[0.0; 10], Some(&cancel)), Pushed::Cancelled);
    }
}
