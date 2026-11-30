//! A playing station: source → ICY demux → (recorder) → decoder → output.
//!
//! Everything runs on one background thread per station. The UI talks to it
//! only through [`PlayerHandle`] and receives [`PlayerEvent`]s, so nothing the
//! network or a decoder does can freeze the interface.

use std::io::Read;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Instant;

use crossbeam_channel::Sender;

use crate::PcmFormat;
use crate::cancel::Cancel;
use crate::decode::{self, DecodeOut, DecoderKind, FfmpegInput};
use crate::http::RequestOptions;
use crate::icy::IcyReader;
use crate::output::AudioOutput;
use crate::record::{Recorder, TeeReader};
use crate::resample::{LinearResampler, map_channels};
use crate::source::{self, Opened, StreamInfo};
use crate::spectrum::SpectrumTap;

#[derive(Debug, Clone)]
pub struct RecordOptions {
    pub dir: PathBuf,
    pub split_by_track: bool,
}

#[derive(Debug, Clone)]
pub struct PlayerOptions {
    pub decoder: DecoderKind,
    pub ffmpeg: PathBuf,
    pub request: RequestOptions,
    pub record: Option<RecordOptions>,
    pub volume: f32,
    /// Output queue length in seconds.
    pub buffer_secs: f32,
}

impl Default for PlayerOptions {
    fn default() -> Self {
        Self {
            decoder: DecoderKind::Auto,
            ffmpeg: PathBuf::from("ffmpeg"),
            request: RequestOptions::default(),
            record: None,
            volume: 1.0,
            buffer_secs: 2.0,
        }
    }
}

#[derive(Debug, Clone)]
pub enum PlayerEvent {
    Connecting(String),
    Connected(Box<StreamInfo>),
    Decoder(DecoderKind),
    Codec(String),
    Format(PcmFormat),
    /// First audio reached the device; value is ms since `play` was called.
    Playing {
        device: String,
        startup_ms: u128,
    },
    Title(String),
    RecordingStarted(PathBuf),
    RecordingFiles(Vec<PathBuf>),
    Error(String),
    Stopped,
}

pub struct PlayerHandle {
    cancel: Arc<Cancel>,
    thread: Option<JoinHandle<()>>,
    volume: Arc<AtomicU32>,
    buffer: Arc<AtomicU32>,
    tap: Arc<SpectrumTap>,
}

impl PlayerHandle {
    /// Change the volume (0.0–1.0) while playing.
    pub fn set_volume(&self, v: f32) {
        self.volume
            .store(v.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
    }

    /// Output buffer fill, 0..=100 %.
    pub fn buffer_percent(&self) -> u32 {
        self.buffer.load(Ordering::Relaxed)
    }

    /// What is being played, for the spectrum display.
    pub fn spectrum_tap(&self) -> Arc<SpectrumTap> {
        self.tap.clone()
    }

    /// Ask the player to stop without waiting for its thread.
    pub fn cancel(&self) {
        self.cancel.cancel();
    }

    pub fn stop(mut self) {
        self.cancel.cancel();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }

    pub fn is_finished(&self) -> bool {
        self.thread.as_ref().is_none_or(|t| t.is_finished())
    }
}

impl Drop for PlayerHandle {
    fn drop(&mut self) {
        self.cancel.cancel();
    }
}

pub fn play(url: &str, opts: PlayerOptions, events: Sender<PlayerEvent>) -> PlayerHandle {
    let cancel = Cancel::new();
    let c2 = cancel.clone();
    let volume = Arc::new(AtomicU32::new(opts.volume.clamp(0.0, 1.0).to_bits()));
    let v2 = volume.clone();
    let buffer = Arc::new(AtomicU32::new(0));
    let b2 = buffer.clone();
    let tap = SpectrumTap::new();
    let t2 = tap.clone();
    let url = url.to_string();
    let thread = thread::Builder::new()
        .name("radiopyra-player".into())
        .spawn(move || {
            if let Err(e) = run(&url, &opts, &events, &c2, &v2, &b2, t2)
                && !c2.is_cancelled()
            {
                let _ = events.send(PlayerEvent::Error(e));
            }
            let _ = events.send(PlayerEvent::Stopped);
        })
        .expect("spawn player thread");
    PlayerHandle {
        cancel,
        thread: Some(thread),
        volume,
        buffer,
        tap,
    }
}

fn run(
    url: &str,
    opts: &PlayerOptions,
    events: &Sender<PlayerEvent>,
    cancel: &Arc<Cancel>,
    volume: &Arc<AtomicU32>,
    buffer: &Arc<AtomicU32>,
    tap: Arc<SpectrumTap>,
) -> Result<(), String> {
    let started = Instant::now();
    let _ = events.send(PlayerEvent::Connecting(url.to_string()));
    let opened = source::open(url, &opts.request, Some(cancel)).map_err(|e| e.to_string())?;
    let info = opened.info().clone();
    let _ = events.send(PlayerEvent::Connected(Box::new(info.clone())));

    let kind = opts.decoder.resolve(info.content_type.as_deref(), info.hls);
    if kind == DecoderKind::Symphonia && info.hls {
        return Err("HLS streams need the FFmpeg decoder".into());
    }
    let _ = events.send(PlayerEvent::Decoder(kind));

    let output = AudioOutput::open_default_with_tap(opts.buffer_secs, Some(tap))
        .map_err(|e| e.to_string())?;
    let mut applied_volume = f32::from_bits(volume.load(Ordering::Relaxed));
    output.set_volume(applied_volume);
    let out_fmt = output.format;

    let mut recorder_handle = None;
    let input = match opened {
        Opened::Hls { url, .. } => {
            if opts.record.is_some() {
                let _ = events.send(PlayerEvent::Error(
                    "recording HLS is not supported yet".into(),
                ));
            }
            FfmpegInput::Url(url.to_string())
        }
        Opened::Stream { body, .. } => {
            let mut reader: Box<dyn Read + Send> = body;
            if let Some(rec) = &opts.record {
                let station = info.icy_name.clone().unwrap_or_else(|| "station".into());
                match Recorder::new(
                    &rec.dir,
                    &station,
                    info.content_type.as_deref(),
                    rec.split_by_track,
                ) {
                    Ok(r) => {
                        recorder_handle = Some(r.shared());
                        let _ = events.send(PlayerEvent::RecordingStarted(rec.dir.clone()));
                    }
                    Err(e) => {
                        let _ = events.send(PlayerEvent::Error(format!("cannot record: {e}")));
                    }
                }
            }
            // Order matters: strip ICY metadata first, then record, so that
            // recordings contain clean audio only.
            if let Some(metaint) = info.icy_metaint {
                let ev = events.clone();
                let rec = recorder_handle.clone();
                reader = Box::new(IcyReader::new(
                    reader,
                    metaint,
                    Box::new(move |m| {
                        if let Some(t) = m.stream_title {
                            if let Some(r) = &rec
                                && let Ok(mut r) = r.lock()
                            {
                                r.on_title(&t);
                            }
                            let _ = ev.send(PlayerEvent::Title(t));
                        }
                    }),
                ));
            }
            if let Some(shared) = &recorder_handle {
                reader = Box::new(TeeReader::new(reader, shared.clone()));
            }
            FfmpegInput::Reader(reader)
        }
    };

    let mut mapped = Vec::new();
    let mut resampled = Vec::new();
    let mut resampler: Option<LinearResampler> = None;
    let mut announced = false;
    let mut sink = |out: DecodeOut<'_>| -> bool {
        match out {
            DecodeOut::Codec(c) => {
                let _ = events.send(PlayerEvent::Codec(c));
            }
            DecodeOut::Pcm(samples, fmt) => {
                let v = f32::from_bits(volume.load(Ordering::Relaxed));
                if v != applied_volume {
                    applied_volume = v;
                    output.set_volume(v);
                }
                let rs = resampler.get_or_insert_with(|| {
                    let _ = events.send(PlayerEvent::Format(fmt));
                    LinearResampler::new(fmt.rate, out_fmt.rate, usize::from(out_fmt.channels))
                });
                map_channels(
                    samples,
                    usize::from(fmt.channels),
                    usize::from(out_fmt.channels),
                    &mut mapped,
                );
                rs.process(&mapped, &mut resampled);
                if !output.push(&resampled, Some(cancel)) {
                    return false;
                }
                buffer.store(
                    (output.buffer_fill() * 100.0).round() as u32,
                    Ordering::Relaxed,
                );
                if !announced {
                    announced = true;
                    let _ = events.send(PlayerEvent::Playing {
                        device: output.device_name.clone(),
                        startup_ms: started.elapsed().as_millis(),
                    });
                }
            }
        }
        !cancel.is_cancelled()
    };

    let result = decode::run(
        kind,
        input,
        info.content_type.as_deref(),
        &opts.ffmpeg,
        out_fmt.rate,
        Some(cancel),
        &mut sink,
    );

    if let Some(rec) = recorder_handle
        && let Ok(mut r) = rec.lock()
        && let Ok(files) = r.finish()
    {
        let _ = events.send(PlayerEvent::RecordingFiles(files));
    }

    match result {
        Ok(_) if cancel.is_cancelled() => Ok(()),
        Ok(_) => Err("stream ended".into()),
        Err(e) => Err(e.to_string()),
    }
}
