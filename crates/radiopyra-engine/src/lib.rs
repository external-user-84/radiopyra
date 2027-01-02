//! RadioPyra audio engine.
//!
//! This crate contains everything between "a URL the user clicked" and "samples
//! reaching the sound card": an HTTP/ICY client that tolerates old SHOUTcast
//! servers, playlist resolution (PLS/M3U/HLS/ASX/XSPF), ICY metadata
//! demuxing, raw-stream recording, two interchangeable decoders (pure-Rust
//! Symphonia and an FFmpeg subprocess) and a cpal-based audio output.
//!
//! It starts life as the engine *spike* (see `tools/engine-spike`), so some
//! parts are intentionally simple and are marked with `SPIKE:` comments.

pub mod decode;
#[cfg(feature = "ffmpeg-inproc")]
pub mod decode_lib;
pub mod eq;
pub mod error;
pub mod icy;
pub mod output;
pub mod player;
pub mod playlist;
pub mod record;
pub mod resample;
pub mod source;
pub mod spectrum;

pub use radiopyra_net::{USER_AGENT, cancel, http, proxy, relay, system_proxy};

/// Interleaved PCM format description.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PcmFormat {
    pub rate: u32,
    pub channels: u16,
}
