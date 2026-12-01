//! Multimedia keys and global keyboard shortcuts (work while the window is
//! hidden or another program has focus).
//!
//! * Media keys (Play/Pause, Stop, Next, Previous) – on by default.
//! * RadioSure-style shortcuts, off by default (they could clash with other
//!   programs): Shift+Alt+P play/stop, M mute, R record, N next, B previous,
//!   H show/hide, Shift+Alt+Num+ / Num− volume.

use std::collections::HashMap;

use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    TogglePlay,
    Stop,
    Mute,
    Record,
    Next,
    Prev,
    ShowHide,
    VolumeUp,
    VolumeDown,
}

pub struct Hotkeys {
    manager: GlobalHotKeyManager,
    active: HashMap<u32, (HotKey, Action)>,
}

const MEDIA: [(Code, Action); 4] = [
    (Code::MediaPlayPause, Action::TogglePlay),
    (Code::MediaStop, Action::Stop),
    (Code::MediaTrackNext, Action::Next),
    (Code::MediaTrackPrevious, Action::Prev),
];

const GLOBAL: [(Code, Action); 8] = [
    (Code::KeyP, Action::TogglePlay),
    (Code::KeyM, Action::Mute),
    (Code::KeyR, Action::Record),
    (Code::KeyN, Action::Next),
    (Code::KeyB, Action::Prev),
    (Code::KeyH, Action::ShowHide),
    (Code::NumpadAdd, Action::VolumeUp),
    (Code::NumpadSubtract, Action::VolumeDown),
];

impl Hotkeys {
    /// `None` where global shortcuts are unavailable (e.g. Wayland).
    pub fn new() -> Option<Self> {
        let manager = GlobalHotKeyManager::new().ok()?;
        Some(Self {
            manager,
            active: HashMap::new(),
        })
    }

    /// Register the chosen sets; returns how many keys could not be taken
    /// (already used by another program).
    pub fn configure(&mut self, media: bool, global: bool) -> usize {
        for (key, _) in self.active.values() {
            let _ = self.manager.unregister(*key);
        }
        self.active.clear();
        let mut wanted: Vec<(HotKey, Action)> = Vec::new();
        if media {
            wanted.extend(MEDIA.iter().map(|(c, a)| (HotKey::new(None, *c), *a)));
        }
        if global {
            let mods = Modifiers::SHIFT | Modifiers::ALT;
            wanted.extend(
                GLOBAL
                    .iter()
                    .map(|(c, a)| (HotKey::new(Some(mods), *c), *a)),
            );
        }
        let mut failed = 0;
        for (key, action) in wanted {
            if self.manager.register(key).is_ok() {
                self.active.insert(key.id(), (key, action));
            } else {
                failed += 1;
            }
        }
        failed
    }

    /// Actions pressed since the last call.
    pub fn poll(&self) -> Vec<Action> {
        let mut out = Vec::new();
        while let Ok(ev) = GlobalHotKeyEvent::receiver().try_recv() {
            if ev.state == HotKeyState::Pressed
                && let Some((_, action)) = self.active.get(&ev.id)
            {
                out.push(*action);
            }
        }
        out
    }
}
