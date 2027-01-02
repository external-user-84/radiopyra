//! Audio decoders.
//!
//! Two backends with the same interface:
//! * **Symphonia**: pure Rust, in-process. Covers MP3, AAC-LC, Vorbis, FLAC.
//!   No HE-AAC (SBR/PS), no Opus, no HLS.
//! * **FFmpeg subprocess**: runs `ffmpeg` and reads interleaved f32 PCM from
//!   its stdout. Covers everything FFmpeg does, including HE-AAC, Opus, WMA
//!   and HLS.
//!
//! SPIKE: the subprocess is a stand-in for linking libavcodec in-process; the
//! spike measures what each backend can play before committing to one.

use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;

use symphonia::core::codecs::CodecParameters;
use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error as SymError;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::{MediaSourceStream, ReadOnlySource};
use symphonia::core::meta::MetadataOptions;

use crate::PcmFormat;
use crate::cancel::Cancel;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecoderKind {
    /// Pick per stream: Symphonia for formats it handles fully, FFmpeg otherwise.
    Auto,
    Symphonia,
    /// FFmpeg as a child process.
    Ffmpeg,
    /// FFmpeg libraries linked in-process (feature `ffmpeg-inproc`).
    FfmpegLib,
}

impl DecoderKind {
    pub fn name(self) -> &'static str {
        match self {
            DecoderKind::Auto => "auto",
            DecoderKind::Symphonia => "symphonia",
            DecoderKind::Ffmpeg => "ffmpeg",
            DecoderKind::FfmpegLib => "ffmpeg-lib",
        }
    }

    /// Resolve `Auto` for a given stream.
    pub fn resolve(self, content_type: Option<&str>, hls: bool) -> DecoderKind {
        if self != DecoderKind::Auto {
            return self;
        }
        // Decision D3: with FFmpeg linked in-process it decodes everything.
        if cfg!(feature = "ffmpeg-inproc") {
            return DecoderKind::FfmpegLib;
        }
        if hls {
            return DecoderKind::Ffmpeg;
        }
        match content_type.unwrap_or("") {
            // AAC may be HE-AAC (Symphonia would play only the core at half
            // bandwidth); Ogg may be Opus. Let FFmpeg handle both.
            "audio/mpeg" | "audio/mp3" | "audio/mpeg3" | "audio/x-mpeg" | "audio/flac"
            | "audio/x-flac" => DecoderKind::Symphonia,
            _ => DecoderKind::Ffmpeg,
        }
    }
}

/// Run the chosen decoder (`Auto` must be resolved first).
pub fn run(
    kind: DecoderKind,
    input: FfmpegInput,
    content_type: Option<&str>,
    ffmpeg: &Path,
    out_rate: u32,
    cancel: Option<&Arc<Cancel>>,
    sink: Sink<'_>,
) -> Result<DecodeSummary, DecodeError> {
    match (kind, input) {
        (DecoderKind::Symphonia, FfmpegInput::Reader(r)) => decode_symphonia(r, content_type, sink),
        (DecoderKind::Symphonia, FfmpegInput::Url(_)) => {
            Err(DecodeError::Unsupported("HLS (segmented stream)".into()))
        }
        #[cfg(feature = "ffmpeg-inproc")]
        (DecoderKind::FfmpegLib, input) => {
            crate::decode_lib::decode_ffmpeg_lib(input, content_type, out_rate, cancel, sink)
        }
        #[cfg(not(feature = "ffmpeg-inproc"))]
        (DecoderKind::FfmpegLib, _) => Err(DecodeError::Unsupported(
            "built without the ffmpeg-inproc feature".into(),
        )),
        (_, input) => decode_ffmpeg(ffmpeg, input, out_rate, cancel, sink),
    }
}

#[derive(Debug, thiserror::Error)]
pub enum DecodeError {
    #[error("unrecognised stream format: {0}")]
    Probe(String),
    #[error("no decodable audio track")]
    NoTrack,
    #[error("unsupported codec: {0}")]
    Unsupported(String),
    #[error("decoder error: {0}")]
    Codec(String),
    #[error("stream corrupt: too many consecutive decode errors")]
    Corrupt,
    #[error("cannot start ffmpeg ({0}); install FFmpeg or pass its path")]
    Spawn(String),
    #[error("ffmpeg: {0}")]
    Ffmpeg(String),
    #[error("I/O: {0}")]
    Io(#[from] io::Error),
    /// From a server that the decoder talks to itself (HLS).
    #[error("HTTP status {0}")]
    Status(u16),
    #[error("the stream ended before any sound")]
    Ended,
}

/// What a decoder hands to its consumer.
pub enum DecodeOut<'a> {
    /// Human-readable codec description, sent once before audio.
    Codec(String),
    /// Interleaved f32 samples.
    Pcm(&'a [f32], PcmFormat),
}

/// Return `false` to stop decoding.
pub type Sink<'a> = &'a mut dyn FnMut(DecodeOut<'_>) -> bool;

#[derive(Debug, Clone, Default)]
pub struct DecodeSummary {
    pub codec: String,
    pub format: Option<PcmFormat>,
    pub frames: u64,
    pub errors: u32,
}

impl DecodeSummary {
    pub fn seconds(&self) -> f64 {
        match self.format {
            Some(f) if f.rate > 0 => self.frames as f64 / f64::from(f.rate),
            _ => 0.0,
        }
    }
}

// ---------------------------------------------------------------- Symphonia

/// Symphonia needs `Read + Send + Sync`; network readers are only `Send`.
struct SyncReader<R>(Mutex<R>);

impl<R: Read> Read for SyncReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.0
            .get_mut()
            .map_err(|_| io::Error::other("poisoned"))?
            .read(buf)
    }
}

fn extension_hint(ct: &str) -> Option<&'static str> {
    Some(match ct {
        "audio/mpeg" | "audio/mp3" | "audio/mpeg3" | "audio/x-mpeg" => "mp3",
        "audio/aac" | "audio/aacp" | "audio/x-aac" | "audio/x-aacp" => "aac",
        "audio/ogg" | "application/ogg" | "audio/vorbis" | "audio/opus" => "ogg",
        "audio/flac" | "audio/x-flac" => "flac",
        "audio/mp4" | "audio/m4a" | "audio/x-m4a" => "m4a",
        "audio/wav" | "audio/x-wav" => "wav",
        _ => return None,
    })
}

pub fn decode_symphonia(
    reader: Box<dyn Read + Send>,
    content_type: Option<&str>,
    sink: Sink<'_>,
) -> Result<DecodeSummary, DecodeError> {
    const MAX_CONSECUTIVE_ERRORS: u32 = 100;

    let source = ReadOnlySource::new(SyncReader(Mutex::new(reader)));
    let mss = MediaSourceStream::new(Box::new(source), Default::default());
    let mut hint = Hint::new();
    if let Some(ct) = content_type {
        hint.mime_type(ct);
        if let Some(ext) = extension_hint(ct) {
            hint.with_extension(ext);
        }
    }

    let probe = symphonia::default::get_probe();
    let mut format = probe
        .probe(
            &hint,
            mss,
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .map_err(|e| DecodeError::Probe(e.to_string()))?;

    let track = format
        .first_track_known_codec(TrackType::Audio)
        .ok_or(DecodeError::NoTrack)?;
    let track_id = track.id;
    let params = match &track.codec_params {
        Some(CodecParameters::Audio(p)) => p.clone(),
        _ => return Err(DecodeError::NoTrack),
    };
    let codecs = symphonia::default::get_codecs();
    let opts = AudioDecoderOptions::default();
    let mut decoder = codecs
        .make_audio_decoder(&params, &opts)
        .map_err(|e| DecodeError::Unsupported(e.to_string()))?;

    let mut summary = DecodeSummary {
        codec: decoder.codec_info().long_name.to_string(),
        ..Default::default()
    };
    if !sink(DecodeOut::Codec(summary.codec.clone())) {
        return Ok(summary);
    }

    let mut scratch: Vec<f32> = Vec::new();
    let mut consecutive = 0u32;
    loop {
        let packet = match format.next_packet() {
            Ok(Some(p)) => p,
            Ok(None) => break,
            Err(SymError::IoError(e)) if is_end(&e) => break,
            Err(SymError::IoError(e)) => return Err(DecodeError::Io(e)),
            Err(SymError::ResetRequired) => {
                decoder = codecs
                    .make_audio_decoder(&params, &opts)
                    .map_err(|e| DecodeError::Unsupported(e.to_string()))?;
                continue;
            }
            Err(SymError::DecodeError(_)) => {
                summary.errors += 1;
                consecutive += 1;
                if consecutive > MAX_CONSECUTIVE_ERRORS {
                    return Err(DecodeError::Corrupt);
                }
                continue;
            }
            Err(e) => return Err(DecodeError::Codec(e.to_string())),
        };
        if packet.track_id != track_id {
            continue;
        }
        match decoder.decode(&packet) {
            Ok(buf) => {
                consecutive = 0;
                let spec = buf.spec();
                let fmt = PcmFormat {
                    rate: spec.rate(),
                    channels: u16::try_from(spec.channels().count()).unwrap_or(2),
                };
                if fmt.rate == 0 || fmt.channels == 0 || buf.frames() == 0 {
                    continue;
                }
                scratch.clear();
                buf.copy_to_vec_interleaved(&mut scratch);
                summary.frames += buf.frames() as u64;
                summary.format = Some(fmt);
                if !sink(DecodeOut::Pcm(&scratch, fmt)) {
                    break;
                }
            }
            Err(SymError::DecodeError(_)) => {
                summary.errors += 1;
                consecutive += 1;
                if consecutive > MAX_CONSECUTIVE_ERRORS {
                    return Err(DecodeError::Corrupt);
                }
            }
            Err(SymError::IoError(e)) if is_end(&e) => break,
            Err(e) => return Err(DecodeError::Codec(e.to_string())),
        }
    }
    Ok(summary)
}

fn is_end(e: &io::Error) -> bool {
    matches!(
        e.kind(),
        io::ErrorKind::UnexpectedEof
            | io::ErrorKind::ConnectionAborted
            | io::ErrorKind::ConnectionReset
    )
}

// ---------------------------------------------------------------- FFmpeg

pub enum FfmpegInput {
    /// Bytes we fetched ourselves (keeps ICY metadata and recording in our hands).
    Reader(Box<dyn Read + Send>),
    /// Let FFmpeg fetch the URL itself (needed for HLS).
    Url(String),
}

pub fn decode_ffmpeg(
    ffmpeg: &Path,
    input: FfmpegInput,
    out_rate: u32,
    cancel: Option<&Arc<Cancel>>,
    sink: Sink<'_>,
) -> Result<DecodeSummary, DecodeError> {
    const OUT_CHANNELS: u16 = 2;
    let rate_arg = out_rate.to_string();

    let mut cmd = Command::new(ffmpeg);
    cmd.args(["-hide_banner", "-nostats", "-loglevel", "info"]);
    let reader = match input {
        FfmpegInput::Url(url) => {
            cmd.args([
                "-user_agent",
                crate::USER_AGENT,
                "-reconnect",
                "1",
                "-reconnect_streamed",
                "1",
            ]);
            cmd.args(["-reconnect_delay_max", "5"]);
            if let Some(proxy) = crate::relay::url_for_ffmpeg()? {
                cmd.args(["-http_proxy", &proxy, "-http_persistent", "0"]);
            }
            cmd.args(["-i", &url]);
            cmd.stdin(Stdio::null());
            None
        }
        FfmpegInput::Reader(r) => {
            cmd.args(["-i", "pipe:0"]);
            cmd.stdin(Stdio::piped());
            Some(r)
        }
    };
    cmd.args([
        "-vn", "-sn", "-dn", "-map", "0:a:0", "-f", "f32le", "-ac", "2", "-ar", &rate_arg, "pipe:1",
    ]);
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| DecodeError::Spawn(format!("{}: {e}", ffmpeg.display())))?;
    let stdin = child.stdin.take();
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| DecodeError::Spawn("no stdout".into()))?;
    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| DecodeError::Spawn("no stderr".into()))?;
    let child = Arc::new(Mutex::new(child));
    if let Some(c) = cancel {
        c.register_child(child.clone());
    }

    // Feed the stream into FFmpeg.
    let feeder = match (reader, stdin) {
        (Some(mut r), Some(mut w)) => Some(thread::spawn(move || {
            let mut buf = vec![0u8; 16 * 1024];
            loop {
                match r.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        if w.write_all(&buf[..n]).is_err() {
                            break;
                        }
                    }
                }
            }
            // Dropping `w` closes FFmpeg's stdin so it can finish.
        })),
        _ => None,
    };

    // Collect codec description and the last log lines from stderr.
    let (codec_tx, codec_rx) = crossbeam_channel::bounded::<String>(1);
    let log_tail = Arc::new(Mutex::new(Vec::<String>::new()));
    let log_tail2 = log_tail.clone();
    let logger = thread::spawn(move || {
        let mut sent = false;
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            if !sent
                && line.contains("Stream #")
                && let Some(desc) = audio_description(&line)
            {
                let _ = codec_tx.send(desc);
                sent = true;
            }
            if let Ok(mut t) = log_tail2.lock() {
                t.push(line);
                let len = t.len();
                if len > 8 {
                    t.drain(..len - 8);
                }
            }
        }
    });

    let fmt = PcmFormat {
        rate: out_rate,
        channels: OUT_CHANNELS,
    };
    let mut summary = DecodeSummary {
        format: Some(fmt),
        ..Default::default()
    };
    let mut bytes = vec![0u8; 32 * 1024];
    let mut carry: Vec<u8> = Vec::new();
    let mut samples: Vec<f32> = Vec::new();
    let mut codec_sent = false;
    let mut stopped_by_sink = false;

    loop {
        let n = match stdout.read(&mut bytes) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        };
        if !codec_sent {
            if let Ok(desc) = codec_rx.try_recv() {
                summary.codec = desc;
            }
            if summary.codec.is_empty() {
                summary.codec = "ffmpeg".into();
            }
            codec_sent = true;
            if !sink(DecodeOut::Codec(summary.codec.clone())) {
                stopped_by_sink = true;
                break;
            }
        }
        carry.extend_from_slice(&bytes[..n]);
        let whole = carry.len() / 4 * 4;
        samples.clear();
        samples.extend(
            carry[..whole]
                .as_chunks::<4>()
                .0
                .iter()
                .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])),
        );
        carry.drain(..whole);
        let frames = samples.len() / usize::from(OUT_CHANNELS);
        if frames == 0 {
            continue;
        }
        summary.frames += frames as u64;
        if !sink(DecodeOut::Pcm(
            &samples[..frames * usize::from(OUT_CHANNELS)],
            fmt,
        )) {
            stopped_by_sink = true;
            break;
        }
    }

    if let Ok(mut c) = child.lock() {
        if stopped_by_sink {
            let _ = c.kill();
        }
        let _ = c.wait();
    }
    drop(stdout);
    if let Some(f) = feeder {
        // The feeder may be blocked on a network read; it ends when the socket
        // is shut down by `Cancel` or the stream closes. Do not wait for it.
        drop(f);
    }
    let _ = logger.join();

    if summary.codec.is_empty()
        && let Ok(desc) = codec_rx.try_recv()
    {
        summary.codec = desc;
    }
    if summary.frames == 0 && !stopped_by_sink && !cancel.is_some_and(|c| c.is_cancelled()) {
        let tail = log_tail.lock().map(|t| t.join(" | ")).unwrap_or_default();
        return Err(DecodeError::Ffmpeg(shorten(&tail, 300)));
    }
    Ok(summary)
}

/// From `Stream #0:0: Audio: aac (HE-AAC), 44100 Hz, stereo, fltp, 64 kb/s`
/// extract `aac (HE-AAC), 44100 Hz, stereo, 64 kb/s`.
fn audio_description(line: &str) -> Option<String> {
    let idx = line.find("Audio: ")?;
    let rest = &line[idx + 7..];
    let parts: Vec<&str> = rest.split(", ").map(str::trim).collect();
    let keep: Vec<&str> = parts
        .iter()
        .enumerate()
        .filter(|(i, p)| {
            *i == 0
                || p.ends_with("Hz")
                || p.ends_with("kb/s")
                || matches!(**p, "mono" | "stereo")
                || p.contains("channels")
        })
        .map(|(_, p)| *p)
        .collect();
    Some(keep.join(", "))
}

fn shorten(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        let start = s.chars().count() - max;
        format!("…{}", s.chars().skip(start).collect::<String>())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ffmpeg_audio_line() {
        let l = "  Stream #0:0: Audio: aac (HE-AAC), 44100 Hz, stereo, fltp, 64 kb/s";
        assert_eq!(
            audio_description(l).unwrap(),
            "aac (HE-AAC), 44100 Hz, stereo, 64 kb/s"
        );
    }

    #[test]
    #[cfg(not(feature = "ffmpeg-inproc"))]
    fn auto_selection() {
        assert_eq!(
            DecoderKind::Auto.resolve(Some("audio/mpeg"), false),
            DecoderKind::Symphonia
        );
        assert_eq!(
            DecoderKind::Auto.resolve(Some("audio/aacp"), false),
            DecoderKind::Ffmpeg
        );
        assert_eq!(
            DecoderKind::Auto.resolve(Some("audio/mpeg"), true),
            DecoderKind::Ffmpeg
        );
    }
}
