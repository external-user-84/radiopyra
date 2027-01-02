//! Stream recording.
//!
//! By default the compressed bytes are written exactly as received ("direct
//! recording" in the old RadioSure), so recordings keep the station's
//! original quality and cost no CPU. Optionally the decoded sound is
//! re-encoded to MP3 (LAME) instead, which also works for HLS streams and
//! gets ID3 tags. Splitting by track happens when the ICY title changes.
//!
//! SPIKE: splits happen at the next read boundary, not at a codec frame
//! boundary. MP3 and ADTS decoders resynchronise, so files still play; frame
//! alignment and ID3 tagging come later.

use std::fs::{self, File};
use std::io::{self, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use mp3lame_encoder::{Builder, FlushNoGap, InterleavedPcm};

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
    /// Re-encode to MP3 instead of writing the stream as received.
    mp3: Option<Mp3>,
    /// Title of the track in the current file (for the MP3 tags).
    file_title: Option<String>,
    /// Station name as given (unsanitised), for the MP3 tags.
    station_label: String,
    /// Bytes written so far into all files of this recording.
    bytes: u64,
    /// Split recordings: delete tracks shorter than this (ads, jingles).
    skip_shorter: Option<std::time::Duration>,
    /// Split recordings: leave out tracks whose file already exists.
    skip_recorded: bool,
    /// When the current file was opened.
    file_started: Option<std::time::Instant>,
    /// The current track is left out (already recorded): nothing is written
    /// until the next title.
    skipping: bool,
}

/// MP3 encoder state; one encoder per file, so each file gets its own tags.
struct Mp3 {
    kbps: u32,
    /// The encoder and the input format it was built for.
    enc: Option<(u32, mp3lame_encoder::Encoder)>,
    stereo: Vec<f32>,
    out: Vec<u8>,
}

pub type SharedRecorder = Arc<Mutex<Recorder>>;

/// A recorder that can be started and stopped while the stream plays.
pub type RecordSlot = Arc<Mutex<Option<Recorder>>>;

/// The stream since the last title change (spec F5.5, "record from the
/// start of the song"), at most `cap` bytes; empty when switched off.
#[derive(Default)]
pub struct Backlog {
    data: std::collections::VecDeque<u8>,
    cap: usize,
    title: Option<String>,
}

pub type BacklogSlot = Arc<Mutex<Backlog>>;

/// 5 minutes at 160 kb/s.
pub const BACKLOG_CAP: usize = 6 * 1024 * 1024;

impl Backlog {
    pub fn new(cap: usize) -> Self {
        Self {
            data: Default::default(),
            cap,
            title: None,
        }
    }

    fn push(&mut self, bytes: &[u8]) {
        if self.cap == 0 || self.title.is_none() {
            return; // off, or no song to go back to yet
        }
        self.data.extend(bytes);
        let over = self.data.len().saturating_sub(self.cap);
        self.data.drain(..over);
    }

    /// A new song began: forget the previous one.
    pub fn on_title(&mut self, title: &str) {
        if self.title.as_deref() != Some(title) {
            // no title: nothing to go back to until the next song
            self.title = (!title.is_empty()).then(|| title.to_string());
            self.data.clear();
        }
    }

    /// The current song so far.
    pub fn since_title(&self) -> Vec<u8> {
        self.data.iter().copied().collect()
    }
}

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
            mp3: None,
            file_title: None,
            station_label: station.to_string(),
            bytes: 0,
            skip_shorter: None,
            skip_recorded: false,
            file_started: None,
            skipping: false,
        })
    }

    /// Name files after what the decoder found (`codec` as in
    /// `PlayerEvent::Codec`) where the server's content type says nothing
    /// or is wrong.
    pub fn of_codec(mut self, codec: Option<&str>) -> Self {
        if let Some(ext) = codec.and_then(|c| extension_of_codec(c, self.extension)) {
            self.extension = ext;
        }
        self
    }

    /// With splitting: delete each track shorter than `min` when it ends
    /// (spec F5.6; the cut-off first and last tracks too).
    pub fn skip_shorter_than(mut self, min: Option<std::time::Duration>) -> Self {
        self.skip_shorter = min;
        self
    }

    /// With splitting: leave out tracks already recorded (same file name).
    pub fn skip_recorded(mut self, on: bool) -> Self {
        self.skip_recorded = on;
        self
    }

    /// Re-encode to MP3 at `kbps` (feed it with [`Recorder::write_pcm`]).
    pub fn transcode_mp3(mut self, kbps: u32) -> Self {
        self.mp3 = Some(Mp3 {
            kbps,
            enc: None,
            stereo: Vec::new(),
            out: Vec::new(),
        });
        self.extension = "mp3";
        self
    }

    /// `true` when the recorder wants decoded sound rather than stream bytes.
    pub fn is_transcoding(&self) -> bool {
        self.mp3.is_some()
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

    /// Bytes written so far (all files of this recording).
    pub fn bytes_written(&self) -> u64 {
        self.bytes
    }

    pub fn shared(self) -> SharedRecorder {
        Arc::new(Mutex::new(self))
    }

    /// Called when the stream title changes.
    pub fn on_title(&mut self, title: &str) {
        if title.is_empty() {
            return; // an advert or the news: part of the same file
        }
        if self.only_current && self.started {
            self.done = true;
            let _ = self.close_file();
            return;
        }
        if self.split_by_track || !self.started {
            self.pending_title = Some(title.to_string());
        }
    }

    /// Stream bytes as received (ignored when re-encoding to MP3).
    pub fn write(&mut self, data: &[u8]) -> io::Result<()> {
        if self.done || self.mp3.is_some() {
            return Ok(());
        }
        self.rotate_if_due()?;
        if let Some((_, w)) = &mut self.current {
            w.write_all(data)?;
            self.bytes += data.len() as u64;
        }
        Ok(())
    }

    /// Decoded sound, interleaved `channels` at `rate` Hz, samples in -1..1
    /// (only used when re-encoding to MP3).
    pub fn write_pcm(&mut self, samples: &[f32], rate: u32, channels: u16) -> io::Result<()> {
        if self.done || self.mp3.is_none() || samples.is_empty() || channels == 0 {
            return Ok(());
        }
        self.rotate_if_due()?;
        // the format changed mid-file (rare): finish the frames of the old one
        if self
            .mp3
            .as_ref()
            .and_then(|m| m.enc.as_ref())
            .is_some_and(|(r, _)| *r != rate)
        {
            self.flush_mp3()?;
        }
        let Some(mp3) = self.mp3.as_mut() else {
            return Ok(());
        };
        if mp3.enc.is_none() {
            mp3.enc = Some((rate, build_encoder(rate, mp3.kbps)?));
        }
        // LAME takes stereo: mono is doubled, extra channels are dropped
        let ch = usize::from(channels);
        mp3.stereo.clear();
        for frame in samples.chunks_exact(ch) {
            let l = frame[0];
            let r = if ch > 1 { frame[1] } else { l };
            mp3.stereo.push(l.clamp(-1.0, 1.0));
            mp3.stereo.push(r.clamp(-1.0, 1.0));
        }
        let frames = mp3.stereo.len() / 2;
        mp3.out.clear();
        mp3.out
            .reserve(mp3lame_encoder::max_required_buffer_size(frames));
        let (_, enc) = mp3.enc.as_mut().expect("encoder built above");
        enc.encode_to_vec(InterleavedPcm(&mp3.stereo), &mut mp3.out)
            .map_err(|e| io::Error::other(format!("MP3 encoder: {e:?}")))?;
        if let Some((_, w)) = &mut self.current {
            w.write_all(&mp3.out)?;
            self.bytes += mp3.out.len() as u64;
        }
        Ok(())
    }

    fn rotate_if_due(&mut self) -> io::Result<()> {
        if (self.current.is_none() && !self.skipping)
            || (self.split_by_track && self.pending_title.is_some() && self.started)
        {
            self.rotate()?;
        }
        Ok(())
    }

    /// Write out what the MP3 encoder still holds and drop it.
    fn flush_mp3(&mut self) -> io::Result<()> {
        let Some(mp3) = self.mp3.as_mut() else {
            return Ok(());
        };
        let Some((_, mut enc)) = mp3.enc.take() else {
            return Ok(());
        };
        mp3.out.clear();
        mp3.out.reserve(7200);
        enc.flush_to_vec::<FlushNoGap>(&mut mp3.out)
            .map_err(|e| io::Error::other(format!("MP3 encoder: {e:?}")))?;
        if let Some((_, w)) = &mut self.current {
            w.write_all(&mp3.out)?;
            self.bytes += mp3.out.len() as u64;
        }
        Ok(())
    }

    fn close_file(&mut self) -> io::Result<()> {
        self.flush_mp3()?;
        if let Some((path, mut w)) = self.current.take() {
            w.flush()?;
            drop(w);
            let short = self.split_by_track
                && self
                    .skip_shorter
                    .zip(self.file_started)
                    .is_some_and(|(min, at)| at.elapsed() < min);
            if short && fs::remove_file(&path).is_ok() {
                self.files.retain(|f| *f != path);
            }
        }
        Ok(())
    }

    fn rotate(&mut self) -> io::Result<()> {
        self.close_file()?;
        let title = self.pending_title.take();
        self.file_title = title.clone();
        // "Artist - Title.mp3" for tracks, "Station 2026-12-01 21.05.33.mp3"
        // when the station sends no titles; duplicates get " (2)", " (3)"…
        let base = match title.as_deref().map(sanitize).filter(|t| !t.is_empty()) {
            Some(t) => t,
            None => format!("{} {}", self.station, timestamp()),
        };
        let mut path = self.dir.join(format!("{base}.{}", self.extension));
        self.skipping =
            self.split_by_track && self.skip_recorded && title.is_some() && path.exists();
        if self.skipping {
            self.started = true;
            return Ok(());
        }
        let mut n = 2;
        while path.exists() {
            path = self.dir.join(format!("{base} ({n}).{}", self.extension));
            n += 1;
        }
        let file = File::create(&path)?;
        self.files.push(path.clone());
        self.file_started = Some(std::time::Instant::now());
        let mut w = BufWriter::new(file);
        if matches!(self.extension, "mp3" | "aac") {
            let tag = id3v2_tag(self.file_title.as_deref(), &self.station_label);
            w.write_all(&tag)?;
            self.bytes += tag.len() as u64;
        }
        self.current = Some((path, w));
        self.started = true;
        Ok(())
    }

    pub fn finish(&mut self) -> io::Result<Vec<PathBuf>> {
        self.close_file()?;
        Ok(self.files.clone())
    }
}

/// Reader adapter that copies everything it reads into the recorder (and
/// into the backlog, under the recorder's lock, so that starting a
/// recording with the backlog neither loses nor repeats bytes).
pub struct TeeReader<R: Read> {
    inner: R,
    slot: RecordSlot,
    backlog: Option<BacklogSlot>,
}

impl<R: Read> TeeReader<R> {
    pub fn new(inner: R, slot: RecordSlot, backlog: Option<BacklogSlot>) -> Self {
        Self {
            inner,
            slot,
            backlog,
        }
    }
}

impl<R: Read> Read for TeeReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buf)?;
        if n == 0 {
            return Ok(0);
        }
        let Ok(mut slot) = self.slot.lock() else {
            return Ok(n);
        };
        if let Some(b) = &self.backlog
            && let Ok(mut b) = b.lock()
        {
            b.push(&buf[..n]);
        }
        if let Some(r) = slot.as_mut() {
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

/// An MP3 encoder for one file. It writes no tags: LAME's are Latin-1, which
/// would spoil "Żółć" (see [`id3v2_tag`]).
fn build_encoder(rate: u32, kbps: u32) -> io::Result<mp3lame_encoder::Encoder> {
    use mp3lame_encoder::{Bitrate, Mode, Quality};
    let err = |e: &dyn std::fmt::Debug| io::Error::other(format!("MP3 encoder: {e:?}"));
    let brate = match kbps {
        0..=96 => Bitrate::Kbps96,
        97..=128 => Bitrate::Kbps128,
        129..=160 => Bitrate::Kbps160,
        161..=192 => Bitrate::Kbps192,
        193..=256 => Bitrate::Kbps256,
        _ => Bitrate::Kbps320,
    };
    let mut b = Builder::new().ok_or_else(|| io::Error::other("MP3 encoder: out of memory"))?;
    b.set_num_channels(2).map_err(|e| err(&e))?;
    b.set_sample_rate(rate).map_err(|e| err(&e))?;
    b.set_brate(brate).map_err(|e| err(&e))?;
    b.set_mode(Mode::JointStereo).map_err(|e| err(&e))?;
    b.set_quality(Quality::Good).map_err(|e| err(&e))?;
    b.build().map_err(|e| err(&e))
}

/// An ID3v2.3 tag (UTF-16 text) for the start of a recorded MP3 or AAC
/// file (spec F5.7): song and artist from "Artist - Title", the
/// station as album, the year and "Recorded by RadioPyra".
fn id3v2_tag(title: Option<&str>, station: &str) -> Vec<u8> {
    fn utf16(s: &str) -> Vec<u8> {
        let mut v = vec![0xff, 0xfe];
        v.extend(s.encode_utf16().flat_map(|u| u.to_le_bytes()));
        v
    }
    fn frame(out: &mut Vec<u8>, id: &[u8; 4], data: &[u8]) {
        out.extend_from_slice(id);
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        out.extend_from_slice(&[0, 0]);
        out.extend_from_slice(data);
    }
    let (artist, song) = match title.map(str::trim).filter(|t| !t.is_empty()) {
        Some(t) => match t.split_once(" - ") {
            Some((a, s)) => (a.trim(), s.trim()),
            None => ("", t),
        },
        None => ("", ""),
    };
    let mut frames = Vec::new();
    let mut text = |id: &[u8; 4], value: &str| {
        if !value.is_empty() {
            let mut data = vec![1u8];
            data.extend(utf16(value));
            frame(&mut frames, id, &data);
        }
    };
    text(b"TIT2", song);
    text(b"TPE1", artist);
    text(b"TALB", station);
    text(b"TYER", &chrono::Local::now().format("%Y").to_string());
    let mut comment = vec![1u8];
    comment.extend_from_slice(b"eng");
    comment.extend(utf16(""));
    comment.extend_from_slice(&[0, 0]);
    comment.extend(utf16("Recorded by RadioPyra"));
    frame(&mut frames, b"COMM", &comment);
    let size = frames.len() as u32;
    // the tag size is "synchsafe": 7 bits per byte
    let mut tag = b"ID3\x03\x00\x00".to_vec();
    tag.extend([
        (size >> 21) as u8 & 0x7f,
        (size >> 14) as u8 & 0x7f,
        (size >> 7) as u8 & 0x7f,
        size as u8 & 0x7f,
    ]);
    tag.extend(frames);
    tag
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

/// The right ending for `codec`, unless `current` already fits.
fn extension_of_codec(codec: &str, current: &str) -> Option<&'static str> {
    let is = |name: &str| codec.starts_with(name);
    match current {
        "bin" if is("mp3") || is("mp2") => Some("mp3"),
        "bin" if is("aac") => Some("aac"),
        "bin" if is("vorbis") || is("opus") || is("libopus") => Some("ogg"),
        "bin" if is("flac") => Some("flac"),
        "bin" if is("wma") => Some("wma"),
        "aac" if is("mp3") => Some("mp3"),
        "mp3" if is("aac") => Some("aac"),
        _ => None,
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
    fn mp3_split_by_track() {
        let dir = std::env::temp_dir().join(format!("radiopyra-mp3-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let mut r = Recorder::new(&dir, "Test FM", Some("audio/aac"), true)
            .unwrap()
            .transcode_mp3(128)
            .with_title(Some("Artist - One"));
        // 1 s of a 440 Hz tone, stereo 48 kHz, in 10 blocks
        let block: Vec<f32> = (0..4800)
            .flat_map(|i| {
                let v = (i as f32 * 440.0 * std::f32::consts::TAU / 48000.0).sin() * 0.3;
                [v, v]
            })
            .collect();
        for _ in 0..10 {
            r.write_pcm(&block, 48000, 2).unwrap();
        }
        r.write(b"ignored when re-encoding").unwrap();
        r.on_title("Artist - Two");
        for _ in 0..10 {
            r.write_pcm(&block, 48000, 2).unwrap();
        }
        let files = r.finish().unwrap();
        assert_eq!(files.len(), 2);
        assert!(files[0].ends_with("Artist - One.mp3"));
        for f in &files {
            let data = fs::read(f).unwrap();
            // ID3v2 tag first, then ~1 s at 128 kb/s (~16 kB)
            assert!(data.starts_with(b"ID3"), "{}", f.display());
            assert!(
                data.len() > 12_000,
                "{} is {} bytes",
                f.display(),
                data.len()
            );
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn skips_short_and_recorded_tracks() {
        use std::time::Duration;
        let dir = std::env::temp_dir().join(format!("radiopyra-skip-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("Old - Song.mp3"), b"recorded before").unwrap();
        let mut r = Recorder::new(&dir, "Test FM", Some("audio/mpeg"), true)
            .unwrap()
            .skip_shorter_than(Some(Duration::from_millis(150)))
            .skip_recorded(true)
            .with_title(Some("Jingle"));
        r.write(b"short").unwrap();
        r.on_title("Old - Song");
        r.write(b"already have it").unwrap();
        r.on_title("New - Song");
        r.write(b"long enough").unwrap();
        std::thread::sleep(Duration::from_millis(200));
        r.on_title("Next");
        r.write(b"x").unwrap();
        let files = r.finish().unwrap();
        // the jingle was too short, the old song skipped, "Next" cut short
        assert_eq!(files, vec![dir.join("New - Song.mp3")]);
        assert!(!dir.join("Jingle.mp3").exists());
        assert_eq!(
            fs::read(dir.join("Old - Song.mp3")).unwrap(),
            b"recorded before"
        );
        assert!(!dir.join("Old - Song (2).mp3").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn direct_mp3_gets_id3_tag() {
        let dir = std::env::temp_dir().join(format!("radiopyra-id3-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let mut r = Recorder::new(&dir, "Radio Ż", Some("audio/mpeg"), true)
            .unwrap()
            .with_title(Some("Kapela - Pieśń"));
        r.write(&[0xff, 0xfb, 0x90, 0x00]).unwrap();
        let files = r.finish().unwrap();
        let data = fs::read(&files[0]).unwrap();
        assert!(data.starts_with(b"ID3\x03\x00"));
        let size = data[6..10]
            .iter()
            .fold(0usize, |a, b| (a << 7) | *b as usize);
        assert_eq!(
            &data[10 + size..],
            &[0xff, 0xfb, 0x90, 0x00],
            "audio right after the tag"
        );
        let text: Vec<u8> = "Pieśń"
            .encode_utf16()
            .flat_map(|u| u.to_le_bytes())
            .collect();
        assert!(data.windows(text.len()).any(|w| w == text.as_slice()));
        let album: Vec<u8> = "Radio Ż"
            .encode_utf16()
            .flat_map(|u| u.to_le_bytes())
            .collect();
        assert!(data.windows(album.len()).any(|w| w == album.as_slice()));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn re_encoded_mp3_keeps_every_letter_in_its_tag() {
        let dir = std::env::temp_dir().join(format!("radiopyra-mp3-tag-{}", std::process::id()));
        let mut r = Recorder::new(&dir, "Radio Łódź", None, true)
            .unwrap()
            .with_title(Some("Kapela - Żółć"))
            .transcode_mp3(128);
        r.write_pcm(&[0.1; 48_000], 48_000, 2).unwrap();
        let files = r.finish().unwrap();
        let data = fs::read(&files[0]).unwrap();
        fs::remove_dir_all(&dir).unwrap();
        for text in ["Kapela", "Żółć", "Radio Łódź"] {
            let utf16: Vec<u8> = text.encode_utf16().flat_map(u16::to_le_bytes).collect();
            assert!(data.windows(utf16.len()).any(|w| w == utf16), "{text}");
        }
        assert_eq!(data.windows(3).filter(|w| w == b"ID3").count(), 1);
    }

    #[test]
    fn file_endings() {
        let dir = std::env::temp_dir();
        for (content_type, codec, ending) in [
            (None, Some("mp3float, 44100 Hz"), "mp3"),
            (None, Some("aac (LC), 44100 Hz"), "aac"),
            (
                Some("application/octet-stream"),
                Some("opus, 48000 Hz"),
                "ogg",
            ),
            (Some("audio/mpeg"), Some("aac (HE-AAC), 44100 Hz"), "aac"),
            (Some("audio/ogg"), Some("flac, 44100 Hz"), "ogg"),
            (Some("audio/mpeg"), None, "mp3"),
            (None, None, "bin"),
        ] {
            let r = Recorder::new(&dir, "x", content_type, false)
                .unwrap()
                .of_codec(codec);
            assert_eq!(r.extension, ending, "{content_type:?} {codec:?}");
        }
    }

    #[test]
    fn backlog_keeps_the_current_song() {
        let mut b = Backlog::new(10);
        b.push(b"before any title");
        assert!(b.since_title().is_empty());
        b.on_title("A - One");
        b.push(b"abc");
        b.on_title("A - One"); // the same title again changes nothing
        b.push(b"def");
        assert_eq!(b.since_title(), b"abcdef");
        b.push(b"ghijkl");
        assert_eq!(b.since_title(), b"cdefghijkl", "capped, oldest dropped");
        b.on_title("B - Two");
        assert!(b.since_title().is_empty());
        let mut off = Backlog::new(0);
        off.on_title("X");
        off.push(b"abc");
        assert!(off.since_title().is_empty());
    }

    #[test]
    fn sanitizes_names() {
        assert_eq!(sanitize("AC/DC: Back In Black?"), "AC_DC_ Back In Black_");
        assert_eq!(sanitize("CON"), "_CON");
        assert_eq!(sanitize("  ...  "), "recording");
    }
}
