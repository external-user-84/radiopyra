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
    use windows_sys::Win32::UI::WindowsAndMessaging::EnumThreadWindows;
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

    pub fn apply(dark: bool) {
        let mut windows: Vec<HWND> = Vec::new();
        unsafe {
            EnumThreadWindows(
                GetCurrentThreadId(),
                Some(collect),
                &mut windows as *mut Vec<HWND> as LPARAM,
            );
        }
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
pub use imp::apply;

#[cfg(not(windows))]
pub fn apply(_dark: bool) {}
