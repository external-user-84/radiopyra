//! The program's identity on Windows (AppUserModelID): without it the
//! system's media panel calls RadioPyra "Unknown application".
//!
//! Programs without an MSIX package name the ID for their process. The
//! media panel takes name and icon from the Start menu shortcut with the
//! same ID, which the installer creates; system notifications read them
//! from `HKCU\Software\Classes\AppUserModelId\<ID>`, written here (the
//! installer removes the key on uninstall). The portable version has no
//! shortcut and leaves no trace in the registry, so there the panel shows
//! "Unknown application".

/// Keep in sync with `AppUserModelID` in `packaging/windows/radiopyra.iss`.
#[cfg_attr(not(windows), allow(dead_code))]
pub const APP_ID: &str = "RadioPyra";

#[cfg(windows)]
pub fn register() {
    use windows_sys::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
    let id = wide(APP_ID);
    unsafe { SetCurrentProcessExplicitAppUserModelID(id.as_ptr()) };
    if !radiopyra_app::paths::is_portable() {
        describe();
    }
}

#[cfg(not(windows))]
pub fn register() {}

#[cfg(windows)]
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Name and icon of the ID, written once (and again if the icon moved).
#[cfg(windows)]
fn describe() {
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ, RegCloseKey,
        RegCreateKeyExW, RegSetValueExW,
    };

    static ICO: &[u8] = include_bytes!("../radiopyra.ico");
    let icon = radiopyra_app::paths::data_dir().join("radiopyra.ico");
    if std::fs::metadata(&icon).map(|m| m.len()).ok() != Some(ICO.len() as u64) {
        let _ = std::fs::create_dir_all(icon.parent().unwrap_or(&icon));
        let _ = std::fs::write(&icon, ICO);
    }

    let subkey = wide(&format!(r"Software\Classes\AppUserModelId\{APP_ID}"));
    let mut key: HKEY = std::ptr::null_mut();
    let rc = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            std::ptr::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            std::ptr::null(),
            &mut key,
            std::ptr::null_mut(),
        )
    };
    if rc != ERROR_SUCCESS {
        return;
    }
    let set = |name: &str, value: &str| {
        let value = wide(value);
        unsafe {
            RegSetValueExW(
                key,
                wide(name).as_ptr(),
                0,
                REG_SZ,
                value.as_ptr() as *const u8,
                (value.len() * 2) as u32,
            )
        };
    };
    set("DisplayName", "RadioPyra");
    set("IconUri", &icon.display().to_string());
    unsafe { RegCloseKey(key) };
}
