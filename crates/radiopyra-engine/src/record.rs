//! Raw stream recording ("direct recording" in the old RadioSure).
//!
//! The compressed bytes are written exactly as received, so recordings keep the
//! station's original quality and cost no CPU. Splitting by track happens when
//! the ICY title changes.
//!
//! SPIKE: splits happen at the next read boundary, not at a codec frame
//! boundary. MP3 and ADTS decoders resynchronise, so files still play; frame
//! alignment and ID3 tagging come later.

use std::fs::{self, File};
use std::io::{self, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

pub struct Recorder {
    dir: PathBuf,
    station: String,
    extension: &'static str,
    split_by_track: bool,
    current: Option<(PathBuf, BufWriter<File>)>,
    pending_title: Option<String>,
    started: bool,
    files: Vec<PathBuf>,
    /// Stop at the next title change ("record only the current track").
    only_current: bool,
    done: bool,
}

pub type SharedRecorder = Arc<Mutex<Recorder>>;

/// A recorder that can be started and stopped while the stream plays.
pub type RecordSlot = Arc<Mutex<Option<Recorder>>>;

impl Recorder {
    pub fn new(
        dir: &Path,
        station: &str,
        content_type: Option<&str>,
        split_by_track: bool,
    ) -> io::Result<Self> {
        fs::create_dir_all(dir)?;
        Ok(Self {
            dir: dir.to_path_buf(),
            station: sanitize(station),
            extension: extension_for(content_type),
            split_by_track,
            current: None,
            pending_title: None,
            started: false,
            files: Vec::new(),
            only_current: false,
            done: false,
        })
    }

    /// Stop after the current track (at the next title change).
    pub fn only_current_track(mut self, yes: bool) -> Self {
        self.only_current = yes;
        self
    }

    /// Name the first file after the track that is playing now.
    pub fn with_title(mut self, title: Option<&str>) -> Self {
        self.pending_title = title.filter(|t| !t.trim().is_empty()).map(str::to_string);
        self
    }

    /// `true` once a "current track only" recording has finished.
    pub fn is_done(&self) -> bool {
        self.done
    }

    pub fn shared(self) -> SharedRecorder {
        Arc::new(Mutex::new(self))
    }

    /// Called when the stream title changes.
    pub fn on_title(&mut self, title: &str) {
        if self.only_current && self.started {
            self.done = true;
            if let Some((_, mut w)) = self.current.take() {
                let _ = w.flush();
            }
            return;
        }
        if self.split_by_track || !self.started {
            self.pending_title = Some(title.to_string());
        }
    }

    pub fn write(&mut self, data: &[u8]) -> io::Result<()> {
        if self.done {
            return Ok(());
        }
        if self.current.is_none()
            || (self.split_by_track && self.pending_title.is_some() && self.started)
        {
            self.rotate()?;
        }
        if let Some((_, w)) = &mut self.current {
            w.write_all(data)?;
        }
        Ok(())
    }

    fn rotate(&mut self) -> io::Result<()> {
        if let Some((_, mut w)) = self.current.take() {
            w.flush()?;
        }
        let title = self.pending_title.take();
        // "Artist - Title.mp3" for tracks, "Station 2026-12-01 21.05.33.mp3"
        // when the station sends no titles; duplicates get " (2)", " (3)"…
        let base = match title.as_deref().map(sanitize).filter(|t| !t.is_empty()) {
            Some(t) => t,
            None => format!("{} {}", self.station, timestamp()),
        };
        let mut path = self.dir.join(format!("{base}.{}", self.extension));
        let mut n = 2;
        while path.exists() {
            path = self.dir.join(format!("{base} ({n}).{}", self.extension));
            n += 1;
        }
        let file = File::create(&path)?;
        self.files.push(path.clone());
        self.current = Some((path, BufWriter::new(file)));
        self.started = true;
        Ok(())
    }

    pub fn finish(&mut self) -> io::Result<Vec<PathBuf>> {
        if let Some((_, mut w)) = self.current.take() {
            w.flush()?;
        }
        Ok(self.files.clone())
    }
}

/// Reader adapter that copies everything it reads into the recorder.
pub struct TeeReader<R: Read> {
    inner: R,
    slot: RecordSlot,
}

impl<R: Read> TeeReader<R> {
    pub fn new(inner: R, slot: RecordSlot) -> Self {
        Self { inner, slot }
    }
}

impl<R: Read> Read for TeeReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buf)?;
        if n > 0
            && let Ok(mut slot) = self.slot.lock()
            && let Some(r) = slot.as_mut()
        {
            // A recording failure (disk full, folder removed) must never stop
            // playback: the recorder is dropped and the player carries on.
            if r.write(&buf[..n]).is_err() {
                let _ = r.finish();
                *slot = None;
            }
        }
        Ok(n)
    }
}

fn extension_for(ct: Option<&str>) -> &'static str {
    match ct.unwrap_or("") {
        "audio/mpeg" | "audio/mp3" | "audio/mpeg3" | "audio/x-mpeg" => "mp3",
        "audio/aac" | "audio/aacp" | "audio/x-aac" | "audio/x-aacp" => "aac",
        "audio/ogg" | "application/ogg" | "audio/vorbis" => "ogg",
        "audio/opus" => "opus",
        "audio/flac" | "audio/x-flac" => "flac",
        "video/x-ms-asf" | "audio/x-ms-wma" => "wma",
        _ => "bin",
    }
}

/// Make a string safe as a file name on Windows, macOS and Linux.
pub fn sanitize(s: &str) -> String {
    let cleaned: String = s
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    let trimmed = cleaned.trim().trim_end_matches('.').trim();
    let mut out: String = trimmed.chars().take(120).collect();
    if out.is_empty() {
        out = "recording".into();
    }
    // Reserved device names on Windows.
    let upper = out.to_ascii_uppercase();
    let stem = upper.split('.').next().unwrap_or("");
    if matches!(stem, "CON" | "PRN" | "AUX" | "NUL")
        || (stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.as_bytes()[3].is_ascii_digit())
    {
        out.insert(0, '_');
    }
    out
}

fn timestamp() -> String {
    chrono::Local::now().format("%Y-%m-%d %H.%M.%S").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_names() {
        assert_eq!(sanitize("AC/DC: Back In Black?"), "AC_DC_ Back In Black_");
        assert_eq!(sanitize("CON"), "_CON");
        assert_eq!(sanitize("  ...  "), "recording");
    }
}
