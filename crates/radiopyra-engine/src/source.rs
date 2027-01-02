//! Turning a station URL into an audio byte stream.
//!
//! Station URLs are frequently playlists (sometimes nested), may redirect, and
//! may label themselves wrongly. `open` follows all of that and returns either
//! a raw audio stream or, for HLS, the playlist URL to hand to a decoder that
//! understands segments.

use std::io::{Cursor, Read};
use std::sync::Arc;
use std::time::Instant;

use url::Url;

use crate::cancel::Cancel;
use crate::http::{self, HttpError, RequestOptions};
use crate::playlist::{self, PlaylistKind};

#[derive(Debug, thiserror::Error)]
pub enum SourceError {
    #[error("{0}")]
    Http(#[from] HttpError),
    #[error("playlist contains no usable entries")]
    EmptyPlaylist,
    #[error("server returned {0}, not audio")]
    NotAudio(String),
    #[error("playlists nested too deeply")]
    TooDeep,
}

impl From<std::io::Error> for SourceError {
    fn from(e: std::io::Error) -> Self {
        SourceError::Http(HttpError::Io(e))
    }
}

#[derive(Debug, Clone, Default)]
pub struct StreamInfo {
    pub requested_url: String,
    pub final_url: String,
    pub content_type: Option<String>,
    pub icy_status_line: bool,
    pub icy_name: Option<String>,
    pub icy_genre: Option<String>,
    pub icy_url: Option<String>,
    pub icy_bitrate: Option<u32>,
    pub icy_metaint: Option<usize>,
    /// Playlist formats traversed to reach the stream, outermost first.
    pub playlists: Vec<PlaylistKind>,
    pub hls: bool,
    /// Time until response headers of the final stream arrived.
    pub connect_ms: u128,
}

pub enum Opened {
    Stream {
        info: StreamInfo,
        body: Box<dyn Read + Send>,
    },
    Hls {
        info: StreamInfo,
        url: Url,
    },
}

impl Opened {
    pub fn info(&self) -> &StreamInfo {
        match self {
            Opened::Stream { info, .. } | Opened::Hls { info, .. } => info,
        }
    }
}

const MAX_DEPTH: usize = 4;
const MAX_CANDIDATES: usize = 5;
const SNIFF_BYTES: usize = 4096;
const MAX_PLAYLIST_BYTES: u64 = 1 << 20;

pub fn open(
    url: &str,
    opts: &RequestOptions,
    cancel: Option<&Arc<Cancel>>,
) -> Result<Opened, SourceError> {
    let started = Instant::now();
    let mut info = StreamInfo {
        requested_url: url.to_string(),
        ..Default::default()
    };
    let mut result = open_inner(url, opts, cancel, &mut info, 0);
    if let Ok(o) = &mut result {
        match o {
            Opened::Stream { info: i, .. } | Opened::Hls { info: i, .. } => {
                i.connect_ms = started.elapsed().as_millis();
            }
        }
    }
    result
}

fn open_inner(
    url: &str,
    opts: &RequestOptions,
    cancel: Option<&Arc<Cancel>>,
    info: &mut StreamInfo,
    depth: usize,
) -> Result<Opened, SourceError> {
    if depth >= MAX_DEPTH {
        return Err(SourceError::TooDeep);
    }
    let mut resp = http::get(url, opts, cancel)?;
    let ct = resp.content_type();

    // Peek at the start of the body without losing it.
    let mut head = Vec::with_capacity(SNIFF_BYTES);
    let looks_like_audio = ct.as_deref().is_some_and(playlist::is_audio_content_type);
    if !looks_like_audio || ct.as_deref() == Some("application/octet-stream") {
        (&mut resp.body)
            .take(SNIFF_BYTES as u64)
            .read_to_end(&mut head)?;
    } else {
        // Read a small amount even for audio, to catch playlists labelled audio/mpeg.
        (&mut resp.body).take(16).read_to_end(&mut head)?;
    }

    if let Some(kind) = playlist::detect(ct.as_deref(), &resp.url, &head) {
        info.playlists.push(kind);
        if kind == PlaylistKind::Hls {
            info.hls = true;
            info.final_url = resp.url.to_string();
            info.content_type = ct;
            return Ok(Opened::Hls {
                info: info.clone(),
                url: resp.url,
            });
        }
        let mut text = head;
        resp.body.take(MAX_PLAYLIST_BYTES).read_to_end(&mut text)?;
        let text = crate::icy::decode_text(&text, Default::default());
        let entries = playlist::parse(kind, &text, &resp.url);
        if entries.is_empty() {
            return Err(SourceError::EmptyPlaylist);
        }
        let mut last_err = SourceError::EmptyPlaylist;
        for entry in entries.into_iter().take(MAX_CANDIDATES) {
            let mut sub = info.clone();
            match open_inner(entry.as_str(), opts, cancel, &mut sub, depth + 1) {
                Ok(o) => {
                    *info = sub;
                    return Ok(o);
                }
                Err(e) => last_err = e,
            }
        }
        return Err(last_err);
    }

    if let Some(c) = ct.as_deref()
        && (c.starts_with("text/html") || c.starts_with("application/json"))
    {
        return Err(SourceError::NotAudio(c.to_string()));
    }

    info.final_url = resp.url.to_string();
    info.content_type = ct;
    info.icy_status_line = resp.icy_status_line;
    info.icy_name = resp.header("icy-name").map(clean_header);
    info.icy_genre = resp.header("icy-genre").map(clean_header);
    info.icy_url = resp.header("icy-url").map(clean_header);
    info.icy_bitrate = resp
        .header("icy-br")
        .and_then(|v| v.split(',').next()?.trim().parse().ok());
    info.icy_metaint = resp
        .header("icy-metaint")
        .and_then(|v| v.trim().parse().ok())
        .filter(|&n: &usize| n > 0);

    let body: Box<dyn Read + Send> = Box::new(Cursor::new(head).chain(resp.body));
    Ok(Opened::Stream {
        info: info.clone(),
        body,
    })
}

/// Header values from radio servers are often Latin-1 mojibake; keep them
/// printable and trimmed.
fn clean_header(v: &str) -> String {
    v.chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .trim()
        .to_string()
}
