//! The system's "now playing" panel and media keys (spec F6.2): Windows
//! media flyout (SMTC), MPRIS on Linux, Now Playing on macOS.
//!
//! While the panel is active the system sends the media keys to it, so the
//! app stops registering them as global hotkeys: RadioPyra then shares the
//! keys with other players the way the system intends, instead of taking
//! them over.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use crossbeam_channel::{Receiver, Sender};
use souvlaki::{MediaControlEvent, MediaControls, MediaMetadata, MediaPlayback, PlatformConfig};

/// What the panel asks the app to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Play,
    Pause,
    Toggle,
    Stop,
    Next,
    Prev,
    Raise,
}

/// What the panel shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NowPlaying {
    pub playing: bool,
    pub station: String,
    /// The stream title, usually "Artist - Song"; empty between songs.
    pub track: String,
    pub cover: Option<PathBuf>,
}

struct Panel {
    controls: MediaControls,
    shown: Option<NowPlaying>,
}

#[derive(Default)]
struct State {
    wanted: bool,
    /// The system has no panel or refused (do not retry until re-enabled).
    failed: bool,
    panel: Option<Panel>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

fn channel() -> &'static (Sender<Command>, Receiver<Command>) {
    static CHANNEL: std::sync::OnceLock<(Sender<Command>, Receiver<Command>)> =
        std::sync::OnceLock::new();
    CHANNEL.get_or_init(crossbeam_channel::unbounded)
}

/// Turn the panel on or off (setting "media keys"); it is attached by
/// [`tick`] once the window exists.
pub fn set_wanted(wanted: bool) {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        if s.wanted == wanted {
            return;
        }
        s.wanted = wanted;
        s.failed = false;
        if !wanted {
            s.panel = None; // dropping detaches it
        }
    });
}

/// Whether the panel is up (and so receives the media keys).
pub fn active() -> bool {
    STATE.with(|s| s.borrow().panel.is_some())
}

/// Attach the panel when it is wanted and the window is there. Returns
/// `true` when it just appeared, so the caller can release the media keys.
pub fn tick(window: &slint::Window) -> bool {
    let attach = STATE.with(|s| {
        let s = s.borrow();
        s.wanted && !s.failed && s.panel.is_none()
    });
    if !attach {
        return false;
    }
    let Some(hwnd) = native_window(window) else {
        return false; // not created yet: try again on the next tick
    };
    let config = PlatformConfig {
        display_name: "RadioPyra",
        dbus_name: "radiopyra",
        hwnd,
    };
    let panel = MediaControls::new(config).and_then(|mut controls| {
        let tx = channel().0.clone();
        controls.attach(move |event| {
            let command = match event {
                MediaControlEvent::Play => Command::Play,
                MediaControlEvent::Pause => Command::Pause,
                MediaControlEvent::Toggle => Command::Toggle,
                MediaControlEvent::Stop => Command::Stop,
                MediaControlEvent::Next => Command::Next,
                MediaControlEvent::Previous => Command::Prev,
                MediaControlEvent::Raise => Command::Raise,
                _ => return, // seeking means nothing for a live stream
            };
            let _ = tx.send(command);
        })?;
        Ok(controls)
    });
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        match panel {
            Ok(controls) => {
                s.panel = Some(Panel {
                    controls,
                    shown: None,
                });
                true
            }
            Err(e) => {
                radiopyra_app::log::error(&format!("media panel unavailable: {e:?}"));
                s.failed = true;
                false
            }
        }
    })
}

/// Commands from the panel since the last call.
pub fn poll() -> Vec<Command> {
    channel().1.try_iter().collect()
}

/// Show `now` in the panel (only what changed is sent to the system).
pub fn update(now: &NowPlaying) {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let Some(panel) = s.panel.as_mut() else {
            return;
        };
        let shown = panel.shown.as_ref();
        if shown == Some(now) {
            return;
        }
        let metadata_changed = shown.is_none_or(|old| {
            old.station != now.station || old.track != now.track || old.cover != now.cover
        });
        if metadata_changed {
            let (title, artist, album) = describe(&now.station, &now.track);
            let cover = now.cover.clone().or_else(default_cover);
            let cover_url = cover.as_deref().map(file_url);
            let _ = panel.controls.set_metadata(MediaMetadata {
                title: Some(&title),
                // always set: Windows keeps the previous value otherwise
                artist: Some(&artist),
                album: Some(&album),
                cover_url: cover_url.as_deref(),
                duration: None,
            });
        }
        let playback = if now.playing {
            MediaPlayback::Playing { progress: None }
        } else if now.station.is_empty() {
            MediaPlayback::Stopped
        } else {
            // a chosen station that is not playing: the panel offers Play
            MediaPlayback::Paused { progress: None }
        };
        let _ = panel.controls.set_playback(playback);
        panel.shown = Some(now.clone());
    });
}

/// (title, artist, album) for the panel: "Artist - Song" becomes the song
/// by the artist with the station as album; anything else is shown under
/// the station's name.
fn describe(station: &str, track: &str) -> (String, String, String) {
    let track = track.trim();
    if track.is_empty() {
        return (station.to_string(), String::new(), String::new());
    }
    match track.split_once(" - ") {
        Some((artist, song)) if !artist.trim().is_empty() && !song.trim().is_empty() => (
            song.trim().to_string(),
            artist.trim().to_string(),
            station.to_string(),
        ),
        _ => (track.to_string(), station.to_string(), String::new()),
    }
}

/// The pyra, shown while a song has no cover.
fn default_cover() -> Option<PathBuf> {
    static PNG: &[u8] = include_bytes!("../ui/now-playing.png");
    let path = radiopyra_app::paths::data_dir()
        .join("covers")
        .join("now-playing.png");
    let current = std::fs::metadata(&path).map(|m| m.len()).ok();
    if current != Some(PNG.len() as u64) {
        std::fs::create_dir_all(path.parent()?).ok()?;
        std::fs::write(&path, PNG).ok()?;
    }
    Some(path)
}

fn file_url(path: &Path) -> String {
    // Windows wants "file://C:\…" (souvlaki strips the prefix and opens the
    // path), MPRIS and macOS a regular "file:///home/…" URL
    format!("file://{}", path.display())
}

#[cfg(windows)]
fn native_window(window: &slint::Window) -> Option<Option<*mut std::ffi::c_void>> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let handle = window.window_handle();
    let handle = handle.window_handle().ok()?;
    match handle.as_raw() {
        RawWindowHandle::Win32(h) => Some(Some(h.hwnd.get() as *mut std::ffi::c_void)),
        _ => None,
    }
}

#[cfg(not(windows))]
fn native_window(_window: &slint::Window) -> Option<Option<*mut std::ffi::c_void>> {
    Some(None)
}

#[cfg(test)]
mod tests {
    use super::describe;

    #[test]
    fn panel_text() {
        assert_eq!(
            describe("RMF FM", "Dawid Podsiadło - Małomiasteczkowy"),
            (
                "Małomiasteczkowy".into(),
                "Dawid Podsiadło".into(),
                "RMF FM".into()
            )
        );
        assert_eq!(
            describe("RMF FM", ""),
            ("RMF FM".into(), String::new(), String::new())
        );
        assert_eq!(
            describe("Radio 357", "Serwis informacyjny"),
            (
                "Serwis informacyjny".into(),
                "Radio 357".into(),
                String::new()
            )
        );
    }
}
