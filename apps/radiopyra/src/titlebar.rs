//! Dark window title bar on Windows 10/11 (DWM), following the app theme.
//!
//! Slint draws the window contents but the title bar belongs to the system,
//! so it stays light unless we ask DWM for the dark variant. All top-level
//! windows of the UI thread (main window and dialogs) are updated.

#[cfg(windows)]
mod imp {
    use std::cell::RefCell;
    use std::collections::HashMap;

    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::Graphics::Dwm::{DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute};
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumThreadWindows, GetWindowTextW, SW_RESTORE, SetForegroundWindow, ShowWindow,
    };
    use windows_sys::core::BOOL;

    thread_local! {
        /// Windows already set, with the value they have.
        static APPLIED: RefCell<HashMap<isize, bool>> = RefCell::new(HashMap::new());
    }

    unsafe extern "system" fn collect(hwnd: HWND, list: LPARAM) -> BOOL {
        let list = unsafe { &mut *(list as *mut Vec<HWND>) };
        list.push(hwnd);
        1
    }

    fn thread_windows() -> Vec<HWND> {
        let mut windows: Vec<HWND> = Vec::new();
        unsafe {
            EnumThreadWindows(
                GetCurrentThreadId(),
                Some(collect),
                &mut windows as *mut Vec<HWND> as LPARAM,
            );
        }
        windows
    }

    /// Restore and focus our window with this title.
    pub fn bring_to_front(title: &str) {
        for hwnd in thread_windows() {
            let mut buf = [0u16; 512];
            let n = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
            if n > 0 && String::from_utf16_lossy(&buf[..n as usize]) == title {
                unsafe {
                    ShowWindow(hwnd, SW_RESTORE);
                    SetForegroundWindow(hwnd);
                }
                return;
            }
        }
    }

    pub fn apply(dark: bool) {
        let windows = thread_windows();
        APPLIED.with(|applied| {
            let mut applied = applied.borrow_mut();
            for hwnd in windows {
                let key = hwnd as isize;
                if applied.get(&key) == Some(&dark) {
                    continue;
                }
                let value: BOOL = dark.into();
                unsafe {
                    DwmSetWindowAttribute(
                        hwnd,
                        DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
                        &value as *const BOOL as *const _,
                        size_of::<BOOL>() as u32,
                    );
                }
                applied.insert(key, dark);
            }
        });
    }
}

#[cfg(windows)]
pub use imp::{apply, bring_to_front};

#[cfg(not(windows))]
pub fn apply(_dark: bool) {}

#[cfg(not(windows))]
pub fn bring_to_front(_title: &str) {}

/// `true` while the Windows session is locked (the input desktop is then
/// the secure desktop, which a normal program cannot open).
#[cfg(windows)]
pub fn session_locked() -> bool {
    use windows_sys::Win32::System::StationsAndDesktops::{
        CloseDesktop, DESKTOP_SWITCHDESKTOP, OpenInputDesktop,
    };
    let desk = unsafe { OpenInputDesktop(0, 0, DESKTOP_SWITCHDESKTOP) };
    if desk.is_null() {
        return true;
    }
    unsafe { CloseDesktop(desk) };
    false
}

#[cfg(not(windows))]
pub fn session_locked() -> bool {
    false
}

/// Whether a screen point lies on one of the connected monitors, so a saved
/// window position from a since-removed second screen is not restored
/// off-screen.
#[cfg(windows)]
pub fn point_on_screen(x: i32, y: i32) -> bool {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONULL, MonitorFromPoint};
    !unsafe { MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONULL) }.is_null()
}

#[cfg(not(windows))]
pub fn point_on_screen(x: i32, y: i32) -> bool {
    (-50..8000).contains(&x) && (0..5000).contains(&y)
}
