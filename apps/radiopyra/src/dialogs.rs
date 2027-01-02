//! Station details / new station, options and about windows.

use std::cell::RefCell;

use radiopyra_app::lang;
use radiopyra_stations::model::Station;
use slint::{ComponentHandle, Model, Weak};

use crate::proxy_settings;
use crate::{
    AboutDialog, EqDialog, GoneDialog, GroupDialog, MainWindow, OptionsDialog, STATE, SongRow,
    SongsDialog, StationDialog, Theme, WelcomeDialog, record_dir, refresh_lists, set_clipboard,
    set_current_fav_group, set_results, station_at,
};

thread_local! {
    static STATION_DLG: RefCell<Option<StationDialog>> = const { RefCell::new(None) };
    static OPTIONS_DLG: RefCell<Option<OptionsDialog>> = const { RefCell::new(None) };
    static ABOUT_DLG: RefCell<Option<AboutDialog>> = const { RefCell::new(None) };
    static SONGS_DLG: RefCell<Option<SongsDialog>> = const { RefCell::new(None) };
    static GONE_DLG: RefCell<Option<GoneDialog>> = const { RefCell::new(None) };
    static GROUP_DLG: RefCell<Option<GroupDialog>> = const { RefCell::new(None) };
    static WELCOME_DLG: RefCell<Option<WelcomeDialog>> = const { RefCell::new(None) };
    static EQ_DLG: RefCell<Option<EqDialog>> = const { RefCell::new(None) };
}

static THEME_MODE: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

pub(crate) fn theme_mode() -> i32 {
    THEME_MODE.load(std::sync::atomic::Ordering::Relaxed)
}

/// Give a dialog the theme and the font of the main window (globals are per
/// window in Slint).
macro_rules! dress {
    ($dialog:expr) => {{
        use slint::ComponentHandle as _;
        $dialog.invoke_apply_theme($crate::dialogs::theme_mode());
        $dialog
            .global::<$crate::Theme>()
            .set_font_family($crate::i18n::language().font_family().into());
    }};
}
pub(crate) use dress;

/// The main window's theme changed: remember it and pass it to open dialogs.
pub fn sync_theme(mode: i32) {
    THEME_MODE.store(mode, std::sync::atomic::Ordering::Relaxed);
    dress_all();
}

fn dress_all() {
    STATION_DLG.with_borrow(|d| d.as_ref().map(|d| dress!(d)));
    OPTIONS_DLG.with_borrow(|d| d.as_ref().map(|d| dress!(d)));
    ABOUT_DLG.with_borrow(|d| d.as_ref().map(|d| dress!(d)));
    SONGS_DLG.with_borrow(|d| d.as_ref().map(|d| dress!(d)));
    GROUP_DLG.with_borrow(|d| d.as_ref().map(|d| dress!(d)));
    GONE_DLG.with_borrow(|d| d.as_ref().map(|d| dress!(d)));
    WELCOME_DLG.with_borrow(|d| d.as_ref().map(|d| dress!(d)));
    EQ_DLG.with_borrow(|d| d.as_ref().map(|d| dress!(d)));
    crate::updater::sync_theme();
    crate::languages::sync_theme();
}

/// The language changed: the font and the texts that Rust has put into open
/// dialogs (those marked with `@tr()` follow by themselves).
pub fn sync_language() {
    dress_all();
    refresh_songs();
    OPTIONS_DLG.with_borrow(|d| d.as_ref().map(options_texts));
    ABOUT_DLG.with_borrow(|d| d.as_ref().map(about_texts));
}

pub fn wire(ui: &MainWindow) {
    ui.on_open_eq({
        let weak = ui.as_weak();
        move || open_eq(weak.clone())
    });
    ui.on_show_details({
        let weak = ui.as_weak();
        move |row| {
            let st = if row < 0 {
                STATE.with(|s| s.borrow().current.clone())
            } else {
                station_at(row)
            };
            if let Some(st) = st {
                open_station_dialog(weak.clone(), Some(st));
            }
        }
    });
    ui.on_new_station({
        let weak = ui.as_weak();
        move || open_station_dialog(weak.clone(), None)
    });
    ui.on_delete_row({
        let weak = ui.as_weak();
        move |row| {
            let Some(ui) = weak.upgrade() else { return };
            if let Some(st) = station_at(row) {
                let ok = rfd::MessageDialog::new()
                    .set_title("RadioPyra")
                    .set_description(crate::tr!(
                        "Czy na pewno chcesz usunąć radiostację „{name}”?",
                        name = st.name
                    ))
                    .set_buttons(rfd::MessageButtons::YesNo)
                    .show();
                if ok == rfd::MessageDialogResult::Yes {
                    STATE.with(|s| {
                        if let Some(p) = &s.borrow().piwnica {
                            let _ = p.delete_own_station(&st.url);
                        }
                    });
                    set_results(&ui, &ui.get_search_text());
                }
            }
        }
    });
    ui.on_open_options({
        let weak = ui.as_weak();
        move || open_options(weak.clone())
    });
    ui.on_open_about({
        let weak = ui.as_weak();
        move || open_about(weak.clone())
    });
    ui.on_show_songs(open_songs);
}

// ------------------------------------------------------------------ group

/// Ask for a new group name and move the current station into it.
pub fn open_group_dialog(main: Weak<MainWindow>) {
    let Ok(dlg) = GroupDialog::new() else { return };
    dress!(dlg);
    dlg.on_ok({
        let dw = dlg.as_weak();
        move |name| {
            let name = name.trim().to_string();
            if name.is_empty() {
                return;
            }
            if let Some(ui) = main.upgrade() {
                set_current_fav_group(&ui, &name);
            }
            if let Some(d) = dw.upgrade() {
                let _ = d.hide();
            }
        }
    });
    dlg.on_cancel({
        let dw = dlg.as_weak();
        move || {
            if let Some(d) = dw.upgrade() {
                let _ = d.hide();
            }
        }
    });
    let _ = dlg.show();
    GROUP_DLG.with(|d| *d.borrow_mut() = Some(dlg));
}

// ------------------------------------------------------------------ gone

/// Ask before removing a favourite that is not in the station database.
pub fn open_gone_dialog(main: &MainWindow, station: Station) {
    let Ok(dlg) = GoneDialog::new() else { return };
    dress!(dlg);
    dlg.set_name(station.name.as_str().into());
    let answer = |then: fn(&MainWindow, Station)| {
        let (main, dw, station) = (main.as_weak(), dlg.as_weak(), station.clone());
        move || {
            if let Some(d) = dw.upgrade() {
                let _ = d.hide();
            }
            if let Some(ui) = main.upgrade() {
                then(&ui, station.clone());
            }
        }
    };
    dlg.on_try_it(answer(|ui, station| {
        let url = station.url.clone();
        crate::play(ui, station, url, None);
    }));
    dlg.on_remove(answer(|ui, station| {
        crate::remove_favorite_now(ui, &station)
    }));
    dlg.on_cancel(answer(|_, _| {}));
    let _ = dlg.show();
    GONE_DLG.with(|d| *d.borrow_mut() = Some(dlg));
}

// ------------------------------------------------------------------ songs

/// Songs for the window, newest first, matching `filter` (title or
/// station, any letter case). Today's show the time, older ones the date.
fn song_rows(filter: &str) -> Vec<SongRow> {
    let filter = filter.trim().to_lowercase();
    let today = chrono::Local::now().date_naive();
    STATE.with(|s| {
        s.borrow()
            .songs
            .iter()
            .rev()
            .filter(|(_, title, station)| {
                filter.is_empty()
                    || title.to_lowercase().contains(&filter)
                    || station.to_lowercase().contains(&filter)
            })
            .map(|(at, title, station)| {
                let time = chrono::DateTime::from_timestamp(*at, 0)
                    .map(|t| t.with_timezone(&chrono::Local))
                    .map(|t| {
                        if t.date_naive() == today {
                            t.format("%H:%M").to_string()
                        } else {
                            crate::i18n::day_and_time(t)
                        }
                    })
                    .unwrap_or_default();
                SongRow {
                    time: time.into(),
                    title: title.as_str().into(),
                    station: station.as_str().into(),
                }
            })
            .collect()
    })
}

/// Refresh the songs window if it is open.
pub fn refresh_songs() {
    SONGS_DLG.with(|d| {
        if let Some(d) = d.borrow().as_ref() {
            let rows = song_rows(&d.get_filter());
            d.set_songs(slint::ModelRc::new(slint::VecModel::from(rows)));
        }
    });
}

fn open_songs() {
    let existing = SONGS_DLG.with(|d| d.borrow().as_ref().map(|d| d.as_weak()));
    if let Some(d) = existing.and_then(|w| w.upgrade()) {
        refresh_songs();
        let _ = d.show();
        return;
    }
    let Ok(dlg) = SongsDialog::new() else { return };
    dress!(dlg);
    let selected = |d: &SongsDialog| -> Option<String> {
        let i = d.get_current();
        let rows = song_rows(&d.get_filter());
        usize::try_from(i)
            .ok()
            .and_then(|i| rows.get(i).map(|r| r.title.to_string()))
    };
    dlg.on_copy_selected({
        let dw = dlg.as_weak();
        move || {
            if let Some(t) = dw.upgrade().and_then(|d| selected(&d)) {
                set_clipboard(&t);
            }
        }
    });
    dlg.on_filter_changed(|_| refresh_songs());
    // "Szukaj w": the chosen service, remembered (spec F3.4, no affiliate links)
    let service = STATE.with(|s| {
        s.borrow()
            .piwnica
            .as_ref()
            .map(|p| p.get_i32("song_search", 0))
            .unwrap_or(0)
    });
    dlg.set_service(service);
    dlg.on_search_selected({
        let dw = dlg.as_weak();
        move || {
            let Some(d) = dw.upgrade() else { return };
            let Some(t) = selected(&d) else { return };
            let service = d.get_service();
            STATE.with(|s| {
                if let Some(p) = &s.borrow().piwnica {
                    let _ = p.set("song_search", &service.to_string());
                }
            });
            let q = query_encode(&t);
            let url = match service {
                1 => format!("https://www.youtube.com/results?search_query={q}"),
                2 => format!("https://open.spotify.com/search/{}", q.replace('+', "%20")),
                3 => format!("https://listen.tidal.com/search?q={q}"),
                _ => format!("https://duckduckgo.com/?q={q}"),
            };
            let _ = open::that_detached(url);
        }
    });
    dlg.on_clear({
        let dw = dlg.as_weak();
        move || {
            let sure = rfd::MessageDialog::new()
                .set_title("RadioPyra")
                .set_description(crate::tr!("Usunąć całą historię utworów?"))
                .set_buttons(rfd::MessageButtons::YesNo)
                .show();
            if sure != rfd::MessageDialogResult::Yes {
                return;
            }
            STATE.with(|s| {
                let mut s = s.borrow_mut();
                s.songs.clear();
                if let Some(p) = &s.piwnica {
                    let _ = p.clear_songs();
                }
            });
            if let Some(d) = dw.upgrade() {
                d.set_current(-1);
            }
            refresh_songs();
        }
    });
    dlg.on_close_clicked({
        let dw = dlg.as_weak();
        move || {
            if let Some(d) = dw.upgrade() {
                let _ = d.hide();
            }
        }
    });
    let _ = dlg.show();
    SONGS_DLG.with(|d| *d.borrow_mut() = Some(dlg));
    refresh_songs();
}

// ------------------------------------------------------------------ station

/// Logo, home page and last check of a station from the database (F1.7).
fn show_station_extras(dlg: &StationDialog, st: &Station) {
    let home = st.homepage.clone().unwrap_or_default();
    dlg.set_homepage(home.as_str().into());
    dlg.on_open_homepage(move || {
        if home.starts_with("http://") || home.starts_with("https://") {
            let _ = open::that_detached(&home);
        }
    });
    let checked = st
        .last_ok
        .as_deref()
        .and_then(|t| t.get(..10))
        .unwrap_or_default();
    dlg.set_last_checked(checked.into());
    let images = STATE.with(|s| {
        s.borrow()
            .piwnica
            .as_ref()
            .is_none_or(|p| p.get_bool("covers", true))
    });
    let Some(favicon) = st.favicon.clone().filter(|_| images) else {
        return;
    };
    let dw = dlg.as_weak();
    std::thread::spawn(move || {
        let file = crate::logos::get(&favicon);
        let _ = dw.upgrade_in_event_loop(move |d| {
            if let Some(img) = file.and_then(|f| slint::Image::load_from_path(&f).ok()) {
                d.set_logo(img);
                d.set_has_logo(true);
            }
        });
    });
}

fn open_station_dialog(main: Weak<MainWindow>, station: Option<Station>) {
    let Ok(dlg) = StationDialog::new() else {
        return;
    };
    dress!(dlg);
    let is_new = station.is_none();
    let st = station.clone().unwrap_or_default();
    let own = is_new
        || STATE.with(|s| {
            s.borrow()
                .piwnica
                .as_ref()
                .is_some_and(|p| p.is_own(&st.url))
        });
    let (description, extra) = if own && !is_new {
        STATE.with(|s| {
            s.borrow()
                .piwnica
                .as_ref()
                .map(|p| p.own_extra(&st.url))
                .unwrap_or_default()
        })
    } else {
        (String::new(), Vec::new())
    };
    dlg.set_is_new(is_new);
    dlg.set_read_only(!own);
    if !own {
        show_station_extras(&dlg, &st);
    }
    dlg.set_can_delete(own && !is_new);
    dlg.set_name(st.name.as_str().into());
    dlg.set_description(if own { description } else { String::new() }.into());
    dlg.set_tags(st.tags.as_str().into());
    dlg.set_country(st.country.as_str().into());
    let mut urls: Vec<String> = Vec::new();
    if !st.url.is_empty() {
        urls.push(st.url.clone());
    }
    urls.extend(st.url_alt.clone());
    urls.extend(extra);
    let get = |i: usize| urls.get(i).cloned().unwrap_or_default();
    dlg.set_url0(get(0).into());
    dlg.set_url1(get(1).into());
    dlg.set_url2(get(2).into());
    dlg.set_url3(get(3).into());
    dlg.set_url4(get(4).into());
    dlg.set_url5(get(5).into());
    dlg.set_codec0(st.codec.clone().unwrap_or_default().into());
    dlg.set_bitrate0(st.bitrate.map(|b| b.to_string()).unwrap_or_default().into());

    let old_url = (!is_new).then(|| st.url.clone());
    dlg.on_save({
        let dw = dlg.as_weak();
        let main = main.clone();
        let base = st.clone();
        move || {
            let Some(d) = dw.upgrade() else { return };
            let name = d.get_name().trim().to_string();
            let urls: Vec<String> = [
                d.get_url0(),
                d.get_url1(),
                d.get_url2(),
                d.get_url3(),
                d.get_url4(),
                d.get_url5(),
            ]
            .iter()
            .map(|u| u.trim().to_string())
            .filter(|u| !u.is_empty())
            .collect();
            if name.is_empty() {
                d.set_error_text(crate::tr!("Podaj tytuł radiostacji.").into());
                return;
            }
            if urls.is_empty()
                || !urls
                    .iter()
                    .all(|u| u.starts_with("http://") || u.starts_with("https://"))
            {
                d.set_error_text(
                    crate::tr!(
                        "Podaj co najmniej jeden adres zaczynający się od http:// lub https://"
                    )
                    .into(),
                );
                return;
            }
            let station = Station {
                name,
                url: urls[0].clone(),
                url_alt: urls.get(1).cloned(),
                tags: d.get_tags().trim().to_string(),
                country: d.get_country().trim().to_string(),
                codec: Some(d.get_codec0().to_string()).filter(|c| !c.is_empty()),
                bitrate: d.get_bitrate0().parse().ok(),
                ..base.clone()
            };
            let saved = STATE.with(|s| {
                let s = s.borrow();
                let p = s.piwnica.as_ref()?;
                // the same address may not be used twice
                if old_url.as_deref() != Some(station.url.as_str()) && p.is_own(&station.url) {
                    return Some(Err(crate::tr!("Masz już stację z tym adresem.").to_string()));
                }
                let extra: Vec<String> = urls.iter().skip(2).cloned().collect();
                Some(
                    p.save_own_station(
                        &station,
                        d.get_description().trim(),
                        &extra,
                        old_url.as_deref(),
                    )
                    .map_err(|e| e.to_string()),
                )
            });
            match saved {
                Some(Ok(())) => {
                    let _ = d.hide();
                    if let Some(ui) = main.upgrade() {
                        set_results(&ui, &ui.get_search_text());
                    }
                }
                Some(Err(e)) => d.set_error_text(e.into()),
                None => d.set_error_text(crate::tr!("Brak dostępu do danych użytkownika.").into()),
            }
        }
    });
    dlg.on_delete({
        let dw = dlg.as_weak();
        let main = main.clone();
        let url = st.url.clone();
        move || {
            STATE.with(|s| {
                if let Some(p) = &s.borrow().piwnica {
                    let _ = p.delete_own_station(&url);
                }
            });
            if let Some(d) = dw.upgrade() {
                let _ = d.hide();
            }
            if let Some(ui) = main.upgrade() {
                set_results(&ui, &ui.get_search_text());
            }
        }
    });
    dlg.on_cancel({
        let dw = dlg.as_weak();
        move || {
            if let Some(d) = dw.upgrade() {
                let _ = d.hide();
            }
        }
    });
    let _ = dlg.show();
    STATION_DLG.with(|d| *d.borrow_mut() = Some(dlg));
}

// ------------------------------------------------------------------ options

const INFO: &str = "Parametry wiersza poleceń:\n\
  --play  – włącz radiostację (pierwszy wynik wyszukiwania lub ostatnią)\n\
  --search \"fraza\"  – wpisz frazę w pole wyszukiwania\n\
  --station \"nazwa\"  – włącz stację o tej nazwie\n\
  --compact  – uruchom w widoku zwiniętym\n\
  --theme auto|light|dark  – motyw\n\
  --lang KOD  – język interfejsu, np. pl, en, de\n\
  --eq 0..6  – korektor (0 wył., 1 jazz, 2 pop, 3 rock, 4 klasyka, 5 bas, 6 mowa)\n\
  --record  – nagrywaj od razu po włączeniu stacji\n\
  --record-track  – nagraj tylko bieżący utwór\n\
  --sleep N  – wyłącznik czasowy po N minutach\n\
  --url adres  – włącz strumień spoza bazy\n\
  --hidden  – uruchom ukryty w zasobniku\n\
Do działającego programu (sterowanie z innych aplikacji):\n\
  --toggle, --stop, --mute, --next, --prev, --record, --show, --quit\n\
  --new-instance  – uruchom osobną kopię\n\n\
Dane użytkownika (ulubione, historia, ustawienia): piwnica.pyra\n\
Baza stacji: fresh.pyra (aktualizowana codziennie z radiopyra.com)";

/// [`INFO`] with the switches moved in by two spaces, however a translation
/// writes them (the Polish text above has lost its spaces to the `\` line ends).
fn info_text() -> String {
    let text = crate::i18n::tr(INFO);
    let lines = text.lines().map(|line| {
        let switch = line.trim_start();
        if switch.starts_with("--") {
            format!("  {switch}")
        } else {
            line.to_string()
        }
    });
    lines.collect::<Vec<_>>().join("\n")
}

/// Lengths of the crossfade to choose from (spec F2.3).
const CROSSFADE_MS: [i32; 7] = [500, 1000, 1500, 2000, 3000, 4000, 5000];

/// Texts of the options that do not come from `@tr()`, in the current
/// language. Called again when that changes.
fn options_texts(dlg: &OptionsDialog) {
    let seconds = |ms: i32| crate::i18n::decimal(&(ms as f32 / 1000.0).to_string());
    dlg.set_crossfade_choices(slint::ModelRc::new(slint::VecModel::from(
        CROSSFADE_MS.map(|ms| seconds(ms).into()).to_vec(),
    )));
    // the first output device stands for the system default
    let devices = dlg.get_devices();
    let default_chosen = devices.row_data(0).is_some_and(|d| d == dlg.get_device());
    let default_label = slint::SharedString::from(crate::tr!("Domyślne urządzenie systemowe"));
    let mut devices: Vec<_> = devices.iter().collect();
    if let Some(first) = devices.first_mut() {
        *first = default_label.clone();
        dlg.set_devices(slint::ModelRc::new(slint::VecModel::from(devices)));
    }
    if default_chosen {
        dlg.set_device(default_label);
    }
    dlg.set_proxy_system_text(proxy_settings::system_text().into());
    let dir = radiopyra_app::paths::data_dir();
    dlg.set_info_text(
        format!(
            "{}\n{}",
            info_text(),
            crate::tr!("Folder danych: {dir}", dir = dir.display())
        )
        .into(),
    );
    dlg.set_message("".into());
}

fn open_options(main: Weak<MainWindow>) {
    let Ok(dlg) = OptionsDialog::new() else {
        return;
    };
    dress!(dlg);
    // developer aid: --open options:<page number>
    if let Some(page) = std::env::args().find_map(|a| {
        a.strip_prefix("options:")
            .and_then(|n| n.parse::<i32>().ok())
    }) {
        dlg.set_page(page);
    }
    let Some(ui) = main.upgrade() else { return };
    STATE.with(|s| {
        if let Some(p) = &s.borrow().piwnica {
            dlg.set_autoplay(p.get_bool("autoplay", true));
            dlg.set_check_updates(p.get_bool("check_updates", true));
            dlg.set_check_app_updates(p.get_bool("check_app_updates", true));
            dlg.set_sort_favorites(p.get_bool("sort_favorites", true));
            dlg.set_start_compact(p.get_bool("compact", false));
            dlg.set_record_split(p.get_bool("record_split", true));
            dlg.set_record_mp3(p.get_bool("record_mp3", false));
            dlg.set_record_mp3_kbps(
                p.get("record_mp3_kbps")
                    .filter(|k| !k.is_empty())
                    .unwrap_or_else(|| "192".into())
                    .into(),
            );
            dlg.set_sleep_fade(p.get_bool("sleep_fade", true));
            dlg.set_crossfade(p.get_bool("crossfade", false));
            dlg.set_record_skip_short(p.get_bool("record_skip_short", false));
            dlg.set_record_skip_recorded(p.get_bool("record_skip_recorded", false));
            dlg.set_record_from_start(p.get_bool("record_from_start", true));
            let ms = p.get_i32("crossfade_ms", crate::CROSSFADE_DEFAULT_MS);
            let nearest = (0..CROSSFADE_MS.len()).min_by_key(|i| (CROSSFADE_MS[*i] - ms).abs());
            dlg.set_crossfade_choice(nearest.unwrap_or(0) as i32);
            dlg.set_notify_songs(p.get_bool("notify_songs", false));
            dlg.set_covers(p.get_bool("covers", true));
            dlg.set_tray_minimize(p.get_bool("tray_minimize", false));
            dlg.set_mute_on_lock(p.get_bool("mute_on_lock", false));
            dlg.set_single_instance(p.get_bool("single_instance", true));
            dlg.set_media_keys(p.get_bool("media_keys", true));
            dlg.set_global_hotkeys(p.get_bool("global_hotkeys", false));
        }
    });
    dlg.set_record_dir(record_dir().display().to_string().into());
    // output devices: an empty name stands for the system default, see
    // `options_texts`
    let devices = std::iter::once(String::new()).chain(radiopyra_engine::output::output_devices());
    let devices: Vec<_> = devices.map(slint::SharedString::from).collect();
    dlg.set_devices(slint::ModelRc::new(slint::VecModel::from(devices)));
    STATE.with(|s| {
        if let Some(p) = &s.borrow().piwnica {
            dlg.set_device(p.get("audio_device").unwrap_or_default().into());
            let c = proxy_settings::Choice::load(p);
            dlg.set_proxy_mode(c.mode);
            dlg.set_proxy_kind(if c.socks { "SOCKS5" } else { "HTTP" }.into());
            dlg.set_proxy_password_for(p.get("proxy_password_for").unwrap_or_default().into());
            dlg.set_proxy_host(c.host.into());
            dlg.set_proxy_port(c.port.into());
            dlg.set_proxy_user(c.user.into());
        }
    });
    options_texts(&dlg);
    dlg.set_autostart(crate::autostart::is_enabled());
    dlg.on_choose_record_dir({
        let dw = dlg.as_weak();
        move || {
            let Some(d) = dw.upgrade() else { return };
            if let Some(dir) = rfd::FileDialog::new()
                .set_title(crate::tr!("Folder nagrań"))
                .set_directory(d.get_record_dir().as_str())
                .pick_folder()
            {
                d.set_record_dir(dir.display().to_string().into());
            }
        }
    });
    dlg.on_open_record_dir({
        let dw = dlg.as_weak();
        move || {
            let Some(d) = dw.upgrade() else { return };
            let dir = std::path::PathBuf::from(d.get_record_dir().as_str());
            let _ = std::fs::create_dir_all(&dir);
            let _ = open::that_detached(dir);
        }
    });
    dlg.set_theme_mode(ui.global::<Theme>().get_mode());

    let apply = {
        let dw = dlg.as_weak();
        let main = main.clone();
        move || {
            let (Some(d), Some(ui)) = (dw.upgrade(), main.upgrade()) else {
                return;
            };
            STATE.with(|s| {
                let mut s = s.borrow_mut();
                s.autoplay = d.get_autoplay();
                if let Some(p) = &s.piwnica {
                    let b = |v: bool| if v { "1" } else { "0" };
                    let _ = p.set("autoplay", b(d.get_autoplay()));
                    let _ = p.set("check_updates", b(d.get_check_updates()));
                    let _ = p.set("check_app_updates", b(d.get_check_app_updates()));
                    let _ = p.set("sort_favorites", b(d.get_sort_favorites()));
                    let _ = p.set("record_split", b(d.get_record_split()));
                    let _ = p.set("record_mp3", b(d.get_record_mp3()));
                    let _ = p.set("record_mp3_kbps", d.get_record_mp3_kbps().as_str());
                    let _ = p.set("sleep_fade", b(d.get_sleep_fade()));
                    let _ = p.set("crossfade", b(d.get_crossfade()));
                    let _ = p.set("record_skip_short", b(d.get_record_skip_short()));
                    let _ = p.set("record_skip_recorded", b(d.get_record_skip_recorded()));
                    let _ = p.set("record_from_start", b(d.get_record_from_start()));
                    let choice = usize::try_from(d.get_crossfade_choice()).ok();
                    if let Some(ms) = choice.and_then(|i| CROSSFADE_MS.get(i)) {
                        let _ = p.set("crossfade_ms", &ms.to_string());
                    }
                    let _ = p.set("notify_songs", b(d.get_notify_songs()));
                    let _ = p.set("covers", b(d.get_covers()));
                    let _ = p.set("tray_minimize", b(d.get_tray_minimize()));
                    let _ = p.set("mute_on_lock", b(d.get_mute_on_lock()));
                    let _ = p.set("single_instance", b(d.get_single_instance()));
                    let _ = p.set("media_keys", b(d.get_media_keys()));
                    let _ = p.set("global_hotkeys", b(d.get_global_hotkeys()));
                    let dev = d.get_device().to_string();
                    let is_default = d.get_devices().row_data(0).is_some_and(|f| f == dev);
                    let _ = p.set("audio_device", if is_default { "" } else { &dev });
                    let dir = d.get_record_dir().trim().to_string();
                    let default = radiopyra_app::paths::default_recordings_dir();
                    if dir.is_empty() || std::path::Path::new(&dir) == default {
                        let _ = p.set("record_dir", "");
                    } else {
                        let _ = p.set("record_dir", &dir);
                    }
                }
            });
            ui.set_compact(d.get_start_compact());
            ui.invoke_apply_theme(d.get_theme_mode());
            refresh_lists(&ui);
            let mut problems = Vec::new();
            if d.get_autostart() != crate::autostart::is_enabled()
                && let Err(e) = crate::autostart::set(d.get_autostart())
            {
                problems.push(format!("Autostart: {e}."));
            }
            let proxy = proxy_settings::Choice {
                mode: d.get_proxy_mode(),
                socks: d.get_proxy_kind() == "SOCKS5",
                host: d.get_proxy_host().trim().to_string(),
                port: d.get_proxy_port().trim().to_string(),
                user: d.get_proxy_user().trim().to_string(),
            };
            let account = proxy.account();
            let password = d.get_proxy_password().to_string();
            let typed = !password.is_empty();
            match proxy_settings::apply(&ui, proxy, password) {
                Ok(()) if typed => {
                    d.set_proxy_password("".into());
                    d.set_proxy_password_for(account.into());
                }
                Ok(()) => {}
                Err(e) => problems.push(e),
            }
            let taken = crate::configure_hotkeys();
            if taken > 0 {
                problems.push(crate::tr!(
                    "{taken} skrótów zajmuje inny program.",
                    taken = taken
                ));
            }
            d.set_message(
                format!("{} {}", crate::tr!("Zapisano."), problems.join(" "))
                    .trim()
                    .into(),
            );
        }
    };
    dlg.on_apply(apply.clone());
    dlg.on_ok({
        let dw = dlg.as_weak();
        move || {
            apply();
            if let Some(d) = dw.upgrade() {
                let _ = d.hide();
            }
        }
    });
    dlg.on_cancel({
        let dw = dlg.as_weak();
        move || {
            if let Some(d) = dw.upgrade() {
                let _ = d.hide();
            }
        }
    });
    dlg.on_clear_searches({
        let dw = dlg.as_weak();
        let main = main.clone();
        move || {
            STATE.with(|s| {
                if let Some(p) = &s.borrow().piwnica {
                    let _ = p.clear_searches();
                }
            });
            if let Some(ui) = main.upgrade() {
                refresh_lists(&ui);
            }
            if let Some(d) = dw.upgrade() {
                d.set_message(crate::tr!("Historia wyszukiwania została usunięta.").into());
            }
        }
    });
    dlg.on_export_favorites({
        let dw = dlg.as_weak();
        move || {
            let msg = export_favorites();
            if let Some(d) = dw.upgrade() {
                d.set_message(msg.into());
            }
        }
    });
    dlg.on_import_favorites({
        let dw = dlg.as_weak();
        let main = main.clone();
        move || {
            let msg = import_favorites();
            if let Some(ui) = main.upgrade() {
                refresh_lists(&ui);
            }
            if let Some(d) = dw.upgrade() {
                d.set_message(msg.into());
            }
        }
    });
    dlg.on_delete_favorites({
        let dw = dlg.as_weak();
        let main = main.clone();
        move || {
            let ok = rfd::MessageDialog::new()
                .set_title("RadioPyra")
                .set_description(crate::tr!(
                    "Czy na pewno chcesz usunąć wszystkie ulubione stacje?"
                ))
                .set_buttons(rfd::MessageButtons::YesNo)
                .show();
            if ok != rfd::MessageDialogResult::Yes {
                return;
            }
            STATE.with(|s| {
                if let Some(p) = &s.borrow().piwnica {
                    let _ = p.clear_favorites();
                }
            });
            if let Some(ui) = main.upgrade() {
                refresh_lists(&ui);
            }
            if let Some(d) = dw.upgrade() {
                d.set_message(crate::tr!("Usunięto wszystkie ulubione.").into());
            }
        }
    });
    let _ = dlg.show();
    OPTIONS_DLG.with(|d| *d.borrow_mut() = Some(dlg));
}

fn station_json(f: &Station) -> serde_json::Value {
    serde_json::json!({
        "name": f.name, "url": f.url, "url_alt": f.url_alt, "homepage": f.homepage,
        "tags": f.tags, "country": f.country, "countrycode": f.countrycode,
        "language": f.language, "codec": f.codec, "bitrate": f.bitrate, "uuid": f.uuid,
    })
}

fn station_from_json(f: &serde_json::Value) -> Option<Station> {
    let txt = |k: &str| f[k].as_str().unwrap_or("").to_string();
    let url = txt("url");
    url.starts_with("http").then(|| Station {
        name: txt("name"),
        url,
        url_alt: f["url_alt"].as_str().map(str::to_string),
        homepage: f["homepage"].as_str().map(str::to_string),
        tags: txt("tags"),
        country: txt("country"),
        countrycode: txt("countrycode"),
        language: txt("language"),
        codec: f["codec"].as_str().map(str::to_string),
        bitrate: f["bitrate"].as_u64().map(|b| b as u32),
        uuid: txt("uuid"),
        ..Default::default()
    })
}

/// Favourites (and own stations, in JSON) to a file: RadioPyra JSON (all
/// details) or an M3U / PLS playlist for other players (spec F4.6).
fn export_favorites() -> String {
    let (favs, own) = STATE.with(|s| {
        s.borrow()
            .piwnica
            .as_ref()
            .map(|p| {
                (
                    p.favorites().unwrap_or_default(),
                    p.own_stations().unwrap_or_default(),
                )
            })
            .unwrap_or_default()
    });
    let Some(path) = rfd::FileDialog::new()
        .set_title(crate::tr!("Eksport ulubionych"))
        .add_filter(crate::tr!("Ulubione RadioPyra (JSON)"), &["json"])
        .add_filter(crate::tr!("Lista odtwarzania M3U"), &["m3u", "m3u8"])
        .add_filter(crate::tr!("Lista odtwarzania PLS"), &["pls"])
        .set_file_name("ulubione-radiopyra.json")
        .save_file()
    else {
        return String::new();
    };
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let bytes = match ext.as_str() {
        "m3u" | "m3u8" => radiopyra_app::playlist_files::to_m3u(&favs).into_bytes(),
        "pls" => radiopyra_app::playlist_files::to_pls(&favs).into_bytes(),
        _ => {
            let doc = serde_json::json!({
                "format": "radiopyra-favorites", "version": 2,
                "favorites": favs.iter().map(station_json).collect::<Vec<_>>(),
                "own_stations": own.iter().map(|o| {
                    let mut v = station_json(o);
                    let (description, extra) = STATE.with(|s| {
                        s.borrow().piwnica.as_ref().map(|p| p.own_extra(&o.url)).unwrap_or_default()
                    });
                    v["description"] = description.into();
                    v["extra_urls"] = extra.into();
                    v
                }).collect::<Vec<_>>(),
            });
            serde_json::to_vec_pretty(&doc).unwrap_or_default()
        }
    };
    match std::fs::write(&path, bytes) {
        Ok(()) => crate::tr!("Wyeksportowano {n} ulubionych.", n = favs.len()),
        Err(e) => crate::tr!("Błąd eksportu: {e}", e = e),
    }
}

/// Favourites from RadioPyra JSON (also own stations), a RadioSure XML or
/// an M3U / PLS playlist.
fn import_favorites() -> String {
    let Some(path) = rfd::FileDialog::new()
        .set_title(crate::tr!("Import ulubionych"))
        .add_filter(
            crate::tr!("Ulubione RadioPyra, RadioSure lub lista odtwarzania"),
            &["json", "xml", "m3u", "m3u8", "pls"],
        )
        .pick_file()
    else {
        return String::new();
    };
    let Ok(bytes) = std::fs::read(&path) else {
        return crate::tr!("Nie można odczytać pliku.");
    };
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    STATE.with(|s| {
        let s = s.borrow();
        let Some(p) = &s.piwnica else {
            return crate::tr!("Brak dostępu do danych użytkownika.");
        };
        match ext.as_str() {
            "xml" => {
                let xml = String::from_utf8_lossy(&bytes);
                match p.import_radiosure(&xml) {
                    Ok((f, h, _)) => {
                        let o = crate::import_radiosure_own(p, &path);
                        if let Some(db) = &s.db {
                            let _ = p.fill_from_db(db);
                        }
                        format!("{}.", crate::radiosure_import_message(f, h, o))
                    }
                    Err(e) => crate::tr!("Błąd importu: {e}", e = e),
                }
            }
            "m3u" | "m3u8" | "pls" => {
                let text = String::from_utf8_lossy(&bytes);
                let mut n = 0;
                for (name, url) in radiopyra_app::playlist_files::parse(&text) {
                    let st = Station {
                        name,
                        url,
                        ..Default::default()
                    };
                    if p.add_favorite(&st).is_ok() {
                        n += 1;
                    }
                }
                // logos, codecs and so on from the station database
                if let Some(db) = &s.db {
                    let _ = p.fill_from_db(db);
                }
                crate::tr!("Zaimportowano {n} ulubionych.", n = n)
            }
            _ => {
                let Ok(doc) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
                    return crate::tr!("To nie jest plik ulubionych RadioPyra.");
                };
                let mut n = 0;
                for f in doc["favorites"].as_array().cloned().unwrap_or_default() {
                    if let Some(st) = station_from_json(&f)
                        && p.add_favorite(&st).is_ok()
                    {
                        n += 1;
                    }
                }
                for o in doc["own_stations"].as_array().cloned().unwrap_or_default() {
                    if let Some(st) = station_from_json(&o) {
                        let extra: Vec<String> = o["extra_urls"]
                            .as_array()
                            .map(|a| {
                                a.iter()
                                    .filter_map(|u| u.as_str().map(str::to_string))
                                    .collect()
                            })
                            .unwrap_or_default();
                        let description = o["description"].as_str().unwrap_or("");
                        let _ = p.save_own_station(&st, description, &extra, None);
                    }
                }
                crate::tr!("Zaimportowano {n} ulubionych.", n = n)
            }
        }
    })
}

// ------------------------------------------------------------------ welcome

/// First-start wizard: language, moving over from RadioSure, recordings
/// folder and privacy. "Zaczynamy" or closing the window saves the choices.
pub fn open_welcome(main: Weak<MainWindow>) {
    let Ok(dlg) = WelcomeDialog::new() else {
        return;
    };
    dress!(dlg);
    let languages = lang::LANGUAGES.iter();
    dlg.set_languages(slint::ModelRc::new(slint::VecModel::from(
        languages.map(|l| l.name.into()).collect::<Vec<_>>(),
    )));
    let current = crate::i18n::language();
    let index = lang::LANGUAGES.iter().position(|l| l == current);
    dlg.set_language(index.unwrap_or(0) as i32);
    dlg.set_record_dir(record_dir().display().to_string().into());
    // only the user's own local RadioSure.xml is read
    let radiosure = crate::radiosure_xml_path().and_then(|path| {
        let bytes = std::fs::read(&path).ok()?;
        Some((path, String::from_utf8_lossy(&bytes).into_owned()))
    });
    let summary = {
        let counts = radiosure
            .as_ref()
            .map(|(_, xml)| radiopyra_app::piwnica::radiosure_preview(xml));
        move || {
            let (f, h, q) = counts.unwrap_or_default();
            crate::tr!(
                "Ulubione ({f}), historię stacji ({h}) i frazy wyszukiwania ({q})",
                f = f,
                h = h,
                q = q
            )
        }
    };
    if let Some((path, _)) = &radiosure {
        dlg.set_has_radiosure(true);
        dlg.set_radiosure_summary(summary().into());
        dlg.set_radiosure_path(path.display().to_string().into());
    }
    dlg.on_language_chosen({
        let dw = dlg.as_weak();
        let main = main.clone();
        move |index| {
            let language = usize::try_from(index)
                .ok()
                .and_then(|i| lang::LANGUAGES.get(i));
            if let (Some(ui), Some(l)) = (main.upgrade(), language) {
                ui.invoke_set_language(l.code.into());
            }
            if let Some(d) = dw.upgrade() {
                // texts made in Rust follow the new language too
                d.set_radiosure_summary(summary().into());
            }
        }
    });
    dlg.on_choose_record_dir({
        let dw = dlg.as_weak();
        move || {
            let Some(d) = dw.upgrade() else { return };
            if let Some(dir) = rfd::FileDialog::new()
                .set_title(crate::tr!("Folder nagrań"))
                .set_directory(d.get_record_dir().as_str())
                .pick_folder()
            {
                d.set_record_dir(dir.display().to_string().into());
            }
        }
    });
    dlg.on_begin({
        let dw = dlg.as_weak();
        move || {
            let (Some(d), Some(ui)) = (dw.upgrade(), main.upgrade()) else {
                return;
            };
            let message = STATE.with(|s| {
                let s = s.borrow();
                let p = s.piwnica.as_ref()?;
                let mut message = None;
                if d.get_import_radiosure()
                    && let Some((path, xml)) = &radiosure
                {
                    if let Ok((f, h, _)) = p.import_radiosure(xml) {
                        let o = crate::import_radiosure_own(p, path);
                        message = Some(crate::radiosure_import_message(f, h, o));
                    }
                    if d.get_import_settings() {
                        for (key, value) in radiopyra_app::piwnica::radiosure_settings(xml) {
                            let _ = p.set(key, value);
                        }
                    }
                    if let Some(db) = &s.db {
                        let _ = p.fill_from_db(db);
                    }
                }
                let dir = d.get_record_dir().trim().to_string();
                let default = radiopyra_app::paths::default_recordings_dir();
                let custom = !dir.is_empty() && std::path::Path::new(&dir) != default;
                let _ = p.set("record_dir", if custom { &dir } else { "" });
                let flag = |on: bool| if on { "1" } else { "0" };
                let _ = p.set("covers", flag(d.get_covers()));
                let _ = p.set("check_updates", flag(d.get_check_updates()));
                let _ = p.set("check_app_updates", flag(d.get_check_app_updates()));
                let _ = p.set("language", &crate::languages::chosen());
                let _ = p.set("initialized", "1");
                message
            });
            STATE.with(|s| {
                let mut s = s.borrow_mut();
                let autoplay = s.piwnica.as_ref().map(|p| p.get_bool("autoplay", true));
                if let Some(a) = autoplay {
                    s.autoplay = a;
                }
            });
            refresh_lists(&ui);
            if let Some(m) = message {
                ui.set_status_text(m.into());
            }
            let _ = d.hide();
        }
    });
    dlg.window().on_close_requested({
        let dw = dlg.as_weak();
        move || {
            if let Some(d) = dw.upgrade() {
                d.invoke_begin();
            }
            slint::CloseRequestResponse::HideWindow
        }
    });
    let _ = dlg.show();
    WELCOME_DLG.with(|d| *d.borrow_mut() = Some(dlg));
}

// ------------------------------------------------------------------ equalizer

/// The user's own equalizer (spec F2.9): moving a slider switches to it
/// and is heard at once; the gains are saved as `eq_custom`.
fn open_eq(main: Weak<MainWindow>) {
    if let Some(d) = EQ_DLG
        .with(|d| d.borrow().as_ref().map(|d| d.as_weak()))
        .and_then(|w| w.upgrade())
    {
        let _ = d.show();
        return;
    }
    let Ok(dlg) = EqDialog::new() else { return };
    dress!(dlg);
    let show = |d: &EqDialog, g: [f32; 5]| {
        d.set_gains(slint::ModelRc::new(slint::VecModel::from(g.to_vec())));
    };
    show(&dlg, radiopyra_engine::eq::custom());
    let apply = {
        let main = main.clone();
        move |g: [f32; 5]| {
            radiopyra_engine::eq::set_custom(g);
            if let Some(ui) = main.upgrade()
                && ui.get_eq_preset() != radiopyra_engine::eq::CUSTOM as i32
            {
                ui.invoke_set_eq(radiopyra_engine::eq::CUSTOM as i32);
            }
            let text = g.map(|v| format!("{v:.0}")).join(",");
            STATE.with(|s| {
                if let Some(p) = &s.borrow().piwnica {
                    let _ = p.set("eq_custom", &text);
                }
            });
        }
    };
    dlg.on_changed({
        let dw = dlg.as_weak();
        let apply = apply.clone();
        move |band, value| {
            let mut g = radiopyra_engine::eq::custom();
            if let Some(slot) = g.get_mut(band as usize) {
                *slot = value.round();
            }
            apply(g);
            if let Some(d) = dw.upgrade() {
                show(&d, g);
            }
        }
    });
    dlg.on_reset({
        let dw = dlg.as_weak();
        move || {
            apply([0.0; 5]);
            if let Some(d) = dw.upgrade() {
                show(&d, [0.0; 5]);
            }
        }
    });
    dlg.on_close_clicked({
        let dw = dlg.as_weak();
        move || {
            if let Some(d) = dw.upgrade() {
                let _ = d.hide();
            }
        }
    });
    let _ = dlg.show();
    EQ_DLG.with(|d| *d.borrow_mut() = Some(dlg));
}

// ------------------------------------------------------------------ about

/// Another station database is in use: show its date and size.
pub fn sync_database() {
    ABOUT_DLG.with_borrow(|d| d.as_ref().map(about_database));
}

fn about_database(dlg: &AboutDialog) {
    let info = STATE.with(|s| {
        s.borrow().db.as_ref().map(|db| {
            crate::tr!(
                "Baza stacji: {count} stacji, aktualizacja {date}",
                count = db.station_count().unwrap_or(0),
                date = db.version().unwrap_or_default().get(..10).unwrap_or("")
            )
        })
    });
    dlg.set_db_info(info.unwrap_or_default().into());
}

/// Texts of the about window that do not come from `@tr()`.
fn about_texts(dlg: &AboutDialog) {
    about_database(dlg);
    // the answer to a check was in the previous language: offer a new one
    dlg.set_update_text("".into());
}

fn open_about(main: Weak<MainWindow>) {
    let Ok(dlg) = AboutDialog::new() else { return };
    dress!(dlg);
    dlg.set_version(radiopyra_app::app_update::app_version().into());
    about_texts(&dlg);
    dlg.on_open_site(|| {
        let _ = open::that_detached(crate::i18n::language().home_page());
    });
    let notice = licenses_file();
    dlg.set_has_licenses(notice.is_some());
    dlg.on_open_licenses(move || {
        if let Some(f) = &notice {
            let _ = open::that_detached(f);
        }
    });
    dlg.on_close_clicked({
        let dw = dlg.as_weak();
        move || {
            if let Some(d) = dw.upgrade() {
                let _ = d.hide();
            }
        }
    });
    dlg.on_check_update({
        let dw = dlg.as_weak();
        move || {
            let Some(d) = dw.upgrade() else { return };
            d.set_update_text(crate::tr!("Sprawdzanie…").into());
            let dw = dw.clone();
            crate::updater::check_now(main.clone(), move |text| {
                if let Some(d) = dw.upgrade() {
                    d.set_update_text(text.into());
                }
            });
        }
    });
    animate_pyra(&dlg);
    let _ = dlg.show();
    ABOUT_DLG.with(|d| *d.borrow_mut() = Some(dlg));
}

/// Keep the pyra of the about window moving (25 fps) while it is open; it
/// bounces to the bass of the station playing and laughs when clicked.
fn animate_pyra(dlg: &AboutDialog) {
    use std::cell::Cell;
    use std::rc::Rc;
    use std::time::{Duration, Instant};
    let opened = Instant::now();
    let poked: Rc<Cell<Option<Instant>>> = Rc::default();
    dlg.on_poke({
        let poked = poked.clone();
        move || poked.set(Some(Instant::now()))
    });
    if let Some(img) = crate::pyra::frame(0.0, None, 0.0) {
        dlg.set_pyra(img);
    }
    let timer = Rc::new(slint::Timer::default());
    let dw = dlg.as_weak();
    let own = timer.clone();
    // usual loudness of the bass, to tell a beat from a loud song
    let mut usual = 0.0f32;
    timer.start(
        slint::TimerMode::Repeated,
        Duration::from_millis(40),
        move || {
            let since = opened.elapsed().as_secs_f32();
            let Some(d) = dw
                .upgrade()
                .filter(|d| since < 1.0 || d.window().is_visible())
            else {
                own.stop(); // closed; the next opening starts a new timer
                return;
            };
            let bass = STATE.with(|s| {
                let s = s.borrow();
                let low = s.analyzer.levels.get(..3).unwrap_or_default();
                low.iter().sum::<f32>() / low.len().max(1) as f32
            });
            usual += (bass - usual) * 0.03;
            let beat = ((bass - usual) * 5.0).clamp(0.0, 1.0);
            let poked = poked.get().map(|p| p.elapsed().as_secs_f32());
            if let Some(img) = crate::pyra::frame(since, poked, beat) {
                d.set_pyra(img);
            }
        },
    );
}

/// The third-party notice installed with the program: `licenses\` next to
/// the exe (Windows), `Contents/Resources/licenses` (macOS) or
/// `usr/share/doc/radiopyra` (AppImage, Linux packages).
fn licenses_file() -> Option<std::path::PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    [
        dir.join("licenses"),
        dir.join("../Resources/licenses"),
        dir.join("../share/doc/radiopyra"),
    ]
    .into_iter()
    .map(|d| d.join("THIRD-PARTY.txt"))
    .find(|f| f.is_file())
}

fn query_encode(text: &str) -> String {
    let mut out = String::new();
    for b in text.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}
