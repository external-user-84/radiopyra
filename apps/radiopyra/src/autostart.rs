//! "Uruchom wraz z systemem": start RadioPyra when the user logs in.
//!
//! * Windows: value `RadioPyra` under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`
//! * Linux: `~/.config/autostart/radiopyra.desktop` (XDG autostart)
//! * macOS: `~/Library/LaunchAgents/com.radiopyra.app.plist`
//!
//! The system's own setting is the source of truth, so turning the entry off
//! in Task Manager is reflected in the options window.

use std::path::PathBuf;

fn exe() -> Option<PathBuf> {
    std::env::current_exe().ok()
}

#[cfg(windows)]
mod imp {
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_SZ, RegCloseKey,
        RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
    };

    const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const NAME: &str = "RadioPyra";

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn open(access: u32) -> Option<HKEY> {
        let mut key: HKEY = std::ptr::null_mut();
        let rc =
            unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, wide(KEY).as_ptr(), 0, access, &mut key) };
        (rc == ERROR_SUCCESS).then_some(key)
    }

    pub fn is_enabled() -> bool {
        let Some(key) = open(KEY_QUERY_VALUE) else {
            return false;
        };
        let rc = unsafe {
            RegQueryValueExW(
                key,
                wide(NAME).as_ptr(),
                std::ptr::null(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        unsafe { RegCloseKey(key) };
        rc == ERROR_SUCCESS
    }

    pub fn set(enabled: bool) -> Result<(), String> {
        let key = open(KEY_SET_VALUE).ok_or_else(|| crate::tr!("brak dostępu do rejestru"))?;
        let rc = if enabled {
            let exe = super::exe().ok_or_else(|| crate::tr!("nieznana ścieżka programu"))?;
            let value = wide(&format!("\"{}\"", exe.display()));
            unsafe {
                RegSetValueExW(
                    key,
                    wide(NAME).as_ptr(),
                    0,
                    REG_SZ,
                    value.as_ptr() as *const u8,
                    (value.len() * 2) as u32,
                )
            }
        } else if is_enabled() {
            unsafe { RegDeleteValueW(key, wide(NAME).as_ptr()) }
        } else {
            ERROR_SUCCESS
        };
        unsafe { RegCloseKey(key) };
        if rc == ERROR_SUCCESS {
            Ok(())
        } else {
            Err(crate::tr!("błąd rejestru {rc}", rc = rc))
        }
    }
}

#[cfg(target_os = "linux")]
mod imp {
    fn file() -> Option<std::path::PathBuf> {
        Some(
            dirs::config_dir()?
                .join("autostart")
                .join("radiopyra.desktop"),
        )
    }

    pub fn is_enabled() -> bool {
        file().is_some_and(|f| f.exists())
    }

    pub fn set(enabled: bool) -> Result<(), String> {
        let f = file().ok_or_else(|| crate::tr!("brak katalogu konfiguracji"))?;
        if enabled {
            let exe = super::exe().ok_or_else(|| crate::tr!("nieznana ścieżka programu"))?;
            std::fs::create_dir_all(f.parent().unwrap()).map_err(|e| e.to_string())?;
            let text = format!(
                "[Desktop Entry]\nType=Application\nName=RadioPyra\nExec=\"{}\"\nIcon=radiopyra\nX-GNOME-Autostart-enabled=true\n",
                exe.display()
            );
            std::fs::write(&f, text).map_err(|e| e.to_string())
        } else if f.exists() {
            std::fs::remove_file(&f).map_err(|e| e.to_string())
        } else {
            Ok(())
        }
    }
}

#[cfg(target_os = "macos")]
mod imp {
    fn file() -> Option<std::path::PathBuf> {
        Some(dirs::home_dir()?.join("Library/LaunchAgents/com.radiopyra.app.plist"))
    }

    pub fn is_enabled() -> bool {
        file().is_some_and(|f| f.exists())
    }

    pub fn set(enabled: bool) -> Result<(), String> {
        let f = file().ok_or_else(|| crate::tr!("brak katalogu domowego"))?;
        if enabled {
            let exe = super::exe().ok_or_else(|| crate::tr!("nieznana ścieżka programu"))?;
            std::fs::create_dir_all(f.parent().unwrap()).map_err(|e| e.to_string())?;
            let text = format!(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\"><dict>\n<key>Label</key><string>com.radiopyra.app</string>\n<key>ProgramArguments</key><array><string>{}</string></array>\n<key>RunAtLoad</key><true/>\n</dict></plist>\n",
                exe.display()
            );
            std::fs::write(&f, text).map_err(|e| e.to_string())
        } else if f.exists() {
            std::fs::remove_file(&f).map_err(|e| e.to_string())
        } else {
            Ok(())
        }
    }
}

pub use imp::{is_enabled, set};
