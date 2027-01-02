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
use std::time::{Duration, Instant};

use crossbeam_channel::Sender;

use crate::PcmFormat;
use crate::cancel::Cancel;
use crate::decode::{self, DecodeOut, DecoderKind, FfmpegInput};
use crate::error::{ErrorKind, PlayerError};
use crate::http::RequestOptions;
use crate::icy::{CodePage, IcyReader};
use crate::output::{AudioOutput, OutputError, Pushed};
use crate::record::{BACKLOG_CAP, Backlog, BacklogSlot, RecordSlot, Recorder, TeeReader};
use crate::resample::{LinearResampler, map_channels};
use crate::source::{self, Opened, StreamInfo};
use crate::spectrum::SpectrumTap;

/// HLS comes in pieces that do not make a file, so it is always re-encoded;
/// this is the quality unless another one is set.
const HLS_MP3_KBPS: u32 = 192;
/// How long to wait for a lost sound device to come back.
const DEVICE_WAIT: Duration = Duration::from_secs(10);
/// A device lost more often than this within a minute is no good.
const MAX_REOPENED: usize = 5;

#[derive(Debug, Clone)]
pub struct RecordOptions {
    pub dir: PathBuf,
    pub split_by_track: bool,
    /// Re-encode to MP3 at this bitrate (kb/s) instead of a direct copy.
    pub mp3_kbps: Option<u32>,
}

/// How to record (see [`PlayerHandle::start_recording`]).
#[derive(Debug, Clone, Default)]
pub struct RecordSetup {
    pub split_by_track: bool,
    /// Stop at the next title change.
    pub only_current: bool,
    /// The title playing now (names the first file).
    pub current_title: Option<String>,
    /// Re-encode to MP3 at this bitrate (kb/s). HLS streams always are.
    pub mp3_kbps: Option<u32>,
    /// With splitting: delete tracks shorter than this (spec F5.6).
    pub skip_shorter: Option<std::time::Duration>,
    /// With splitting: leave out tracks already recorded (F5.6).
    pub skip_recorded: bool,
    /// Begin with the current song so far (needs `PlayerOptions::backlog`;
    /// direct recordings only), F5.5.
    pub from_start: bool,
}

#[derive(Debug, Clone)]
pub struct PlayerOptions {
    pub decoder: DecoderKind,
    pub ffmpeg: PathBuf,
    pub request: RequestOptions,
    pub record: Option<RecordOptions>,
    pub volume: f32,
    /// Output device name (see `output::output_devices`); `None` = default.
    pub device: Option<String>,
    /// Output queue length in seconds.
    pub buffer_secs: f32,
    /// Keep the current song in memory for "record from the start" (F5.5).
    pub backlog: bool,
    /// For titles that are not UTF-8.
    pub code_page: CodePage,
}

impl Default for PlayerOptions {
    fn default() -> Self {
        Self {
            decoder: DecoderKind::Auto,
            ffmpeg: PathBuf::from("ffmpeg"),
            request: RequestOptions::default(),
            record: None,
            volume: 1.0,
            device: None,
            buffer_secs: 2.0,
            backlog: false,
            code_page: CodePage::default(),
        }
    }
}

/// What a recording needs to know about the connected stream.
#[derive(Debug, Clone, Default)]
struct Connected {
    icy_name: String,
    content_type: Option<String>,
    hls: bool,
    /// Known once the decoder has started.
    codec: Option<String>,
}

type ConnectedSlot = Arc<std::sync::Mutex<Option<Connected>>>;

#[derive(Debug, thiserror::Error)]
pub enum RecordError {
    #[error("the station is not connected yet")]
    NotConnected,
    #[error("{0}")]
    Io(#[from] std::io::Error),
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
    /// Empty when the station says that no song is on.
    Title(String),
    RecordingStarted(PathBuf),
    RecordingFiles(Vec<PathBuf>),
    Error(PlayerError),
    Stopped,
}

pub struct PlayerHandle {
    cancel: Arc<Cancel>,
    thread: Option<JoinHandle<()>>,
    volume: Arc<AtomicU32>,
    buffer: Arc<AtomicU32>,
    tap: Arc<SpectrumTap>,
    record: RecordSlot,
    backlog: BacklogSlot,
    stream: ConnectedSlot,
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

    /// Start recording: the stream as received, or re-encoded to MP3 (if
    /// the setup says so, and always for HLS).
    pub fn start_recording(
        &self,
        dir: &std::path::Path,
        station: &str,
        setup: &RecordSetup,
    ) -> Result<(), RecordError> {
        let info = self.stream.lock().ok().and_then(|s| s.clone());
        let info = info.ok_or(RecordError::NotConnected)?;
        let mp3_kbps = setup.mp3_kbps.or(info.hls.then_some(HLS_MP3_KBPS));
        let name = if station.is_empty() {
            info.icy_name
        } else {
            station.to_string()
        };
        let mut rec = Recorder::new(
            dir,
            &name,
            info.content_type.as_deref(),
            setup.split_by_track,
        )?
        .of_codec(info.codec.as_deref())
        .only_current_track(setup.only_current)
        .with_title(setup.current_title.as_deref())
        .skip_shorter_than(setup.skip_shorter)
        .skip_recorded(setup.skip_recorded);
        if let Some(kbps) = mp3_kbps {
            rec = rec.transcode_mp3(kbps);
        }
        if let Ok(mut slot) = self.record.lock() {
            // the song so far first; the reader waits on this lock, so
            // the next bytes follow seamlessly
            if setup.from_start && mp3_kbps.is_none() {
                let before = self
                    .backlog
                    .lock()
                    .map(|b| b.since_title())
                    .unwrap_or_default();
                if !before.is_empty() {
                    rec.write(&before)?;
                }
            }
            *slot = Some(rec);
        }
        Ok(())
    }

    /// Stop recording; returns the files written.
    pub fn stop_recording(&self) -> Vec<PathBuf> {
        let rec = self.record.lock().ok().and_then(|mut s| s.take());
        rec.and_then(|mut r| r.finish().ok()).unwrap_or_default()
    }

    /// Bytes recorded so far, while a recorder is attached.
    pub fn recorded_bytes(&self) -> Option<u64> {
        self.record
            .lock()
            .ok()
            .and_then(|s| s.as_ref().map(|r| r.bytes_written()))
    }

    /// `Some(done)` while a recorder is attached.
    pub fn recording_state(&self) -> Option<bool> {
        self.record
            .lock()
            .ok()
            .and_then(|s| s.as_ref().map(|r| r.is_done()))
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
    let record: RecordSlot = Arc::new(std::sync::Mutex::new(None));
    let r2 = record.clone();
    let cap = if opts.backlog { BACKLOG_CAP } else { 0 };
    let backlog: BacklogSlot = Arc::new(std::sync::Mutex::new(Backlog::new(cap)));
    let bl2 = backlog.clone();
    let stream = Arc::new(std::sync::Mutex::new(None));
    let s2 = stream.clone();
    let url = url.to_string();
    let thread = thread::Builder::new()
        .name("radiopyra-player".into())
        .spawn(move || {
            // a bug in a decoder or a broken stream must not take the
            // program down: a panic becomes this station's error
            let result =
                catch_panic(|| Ok(run(&url, &opts, &events, &c2, &v2, &b2, t2, (r2, bl2), s2)))
                    .unwrap_or_else(|panic| Err(PlayerError::new(ErrorKind::Other, panic)));
            if let Err(e) = result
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
        record,
        backlog,
        stream,
    }
}

/// Run `f`; a panic inside it becomes `Err` with the panic message.
pub fn catch_panic<T>(f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|p| {
        let msg = p
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| p.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "unknown".into());
        Err(format!("internal error: {msg}"))
    })
}

/// Open the sound device again after it was lost (unplugged, or the sound
/// server was restarted). `None` if cancelled.
fn reopen(
    opts: &PlayerOptions,
    tap: &Arc<SpectrumTap>,
    cancel: &Cancel,
) -> Option<Result<AudioOutput, OutputError>> {
    let until = Instant::now() + DEVICE_WAIT;
    while !cancel.is_cancelled() {
        let output =
            AudioOutput::open_with_tap(opts.device.as_deref(), opts.buffer_secs, Some(tap.clone()));
        if output.is_ok() || Instant::now() > until {
            return Some(output);
        }
        thread::sleep(Duration::from_millis(500));
    }
    None
}

#[allow(clippy::too_many_arguments)]
fn run(
    url: &str,
    opts: &PlayerOptions,
    events: &Sender<PlayerEvent>,
    cancel: &Arc<Cancel>,
    volume: &Arc<AtomicU32>,
    buffer: &Arc<AtomicU32>,
    tap: Arc<SpectrumTap>,
    (record, backlog): (RecordSlot, BacklogSlot),
    stream: ConnectedSlot,
) -> Result<(), PlayerError> {
    let started = Instant::now();
    let _ = events.send(PlayerEvent::Connecting(url.to_string()));
    let opened = source::open(url, &opts.request, Some(cancel))?;
    let info = opened.info().clone();
    let _ = events.send(PlayerEvent::Connected(Box::new(info.clone())));
    if let Ok(mut s) = stream.lock() {
        *s = Some(Connected {
            icy_name: info.icy_name.clone().unwrap_or_default(),
            content_type: info.content_type.clone(),
            hls: info.hls,
            codec: None,
        });
    }

    let kind = opts.decoder.resolve(info.content_type.as_deref(), info.hls);
    if kind == DecoderKind::Symphonia && info.hls {
        let text = "HLS streams need the FFmpeg decoder";
        return Err(PlayerError::new(ErrorKind::Format, text));
    }
    let _ = events.send(PlayerEvent::Decoder(kind));

    let mut output =
        AudioOutput::open_with_tap(opts.device.as_deref(), opts.buffer_secs, Some(tap.clone()))?;
    let mut applied_volume = f32::from_bits(volume.load(Ordering::Relaxed));
    output.set_volume(applied_volume);
    let mut out_fmt = output.format;

    if let Some(rec) = &opts.record {
        let station = info.icy_name.clone().unwrap_or_else(|| "station".into());
        match Recorder::new(
            &rec.dir,
            &station,
            info.content_type.as_deref(),
            rec.split_by_track,
        ) {
            Ok(mut r) => {
                if let Some(kbps) = rec.mp3_kbps {
                    r = r.transcode_mp3(kbps);
                }
                if let Ok(mut slot) = record.lock() {
                    *slot = Some(r);
                }
                let _ = events.send(PlayerEvent::RecordingStarted(rec.dir.clone()));
            }
            Err(e) => {
                let text = format!("cannot record: {e}");
                let _ = events.send(PlayerEvent::Error(PlayerError::new(ErrorKind::Other, text)));
            }
        }
    }
    let input = match opened {
        Opened::Hls { url, .. } => FfmpegInput::Url(url.to_string()),
        Opened::Stream { body, .. } => {
            let mut reader: Box<dyn Read + Send> = body;
            // Order matters: strip ICY metadata first, then record, so that
            // recordings contain clean audio only.
            if let Some(metaint) = info.icy_metaint {
                let ev = events.clone();
                let rec = record.clone();
                let bl = backlog.clone();
                reader = Box::new(IcyReader::new(
                    reader,
                    metaint,
                    opts.code_page,
                    Box::new(move |m| {
                        if let Some(t) = m.stream_title {
                            if let Ok(mut slot) = rec.lock()
                                && let Some(r) = slot.as_mut()
                            {
                                r.on_title(&t);
                            }
                            if let Ok(mut b) = bl.lock() {
                                b.on_title(&t);
                            }
                            let _ = ev.send(PlayerEvent::Title(t));
                        }
                    }),
                ));
            }
            reader = Box::new(TeeReader::new(
                reader,
                record.clone(),
                Some(backlog.clone()),
            ));
            FfmpegInput::Reader(reader)
        }
    };

    let mut mapped = Vec::new();
    let mut resampled = Vec::new();
    let mut resampler: Option<LinearResampler> = None;
    let mut equalizer = crate::eq::Equalizer::new(out_fmt.rate, usize::from(out_fmt.channels));
    let mut announced = false;
    let pcm_record = record.clone();
    let mut reopened: Vec<Instant> = Vec::new();
    let mut device_error = None;
    let decoded_rate = out_fmt.rate;
    let mut sink = |out: DecodeOut<'_>| -> bool {
        match out {
            DecodeOut::Codec(c) => {
                if let Ok(mut s) = stream.lock()
                    && let Some(s) = s.as_mut()
                {
                    s.codec = Some(c.clone());
                }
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
                // MP3 recording takes the sound before the equalizer and volume
                if let Ok(mut slot) = pcm_record.lock()
                    && let Some(r) = slot.as_mut()
                    && r.is_transcoding()
                    && r.write_pcm(&resampled, out_fmt.rate, out_fmt.channels)
                        .is_err()
                {
                    // as with direct recording: a write error never stops playback
                    let _ = r.finish();
                    *slot = None;
                }
                equalizer.process(&mut resampled);
                match output.push(&resampled, Some(cancel)) {
                    Pushed::All => {}
                    Pushed::Cancelled => return false,
                    Pushed::DeviceLost => {
                        let now = Instant::now();
                        reopened.retain(|t| now - *t < Duration::from_secs(60));
                        reopened.push(now);
                        if reopened.len() > MAX_REOPENED {
                            let text = "the audio device keeps failing".to_string();
                            device_error = Some(OutputError::Device(text));
                            return false;
                        }
                        match reopen(opts, &tap, cancel) {
                            None => return false,
                            Some(Err(e)) => {
                                device_error = Some(e);
                                return false;
                            }
                            Some(Ok(new)) => {
                                output = new;
                                output.set_volume(applied_volume);
                                // it may be another device
                                out_fmt = output.format;
                                resampler = None;
                                let channels = usize::from(out_fmt.channels);
                                equalizer = crate::eq::Equalizer::new(out_fmt.rate, channels);
                            }
                        }
                    }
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
        decoded_rate,
        Some(cancel),
        &mut sink,
    );

    let files = record
        .lock()
        .ok()
        .and_then(|mut s| s.take())
        .and_then(|mut r| r.finish().ok());
    if let Some(files) = files {
        let _ = events.send(PlayerEvent::RecordingFiles(files));
    }

    match result {
        Ok(_) if cancel.is_cancelled() => Ok(()),
        _ if device_error.is_some() => Err(device_error.take().expect("just checked").into()),
        Ok(_) => Err(PlayerError::new(ErrorKind::Ended, "stream ended")),
        Err(e) => Err(e.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panics_become_errors() {
        assert_eq!(catch_panic(|| Ok::<_, String>(5)), Ok(5));
        let e = catch_panic::<()>(|| panic!("decoder bug {}", 7)).unwrap_err();
        assert_eq!(e, "internal error: decoder bug 7");
        let e = catch_panic::<()>(|| panic!("plain")).unwrap_err();
        assert_eq!(e, "internal error: plain");
    }
}
