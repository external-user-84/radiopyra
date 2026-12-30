//! Choosing the language: at the start, from the menu, and people's own
//! translations from the folder `translations` (decision D20).
//!
//! A choice is saved as the code of a built-in language ("es") or as the
//! name of a file in that folder ("es.po").

use std::cell::RefCell;

use radiopyra_app::lang::{self, Language};
use radiopyra_app::own_translations::{Folder, OwnFile};
use radiopyra_app::paths;
use radiopyra_app::po::Problem;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::{DamagedDialog, DamagedLine, LanguageEntry, MainWindow, i18n};

thread_local! {
    static FOLDER: RefCell<Folder> = RefCell::default();
    static CHOSEN: RefCell<String> = const { RefCell::new(String::new()) };
    static DAMAGED_DLG: RefCell<Option<DamagedDialog>> = const { RefCell::new(None) };
}

/// Problems shown in the window about a damaged file; the rest is counted.
const SHOWN: usize = 10;

/// For Han characters the system names one substitute font, often a Japanese
/// one without the simplified Chinese ones: "简体中文" lost its first letter
/// in a Polish window. Add the fonts of all three languages after it. This is
/// also for station names and song titles.
pub fn add_fonts() {
    use slint::fontique_012::{fontique, shared_collection};

    let han = fontique::FallbackKey::new(fontique::Script::from_bytes(*b"Hani"), None);
    let mut fonts = shared_collection();
    let mut families: Vec<_> = fonts.fallback_families(han).collect();
    for l in &lang::LANGUAGES {
        if let Some(id) = fonts.family_id(l.font_family())
            && !families.contains(&id)
        {
            families.push(id);
        }
    }
    fonts.set_fallbacks(han, families.into_iter());
}

/// The current choice, for the settings.
pub fn chosen() -> String {
    CHOSEN.with_borrow(Clone::clone)
}

enum Switch {
    Done,
    Damaged(OwnFile),
    Unknown,
}

/// Switch all texts to a built-in language or a file.
fn switch(choice: &str) -> Switch {
    #[cfg(debug_assertions)]
    if choice == "xx" {
        i18n::use_pseudo();
        CHOSEN.set(choice.to_string());
        return Switch::Done;
    }
    if let Some(l) = lang::by_code(choice) {
        i18n::use_built_in(l);
    } else {
        // read again now: it may have been corrected a moment ago
        let own = FOLDER.with_borrow_mut(|f| {
            f.refresh(&i18n::SOURCES);
            let (own, texts) = f.load(choice, &i18n::SOURCES)?;
            Some((own.clone(), texts))
        });
        match own {
            Some((own, texts)) if own.problems.is_empty() => i18n::use_own(own.nearest, texts),
            Some((own, _)) => return Switch::Damaged(own),
            None => return Switch::Unknown,
        }
    }
    CHOSEN.set(choice.to_string());
    Switch::Done
}

/// The built-in language instead of a file that cannot be used, or for
/// `--lang` with some other code: the same language, else the system's.
fn instead_of(choice: &str) -> &'static Language {
    lang::by_locale(choice.strip_suffix(".po").unwrap_or(choice))
        .unwrap_or_else(i18n::system_language)
}

/// Set the language at the start: `asked` (`--lang`), else the saved choice,
/// else the system's. Returns the choice to save instead of the saved one
/// when that can no longer be used, so that this is told only once.
pub fn start(asked: Option<&str>, saved: Option<&str>) -> Option<String> {
    FOLDER.set(Folder::new(&paths::data_dir()));
    let Some(choice) = asked.or(saved) else {
        switch(i18n::system_language().code);
        return None;
    };
    let outcome = switch(choice);
    if matches!(outcome, Switch::Done) {
        return None;
    }
    let instead = instead_of(choice);
    switch(instead.code);
    if let Switch::Damaged(own) = outcome {
        // once the main window is there
        slint::Timer::single_shot(std::time::Duration::from_millis(600), move || {
            show_damaged(&own, Some(instead));
        });
    }
    asked.is_none().then(|| instead.code.to_string())
}

/// A choice from the menu or from `--lang` of a second copy. Returns whether
/// the language has changed.
pub fn choose(ui: &MainWindow, choice: &str) -> bool {
    let done = match switch(choice) {
        Switch::Done => true,
        Switch::Damaged(own) => {
            show_damaged(&own, None);
            false
        }
        // a file that is gone, or a code such as "pt-BR"
        Switch::Unknown => lang::by_locale(choice)
            .filter(|_| !choice.ends_with(".po"))
            .is_some_and(|l| matches!(switch(l.code), Switch::Done)),
    };
    // also puts back the check mark that the click has moved
    fill_menu(ui);
    done
}

/// Look at the folder again (before the menu opens).
pub fn refresh_menu(ui: &MainWindow) {
    if FOLDER.with_borrow_mut(|f| f.refresh(&i18n::SOURCES)) {
        fill_menu(ui);
    }
}

pub fn fill_menu(ui: &MainWindow) {
    let chosen = chosen();
    let entry = |title: &str, value: &str| LanguageEntry {
        title: title.into(),
        value: value.into(),
        checked: value == chosen,
    };
    let built_in: Vec<_> = lang::LANGUAGES
        .iter()
        .map(|l| entry(l.name, l.code))
        .collect();
    ui.set_languages(ModelRc::new(VecModel::from(built_in)));
    let own: Vec<_> = FOLDER.with_borrow(|f| {
        let files = f.files().iter();
        files.map(|f| entry(&f.label, &f.file)).collect()
    });
    ui.set_own_languages(ModelRc::new(VecModel::from(own)));
}

/// "Folder tłumaczeń…": create it with a fresh template and open it.
pub fn open_folder(ui: &MainWindow) {
    let prepared = FOLDER.with_borrow_mut(|f| {
        let result = f.prepare(&i18n::template(), &i18n::SOURCES);
        f.refresh(&i18n::SOURCES);
        result.map(|()| f.dir().to_path_buf())
    });
    fill_menu(ui);
    match prepared {
        Ok(dir) => {
            let _ = open::that_detached(dir);
        }
        Err(e) => ui.set_status_text(
            crate::tr!("Nie udało się przygotować folderu tłumaczeń: {e}", e = e).into(),
        ),
    }
}

pub fn sync_theme() {
    DAMAGED_DLG.with_borrow(|d| d.as_ref().map(|d| crate::dialogs::dress!(d)));
}

/// Tell what is wrong with a file, and where. In Polish when the interface
/// is Polish, else in English: these texts must work without translations.
/// `instead` is the language used in place of the saved file at the start.
fn show_damaged(own: &OwnFile, instead: Option<&'static Language>) {
    let Ok(dlg) = DamagedDialog::new() else {
        return;
    };
    crate::dialogs::dress!(dlg);
    let polish = i18n::language().is_polish();
    let text = |pl: &str, en: &str| SharedString::from(if polish { pl } else { en });
    dlg.set_heading(text(
        "Ten plik tłumaczenia jest uszkodzony",
        "This translation file is damaged",
    ));
    dlg.set_file(own.label.trim_end_matches(" (!)").into());
    dlg.set_intro(match instead {
        None => text(
            "Język się nie zmienił. Co jest nie tak:",
            "The language has not changed. What is wrong:",
        ),
        Some(l) if polish => {
            format!("Program używa teraz języka: {}. Co jest nie tak:", l.name).into()
        }
        Some(l) => format!("The program now uses: {}. What is wrong:", l.name).into(),
    });
    let line = |p: &Problem| DamagedLine {
        place: match (p.line, polish) {
            (0, _) => String::new(),
            (n, true) => format!("wiersz {n}"),
            (n, false) => format!("line {n}"),
        }
        .into(),
        text: p.text.as_str().into(),
        reason: p.reason.describe(polish).into(),
    };
    let lines: Vec<_> = own.problems.iter().take(SHOWN).map(line).collect();
    dlg.set_lines(ModelRc::new(VecModel::from(lines)));
    let more = own.problems.len().saturating_sub(SHOWN);
    if more > 0 {
        dlg.set_more(if polish {
            format!("i jeszcze {more}").into()
        } else {
            format!("and {more} more").into()
        });
    }
    dlg.set_hint(text(
        "Popraw plik, zapisz go i wybierz ten język jeszcze raz.",
        "Correct the file, save it and choose this language again.",
    ));
    dlg.set_folder_button(text("Otwórz folder", "Open the folder"));
    dlg.on_open_folder(|| {
        let _ = open::that_detached(FOLDER.with_borrow(|f| f.dir().to_path_buf()));
    });
    dlg.on_close_clicked({
        let dw = dlg.as_weak();
        move || {
            if let Some(d) = dw.upgrade() {
                let _ = d.hide();
            }
        }
    });
    // one such window is enough
    if let Some(old) = DAMAGED_DLG.replace(None) {
        let _ = old.hide();
    }
    let _ = dlg.show();
    DAMAGED_DLG.set(Some(dlg));
}
