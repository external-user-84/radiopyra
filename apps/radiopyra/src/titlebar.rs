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

/// Keep Slint timers (spectrum, play time) running while a native popup menu
/// is open. Windows shows such menus in its own modal message loop, which
/// does not run the event loop's timers, but it does dispatch WM_TIMER – so a
/// thread timer drives Slint's timers from there.
#[cfg(windows)]
pub fn start_modal_timer_pump() {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::SetTimer;

    unsafe extern "system" fn tick(_: HWND, _: u32, _: usize, _: u32) {
        slint::platform::update_timers_and_animations();
    }
    unsafe {
        SetTimer(std::ptr::null_mut(), 0, 40, Some(tick));
    }
}

#[cfg(not(windows))]
pub fn start_modal_timer_pump() {}

/// Run `f` from the Windows message loop instead of inside the current UI
/// event. Native popup menus shown this way run their modal loop outside
/// winit's event handler, so the window keeps repainting (spectrum, time)
/// while the menu is open.
#[cfg(windows)]
pub fn run_outside_event(f: impl FnOnce() + 'static) {
    use std::cell::RefCell;
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};

    thread_local! {
        static PENDING: RefCell<Vec<(usize, Box<dyn FnOnce()>)>> = const { RefCell::new(Vec::new()) };
    }
    unsafe extern "system" fn fire(_: HWND, _: u32, id: usize, _: u32) {
        unsafe { KillTimer(std::ptr::null_mut(), id) };
        let job = PENDING.with(|p| {
            let mut p = p.borrow_mut();
            p.iter().position(|(i, _)| *i == id).map(|at| p.remove(at).1)
        });
        if let Some(job) = job {
            job();
        }
    }
    let id = unsafe { SetTimer(std::ptr::null_mut(), 0, 0, Some(fire)) };
    if id == 0 {
        f();
    } else {
        PENDING.with(|p| p.borrow_mut().push((id, Box::new(f))));
    }
}

#[cfg(not(windows))]
pub fn run_outside_event(f: impl FnOnce() + 'static) {
    f();
}
