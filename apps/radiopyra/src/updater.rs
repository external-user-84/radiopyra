//! The window for a newer version of the program, and the one-click update
//! on Windows (spec F9.3).
//!
//! The installer is downloaded, compared with the signed announcement
//! (`radiopyra_app::app_update`) and started. It then asks this program to
//! quit (`--quit`, see `PrepareToInstall` in radiopyra.iss), replaces the
//! files and starts the new version. So if the installation does not begin,
//! for example because administrator rights are refused, RadioPyra simply
//! keeps running.
//!
//! Portable copies, Linux and macOS get the link to the download page.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use radiopyra_app::app_update::{self, Release};
use radiopyra_app::lang::Language;
use radiopyra_engine::cancel::Cancel;
use slint::{ComponentHandle, Weak};

use crate::{MainWindow, STATE, UpdateDialog, i18n};

thread_local! {
    static DLG: RefCell<Option<UpdateDialog>> = const { RefCell::new(None) };
}

pub fn sync_theme() {
    DLG.with_borrow(|d| d.as_ref().map(|d| crate::dialogs::dress!(d)));
}

/// How this copy was installed.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Install {
    #[cfg_attr(not(windows), allow(dead_code))]
    /// By the Windows installer, for this user or for everybody.
    Setup { all_users: bool },
    /// Unpacked from an archive, an AppImage, a disk image…
    Other,
}

fn install_kind() -> Install {
    #[cfg(windows)]
    {
        let exe = std::env::current_exe().unwrap_or_default();
        // the uninstaller sits next to an installed copy
        let installed = exe.with_file_name("unins000.exe").is_file();
        if installed && !radiopyra_app::paths::is_portable() {
            let all_users = exe
                .parent()
                .is_some_and(|dir| machine_install_dir().is_some_and(|m| same_dir(dir, &m)));
            return Install::Setup { all_users };
        }
    }
    Install::Other
}

#[cfg(windows)]
fn same_dir(a: &std::path::Path, b: &str) -> bool {
    let norm = |s: &str| s.trim_end_matches(['\\', '/']).to_lowercase();
    norm(&a.to_string_lossy()) == norm(b)
}

/// Folder of an installation for all users, from the uninstaller's entry.
#[cfg(windows)]
fn machine_install_dir() -> Option<String> {
    use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    // AppId of radiopyra.iss + "_is1"
    let key = wide(
        r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{B4B9796C-98CF-4E16-8E51-2C0171FFCD58}_is1",
    );
    let name = wide("InstallLocation");
    let mut buf = [0u16; 1024];
    let mut len = size_of_val(&buf) as u32;
    let ok = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buf.as_mut_ptr().cast(),
            &mut len,
        )
    } == 0;
    ok.then(|| {
        let end = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
        String::from_utf16_lossy(&buf[..end])
    })
}

/// Show the window for `release` (or bring it to the front).
pub fn open(main: Weak<MainWindow>, release: Release) {
    if let Some(d) = DLG.with(|d| d.borrow().as_ref().map(|d| d.as_weak()))
        && let Some(d) = d.upgrade()
        && d.window().is_visible()
    {
        crate::titlebar::to_front(d.window());
        return;
    }
    let Ok(dlg) = UpdateDialog::new() else { return };
    crate::dialogs::dress!(dlg);
    dlg.set_version(release.version.as_str().into());
    dlg.set_current(app_update::app_version().into());
    dlg.set_date(release.date.as_str().into());
    dlg.set_notes(
        release
            .notes_for(i18n::language().code)
            .unwrap_or_default()
            .into(),
    );
    let kind = install_kind();
    let can_install = matches!(kind, Install::Setup { .. }) && release.windows.is_some();
    dlg.set_can_install(can_install);
    dlg.set_hint(
        if can_install {
            crate::tr!(
                "RadioPyra pobierze instalator, sprawdzi, czy jest prawdziwy, i uruchomi się ponownie w nowej wersji. Ulubione i ustawienia zostają."
            )
        } else {
            crate::tr!(
                "Ta kopia nie pochodzi z instalatora, więc pobierz nową wersję ze strony. Ulubione i ustawienia zostają."
            )
        }
        .into(),
    );
    let cancel: Rc<RefCell<Arc<Cancel>>> = Rc::new(RefCell::new(Cancel::new()));
    dlg.on_open_page({
        let page = release.page.clone();
        move || {
            let page = i18n::language().download_page(&page);
            if page.starts_with("https://") {
                let _ = open::that_detached(&page);
            }
        }
    });
    let close = {
        let dw = dlg.as_weak();
        let cancel = cancel.clone();
        move || {
            cancel.borrow().cancel();
            if let Some(d) = dw.upgrade() {
                if d.get_stage() == 1 {
                    // first "Anuluj" stops the download, the window stays
                    d.set_stage(0);
                    d.set_status("".into());
                } else {
                    let _ = d.hide();
                }
            }
        }
    };
    dlg.on_later(close.clone());
    dlg.window().on_close_requested(move || {
        close();
        slint::CloseRequestResponse::HideWindow
    });
    dlg.on_install({
        let dw = dlg.as_weak();
        move || {
            let Some(d) = dw.upgrade() else { return };
            let fresh = Cancel::new();
            *cancel.borrow_mut() = fresh.clone();
            d.set_failed(false);
            d.set_progress(0.0);
            d.set_stage(1);
            d.set_status(crate::tr!("Pobieranie instalatora…").into());
            download(dw.clone(), main.clone(), release.clone(), kind, fresh);
        }
    });
    let _ = dlg.show();
    // also when a click on the notification opens it behind other programs
    let dw = dlg.as_weak();
    slint::Timer::single_shot(Duration::from_millis(50), move || {
        if let Some(d) = dw.upgrade() {
            crate::titlebar::to_front(d.window());
        }
    });
    DLG.with(|d| *d.borrow_mut() = Some(dlg));
}

/// Developer aid (`--open update-example`): the window with an invented
/// version, which cannot be installed.
#[cfg(debug_assertions)]
pub fn open_example(main: Weak<MainWindow>) {
    open(main, example());
}

/// `--open update-notice`: its button and notification, once the tray icon
/// is there.
#[cfg(debug_assertions)]
pub fn announce_example(main: Weak<MainWindow>) {
    slint::Timer::single_shot(Duration::from_secs(2), move || {
        if let Some(ui) = main.upgrade() {
            crate::announce_release(&ui, example());
        }
    });
}

#[cfg(debug_assertions)]
fn example() -> Release {
    let example = serde_json::json!({
        "version": "9.9.9", "date": "2030-01-01", "page": "https://radiopyra.com/pobierz",
        "notes": { "pl": "- Przykład", "en": "- Example" },
    });
    serde_json::from_value(example).expect("the example is a release")
}

fn download(
    dlg: Weak<UpdateDialog>,
    main: Weak<MainWindow>,
    release: Release,
    kind: Install,
    cancel: Arc<Cancel>,
) {
    std::thread::spawn(move || {
        let total = release.windows.as_ref().map_or(1, |d| d.size.max(1));
        let mut shown = 0;
        let bar = dlg.clone();
        let result = app_update::download(&release, &app_update::download_dir(), &cancel, |n| {
            // whole percents only, not every block
            let percent = n * 100 / total;
            if percent != shown {
                shown = percent;
                let _ = bar.upgrade_in_event_loop(move |d| {
                    d.set_progress(percent.min(100) as f32 / 100.0)
                });
            }
        });
        if cancel.is_cancelled() {
            return;
        }
        let _ = dlg.upgrade_in_event_loop(move |d| match result {
            Ok(file) => start_installer(&d, main, &release, kind, file),
            Err(e) => {
                radiopyra_app::log::error(&format!("program update: {e}"));
                let text = match e {
                    app_update::CheckError::Mismatch => broken_file(),
                    e => crate::tr!("Nie udało się pobrać aktualizacji: {e}", e = e),
                };
                fail(&d, text);
            }
        });
    });
}

fn broken_file() -> String {
    crate::tr!(
        "Pobrany plik nie jest zapowiedzianym instalatorem, więc nie został uruchomiony. Spróbuj później albo pobierz go ze strony."
    )
}

fn fail(d: &UpdateDialog, message: String) {
    d.set_stage(0);
    d.set_failed(true);
    d.set_status(message.into());
}

fn start_installer(
    d: &UpdateDialog,
    main: Weak<MainWindow>,
    release: &Release,
    kind: Install,
    file: PathBuf,
) {
    // compared once more right before it runs
    let genuine = release
        .windows
        .as_ref()
        .is_some_and(|w| app_update::matches(&file, w));
    if !genuine {
        let _ = std::fs::remove_file(&file);
        return fail(d, broken_file());
    }
    let started = std::process::Command::new(&file)
        .args(installer_arguments(kind, i18n::language()))
        .spawn();
    let mut child = match started {
        Ok(c) => c,
        Err(e) => {
            radiopyra_app::log::error(&format!("program update: {e}"));
            return fail(
                d,
                crate::tr!("Nie udało się uruchomić instalatora: {e}", e = e),
            );
        }
    };
    d.set_stage(2);
    d.set_status(crate::tr!("Instalowanie… RadioPyra zaraz uruchomi się ponownie.").into());
    let listens = STATE.with(|s| {
        let s = s.borrow();
        let Some(p) = &s.piwnica else { return true };
        // play on in the new version if something plays now
        let playing = if s.player.is_some() { "1" } else { "0" };
        let _ = p.set("resume_after_update", playing);
        p.get_bool("single_instance", true)
    });
    if !listens {
        // nobody would hear the installer's --quit
        if let Some(ui) = main.upgrade() {
            ui.invoke_quit();
        }
        return;
    }
    // normally the installer has ended this program before it ends itself
    let dw = d.as_weak();
    let timer = Rc::new(slint::Timer::default());
    let own = timer.clone();
    timer.start(
        slint::TimerMode::Repeated,
        Duration::from_millis(500),
        move || {
            if matches!(child.try_wait(), Ok(None)) {
                return;
            }
            own.stop();
            if let Some(d) = dw.upgrade() {
                fail(
                    &d,
                    crate::tr!("Instalacja nie doszła do skutku. Masz nadal dotychczasową wersję."),
                );
            }
        },
    );
}

/// The installer has the same languages under the same codes. `language` is
/// always one of the built-in ones, also when the user's own file is in use,
/// so nothing from such a file (not even its name) gets here.
fn installer_arguments(kind: Install, language: &'static Language) -> Vec<String> {
    let mode = if kind == (Install::Setup { all_users: true }) {
        "/ALLUSERS"
    } else {
        "/CURRENTUSER"
    };
    let mut arguments: Vec<String> = [
        "/SILENT",
        "/SUPPRESSMSGBOXES",
        "/NORESTART",
        "/CLOSEAPPLICATIONS",
        "/UPDATE=1",
        mode,
    ]
    .map(String::from)
    .into();
    arguments.push(format!("/LANG={}", language.code));
    arguments
}

/// At start: `Some(version)` when this is the first start of a newer
/// version than last time. Also removes installers no longer needed.
pub fn just_updated(p: &radiopyra_app::piwnica::Piwnica) -> Option<String> {
    let now = app_update::app_version();
    let last = p.get("last_version").unwrap_or_default();
    if last == now {
        return None;
    }
    let _ = p.set("last_version", &now);
    std::thread::spawn(app_update::clean_downloads);
    (!last.is_empty() && app_update::is_newer(&now, &last)).then_some(now)
}

/// Look for a newer version now ("O programie"); `done` gets the text to
/// show, and the window opens when there is one.
pub fn check_now(main: Weak<MainWindow>, done: impl FnOnce(String) + Send + 'static) {
    std::thread::spawn(move || {
        let found = app_update::check();
        let _ = main.clone().upgrade_in_event_loop(move |ui| match found {
            Ok(Some(release)) => {
                done(crate::tr!(
                    "Jest nowa wersja: {v}",
                    v = release.version.as_str()
                ));
                crate::announce_release(&ui, release.clone());
                open(main, release);
            }
            Ok(None) => done(crate::tr!("Masz najnowszą wersję.")),
            Err(e) => {
                radiopyra_app::log::error(&format!("program update check: {e}"));
                done(crate::tr!("Nie udało się sprawdzić, spróbuj później."));
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use radiopyra_app::{lang, own_translations::Folder};

    use super::*;

    #[test]
    fn installer_in_the_language_of_the_program() {
        let arguments = |l| installer_arguments(Install::Setup { all_users: false }, l);
        let last = |l| arguments(l).pop().unwrap();
        assert!(arguments(lang::english()).contains(&"/CURRENTUSER".to_string()));
        for l in &lang::LANGUAGES {
            assert_eq!(last(l), format!("/LANG={}", l.code));
        }
        // every code is one of the installer's
        let script = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../packaging/windows/radiopyra.iss"
        );
        let script = std::fs::read_to_string(script).unwrap();
        for l in &lang::LANGUAGES {
            let line = format!("Name: \"{}\"; MessagesFile:", l.code);
            assert!(script.contains(&line), "{line}");
        }

        // a file of the user: the built-in language of its code, else English
        let data = std::env::temp_dir().join(format!("radiopyra-setup-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&data);
        let mut folder = Folder::new(&data);
        std::fs::create_dir_all(folder.dir()).unwrap();
        for file in ["pt_BR.po", "uk.po", "x y.po"] {
            std::fs::write(folder.dir().join(file), "msgid \"Zapisz\"\nmsgstr \"Z\"\n").unwrap();
        }
        folder.refresh(&i18n::SOURCES);
        let lang_of = |file: &str| last(folder.find(file).unwrap().nearest);
        assert_eq!(lang_of("pt_BR.po"), "/LANG=pt");
        assert_eq!(lang_of("uk.po"), "/LANG=en");
        assert_eq!(lang_of("x y.po"), "/LANG=en");
        std::fs::remove_dir_all(&data).unwrap();
    }
}
