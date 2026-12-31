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

    pub fn thread_windows() -> Vec<HWND> {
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

/// Restore this window and bring it in front of other programs.
#[cfg(windows)]
pub fn to_front(window: &slint::Window) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SW_RESTORE, SetForegroundWindow, ShowWindow,
    };
    window.set_minimized(false);
    if let Some(hwnd) = hwnd_of(window) {
        unsafe {
            ShowWindow(hwnd, SW_RESTORE);
            SetForegroundWindow(hwnd);
        }
    }
}

#[cfg(not(windows))]
pub fn to_front(window: &slint::Window) {
    window.set_minimized(false);
    let _ = window.show();
}

#[cfg(windows)]
fn hwnd_of(window: &slint::Window) -> Option<windows_sys::Win32::Foundation::HWND> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match window.window_handle().window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get() as _),
        _ => None,
    }
}

/// What a notification is about, and so what a click on it opens.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Notice {
    /// A newer version of the program.
    Update,
    /// A song, or that the program was updated.
    Other,
}

/// Slint's hidden window that owns the tray icon.
#[cfg(windows)]
fn tray_window() -> Option<windows_sys::Win32::Foundation::HWND> {
    use windows_sys::Win32::UI::WindowsAndMessaging::GetClassNameW;
    imp::thread_windows().into_iter().find(|&h| {
        let mut buf = [0u16; 64];
        let n = unsafe { GetClassNameW(h, buf.as_mut_ptr(), buf.len() as i32) };
        String::from_utf16_lossy(&buf[..n.max(0) as usize]) == "SlintSystemTrayWindow"
    })
}

#[cfg(windows)]
type NoticeHandler = std::rc::Rc<dyn Fn(Notice)>;

#[cfg(windows)]
thread_local! {
    /// What the notification on the screen is about.
    static SHOWN: std::cell::Cell<Notice> = const { std::cell::Cell::new(Notice::Other) };
    static CLICKED: std::cell::RefCell<Option<NoticeHandler>> =
        const { std::cell::RefCell::new(None) };
}

/// Call `clicked` when the user clicks a notification from `tray_notify`.
#[cfg(windows)]
pub fn on_notice_click(clicked: impl Fn(Notice) + 'static) {
    CLICKED.with(|c| *c.borrow_mut() = Some(std::rc::Rc::new(clicked)));
}

/// Windows tells the tray icon's window about a click on a notification, and
/// Slint only looks for clicks on the icon there, so our procedure gets the
/// messages first. (Slint creates that window once the event loop runs.)
#[cfg(windows)]
fn watch_notices(tray: windows_sys::Win32::Foundation::HWND) {
    use std::cell::Cell;
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::UI::Shell::NIN_BALLOONUSERCLICK;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CallWindowProcW, GWLP_WNDPROC, SetWindowLongPtrW, WM_APP, WNDPROC,
    };

    /// `WM_TRAYICON` in Slint's items/system_tray/windows.rs
    const FROM_TRAY_ICON: u32 = WM_APP + 1;
    thread_local! {
        /// The window with our procedure, and the procedure it had.
        static WATCHED: Cell<(isize, WNDPROC)> = const { Cell::new((0, None)) };
    }
    unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        if msg == FROM_TRAY_ICON && (lp as u32 & 0xffff) == NIN_BALLOONUSERCLICK {
            if let Some(clicked) = CLICKED.with(|c| c.borrow().clone()) {
                clicked(SHOWN.get());
            }
            return 0;
        }
        unsafe { CallWindowProcW(WATCHED.get().1, hwnd, msg, wp, lp) }
    }

    if WATCHED.get().0 == tray as isize {
        return;
    }
    let ours: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT = proc;
    let old = unsafe { SetWindowLongPtrW(tray, GWLP_WNDPROC, ours as usize as isize) };
    WATCHED.set((tray as isize, unsafe {
        std::mem::transmute::<isize, WNDPROC>(old)
    }));
}

#[cfg(not(windows))]
pub fn on_notice_click(_clicked: impl Fn(Notice) + 'static) {}

/// Show a notification (a toast on Windows 10/11) from the tray icon:
/// station name as the title, song as the text. Silent, and kept back by
/// Windows during focus assist / quiet hours.
#[cfg(windows)]
pub fn tray_notify(title: &str, text: &str, about: Notice) {
    use windows_sys::Win32::UI::Shell::{
        NIF_INFO, NIIF_NONE, NIIF_NOSOUND, NIIF_RESPECT_QUIET_TIME, NIM_MODIFY, NOTIFYICONDATAW,
        Shell_NotifyIconW,
    };

    let Some(tray) = tray_window() else { return };
    watch_notices(tray);
    SHOWN.set(about);
    fn copy(dst: &mut [u16], s: &str) {
        let w: Vec<u16> = s.encode_utf16().take(dst.len() - 1).collect();
        dst[..w.len()].copy_from_slice(&w);
    }
    let mut data: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    data.hWnd = tray;
    data.uID = 1; // Slint's tray icon id
    data.uFlags = NIF_INFO;
    data.dwInfoFlags = NIIF_NONE | NIIF_NOSOUND | NIIF_RESPECT_QUIET_TIME;
    copy(&mut data.szInfoTitle, title);
    copy(&mut data.szInfo, text);
    unsafe { Shell_NotifyIconW(NIM_MODIFY, &data) };
}

/// Linux: a notification through the desktop's notification service
/// (`org.freedesktop.Notifications` on the session bus). Each one replaces
/// the previous, so song changes do not pile up.
#[cfg(target_os = "linux")]
pub fn tray_notify(title: &str, text: &str, _about: Notice) {
    use std::sync::atomic::{AtomicU32, Ordering};
    static LAST: AtomicU32 = AtomicU32::new(0);
    // the text (not the title) may hold markup such as links there: song
    // titles and translations are only text
    let text = text
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let title = title.to_string();
    // D-Bus calls block: off the UI thread
    std::thread::spawn(move || {
        let Ok(conn) = zbus::blocking::Connection::session() else {
            return;
        };
        let hints: std::collections::HashMap<&str, zbus::zvariant::Value<'_>> =
            std::collections::HashMap::new();
        let reply = conn.call_method(
            Some("org.freedesktop.Notifications"),
            "/org/freedesktop/Notifications",
            Some("org.freedesktop.Notifications"),
            "Notify",
            &(
                "RadioPyra",
                LAST.load(Ordering::Relaxed),
                "radiopyra",
                title.as_str(),
                text.as_str(),
                Vec::<&str>::new(),
                hints,
                6000i32,
            ),
        );
        match reply.and_then(|m| m.body().deserialize::<u32>()) {
            Ok(id) => LAST.store(id, Ordering::Relaxed),
            Err(e) => radiopyra_app::log::error(&format!("notification: {e}")),
        }
    });
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn tray_notify(_title: &str, _text: &str, _about: Notice) {}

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
/// The job runs `ms` milliseconds later (lets the window paint a frame
/// first).
#[cfg(windows)]
pub fn run_outside_event_after(ms: u32, f: impl FnOnce() + 'static) {
    use std::cell::RefCell;
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};

    type Job = (usize, Box<dyn FnOnce()>);
    thread_local! {
        static PENDING: RefCell<Vec<Job>> = const { RefCell::new(Vec::new()) };
    }
    unsafe extern "system" fn fire(_: HWND, _: u32, id: usize, _: u32) {
        unsafe { KillTimer(std::ptr::null_mut(), id) };
        let job = PENDING.with(|p| {
            let mut p = p.borrow_mut();
            p.iter()
                .position(|(i, _)| *i == id)
                .map(|at| p.remove(at).1)
        });
        if let Some(job) = job {
            job();
        }
    }
    let id = unsafe { SetTimer(std::ptr::null_mut(), 0, ms, Some(fire)) };
    if id == 0 {
        f();
    } else {
        PENDING.with(|p| p.borrow_mut().push((id, Box::new(f))));
    }
}

#[cfg(not(windows))]
pub fn run_outside_event_after(_ms: u32, f: impl FnOnce() + 'static) {
    slint::Timer::single_shot(std::time::Duration::from_millis(_ms as u64), f);
}

/// Take over right clicks on the main window: `on_right` gets the click
/// position (physical pixels) instead of Slint, so the app can show the menu
/// outside winit's event handler (and paint a frame first).
/// Returns `false` while the native window does not exist yet.
#[cfg(windows)]
pub fn hook_right_click(window: &slint::Window, on_right: std::rc::Rc<dyn Fn(f32, f32)>) -> bool {
    use std::cell::RefCell;
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CallWindowProcW, GWLP_WNDPROC, SetWindowLongPtrW, WM_RBUTTONDOWN, WM_RBUTTONUP, WNDPROC,
    };

    type Handler = std::rc::Rc<dyn Fn(f32, f32)>;
    thread_local! {
        static OLD: RefCell<WNDPROC> = const { RefCell::new(None) };
        static HANDLER: RefCell<Option<Handler>> = const { RefCell::new(None) };
    }
    unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
        match msg {
            WM_RBUTTONDOWN => {
                let x = (lp & 0xffff) as i16 as f32;
                let y = ((lp >> 16) & 0xffff) as i16 as f32;
                if let Some(h) = HANDLER.with(|h| h.borrow().clone()) {
                    h(x, y);
                }
                0
            }
            WM_RBUTTONUP => 0,
            _ => {
                let old = OLD.with(|o| *o.borrow());
                unsafe { CallWindowProcW(old, hwnd, msg, wp, lp) }
            }
        }
    }

    let Some(hwnd) = hwnd_of(window) else {
        return false;
    };
    if OLD.with(|o| o.borrow().is_some()) {
        return true;
    }
    HANDLER.with(|h| *h.borrow_mut() = Some(on_right));
    let old = unsafe {
        SetWindowLongPtrW(hwnd, GWLP_WNDPROC, {
            let f: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT = proc;
            f as usize as isize
        })
    };
    OLD.with(|o| *o.borrow_mut() = unsafe { std::mem::transmute::<isize, WNDPROC>(old) });
    true
}

#[cfg(not(windows))]
pub fn hook_right_click(_window: &slint::Window, _on_right: std::rc::Rc<dyn Fn(f32, f32)>) -> bool {
    true
}
