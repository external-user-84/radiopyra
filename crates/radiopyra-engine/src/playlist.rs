//! Detection and parsing of playlist formats used by radio stations.

use url::Url;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaylistKind {
    Pls,
    M3u,
    /// HTTP Live Streaming media or master playlist.
    Hls,
    Asx,
    /// Windows Media `[Reference]` file (`Ref1=http://...`).
    AsfReference,
    Xspf,
}

impl PlaylistKind {
    pub fn name(self) -> &'static str {
        match self {
            PlaylistKind::Pls => "pls",
            PlaylistKind::M3u => "m3u",
            PlaylistKind::Hls => "hls",
            PlaylistKind::Asx => "asx",
            PlaylistKind::AsfReference => "asf-ref",
            PlaylistKind::Xspf => "xspf",
        }
    }
}

/// Content types that always mean "this is a playlist, not audio".
fn kind_from_content_type(ct: &str) -> Option<PlaylistKind> {
    Some(match ct {
        "audio/x-scpls" | "audio/scpls" | "application/pls+xml" | "audio/x-pls" => {
            PlaylistKind::Pls
        }
        "audio/x-mpegurl"
        | "audio/mpegurl"
        | "application/x-mpegurl"
        | "audio/m3u"
        | "audio/x-m3u" => PlaylistKind::M3u,
        "application/vnd.apple.mpegurl" | "application/vnd.apple.mpegurl.audio" => {
            PlaylistKind::Hls
        }
        "video/x-ms-asx" | "audio/x-ms-asx" | "video/x-ms-wax" | "audio/x-ms-wax"
        | "video/x-ms-wvx" => PlaylistKind::Asx,
        "application/xspf+xml" => PlaylistKind::Xspf,
        _ => return None,
    })
}

fn kind_from_extension(url: &Url) -> Option<PlaylistKind> {
    let path = url.path().to_ascii_lowercase();
    let ext = path.rsplit('.').next().unwrap_or("");
    Some(match ext {
        "pls" => PlaylistKind::Pls,
        "m3u" => PlaylistKind::M3u,
        "m3u8" => PlaylistKind::Hls,
        "asx" | "wax" | "wvx" => PlaylistKind::Asx,
        "xspf" => PlaylistKind::Xspf,
        _ => return None,
    })
}

fn kind_from_content(head: &[u8]) -> Option<PlaylistKind> {
    let text = String::from_utf8_lossy(&head[..head.len().min(4096)]);
    let t = text.trim_start_matches('\u{feff}').trim_start();
    let lower = t.to_ascii_lowercase();
    if lower.starts_with("[playlist]") {
        Some(PlaylistKind::Pls)
    } else if lower.starts_with("[reference]") {
        Some(PlaylistKind::AsfReference)
    } else if lower.starts_with("#extm3u") {
        if is_hls_text(&lower) {
            Some(PlaylistKind::Hls)
        } else {
            Some(PlaylistKind::M3u)
        }
    } else if lower.starts_with("<asx") {
        Some(PlaylistKind::Asx)
    } else if lower.starts_with("<?xml") && lower.contains("<playlist") && lower.contains("xspf") {
        Some(PlaylistKind::Xspf)
    } else if lower.starts_with("http://") || lower.starts_with("https://") {
        // A bare list of URLs served as text.
        Some(PlaylistKind::M3u)
    } else {
        None
    }
}

fn is_hls_text(lower: &str) -> bool {
    lower.contains("#ext-x-targetduration")
        || lower.contains("#ext-x-stream-inf")
        || lower.contains("#ext-x-media-sequence")
        || lower.contains("#ext-x-version")
}

/// Content types that are certainly audio; never sniff those as playlists.
pub fn is_audio_content_type(ct: &str) -> bool {
    ct.starts_with("audio/") && kind_from_content_type(ct).is_none()
        || ct == "application/ogg"
        || ct == "video/x-ms-asf"
        || ct == "application/octet-stream"
}

/// Decide whether a response is a playlist.
///
/// `head` is the first few kilobytes of the body. Content sniffing wins for
/// audio-looking types only if the body clearly starts like a playlist, which
/// handles servers that send playlists as `text/plain` or `audio/mpeg`.
pub fn detect(content_type: Option<&str>, url: &Url, head: &[u8]) -> Option<PlaylistKind> {
    let sniffed = kind_from_content(head);
    if let Some(ct) = content_type
        && let Some(k) = kind_from_content_type(ct)
    {
        // HLS often arrives as plain M3U content type; trust the content.
        return Some(match (k, sniffed) {
            (PlaylistKind::M3u, Some(PlaylistKind::Hls)) => PlaylistKind::Hls,
            (PlaylistKind::Hls, Some(PlaylistKind::M3u)) => PlaylistKind::M3u,
            _ => k,
        });
    }
    if sniffed.is_some() {
        return sniffed;
    }
    // Extension only counts when the server did not claim to send audio.
    match content_type {
        Some(ct) if is_audio_content_type(ct) => None,
        _ => kind_from_extension(url),
    }
}

/// Extract candidate stream URLs from a (non-HLS) playlist.
pub fn parse(kind: PlaylistKind, text: &str, base: &Url) -> Vec<Url> {
    let raw: Vec<String> = match kind {
        PlaylistKind::Pls => text
            .lines()
            .filter_map(|l| {
                let (k, v) = l.split_once('=')?;
                k.trim()
                    .to_ascii_lowercase()
                    .starts_with("file")
                    .then(|| v.trim().to_string())
            })
            .collect(),
        PlaylistKind::AsfReference => text
            .lines()
            .filter_map(|l| {
                let (k, v) = l.split_once('=')?;
                k.trim()
                    .to_ascii_lowercase()
                    .starts_with("ref")
                    .then(|| v.trim().to_string())
            })
            .collect(),
        PlaylistKind::M3u | PlaylistKind::Hls => text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(str::to_string)
            .collect(),
        PlaylistKind::Asx => attr_values(text, "href"),
        PlaylistKind::Xspf => tag_values(text, "location"),
    };
    let mut out = Vec::new();
    for r in raw {
        let r = r.trim_start_matches('\u{feff}');
        let resolved = Url::parse(r).or_else(|_| base.join(r));
        if let Ok(mut u) = resolved {
            // MMS over HTTP is served by the same servers as `mmsh://`.
            if u.scheme() == "mms" || u.scheme() == "mmsh" {
                let rest = u.as_str()[u.scheme().len()..].to_string();
                if let Ok(h) = Url::parse(&format!("http{rest}")) {
                    u = h;
                }
            }
            if !out.contains(&u) {
                out.push(u);
            }
        }
    }
    out
}

fn attr_values(text: &str, attr: &str) -> Vec<String> {
    let lower = text.to_ascii_lowercase();
    let needle = format!("{attr}=");
    let mut out = Vec::new();
    let mut pos = 0;
    while let Some(i) = lower[pos..].find(&needle) {
        let start = pos + i + needle.len();
        let rest = &text[start..];
        let quote = rest.chars().next();
        let val = match quote {
            Some(q @ ('"' | '\'')) => rest[1..].split(q).next().unwrap_or(""),
            _ => rest
                .split(|c: char| c.is_whitespace() || c == '>')
                .next()
                .unwrap_or(""),
        };
        out.push(xml_unescape(val));
        pos = start;
    }
    out
}

fn tag_values(text: &str, tag: &str) -> Vec<String> {
    let lower = text.to_ascii_lowercase();
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let mut out = Vec::new();
    let mut pos = 0;
    while let Some(i) = lower[pos..].find(&open) {
        let start = pos + i + open.len();
        let Some(j) = lower[start..].find(&close) else {
            break;
        };
        out.push(xml_unescape(text[start..start + j].trim()));
        pos = start + j;
    }
    out
}

fn xml_unescape(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> Url {
        Url::parse("http://example.com/radio/list.pls").unwrap()
    }

    #[test]
    fn pls() {
        let t = "[playlist]\nNumberOfEntries=2\nFile1=http://a.example:8000/live\nTitle1=A\nFile2=relative/stream\n";
        assert_eq!(
            detect(Some("audio/x-scpls"), &base(), t.as_bytes()),
            Some(PlaylistKind::Pls)
        );
        let urls = parse(PlaylistKind::Pls, t, &base());
        assert_eq!(urls[0].as_str(), "http://a.example:8000/live");
        assert_eq!(urls[1].as_str(), "http://example.com/radio/relative/stream");
    }

    #[test]
    fn hls_detected_even_with_m3u_type() {
        let t = "#EXTM3U\n#EXT-X-VERSION:3\n#EXT-X-STREAM-INF:BANDWIDTH=128000\nchunklist.m3u8\n";
        assert_eq!(
            detect(Some("audio/x-mpegurl"), &base(), t.as_bytes()),
            Some(PlaylistKind::Hls)
        );
    }

    #[test]
    fn audio_is_not_a_playlist() {
        let mp3 = [0xFFu8, 0xFB, 0x90, 0x64, 0, 0];
        let u = Url::parse("http://x/stream.m3u").unwrap();
        assert_eq!(detect(Some("audio/mpeg"), &u, &mp3), None);
    }

    #[test]
    fn asx_and_reference() {
        let asx = r#"<ASX version="3.0"><Entry><Ref href="http://wm.example/live?x=1&amp;y=2"/></Entry></ASX>"#;
        let urls = parse(PlaylistKind::Asx, asx, &base());
        assert_eq!(urls[0].as_str(), "http://wm.example/live?x=1&y=2");
        let r = "[Reference]\nRef1=http://wm.example/a\nRef2=mms://wm.example/b\n";
        let urls = parse(PlaylistKind::AsfReference, r, &base());
        assert_eq!(urls[1].as_str(), "http://wm.example/b");
    }
}
