//! RadioPyra desktop application (Slint UI).
//!
//! Classic RadioSure-style window: search, browse all stations, play with
//! the in-process FFmpeg decoder, spectrum, buffer, volume/mute, prev/next,
//! compact mode, clipboard, station home page link.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod appid;
mod autostart;
mod covers;
mod dialogs;
mod hotkeys;
mod i18n;
mod instance;
mod languages;
mod logos;
mod media;
mod proxy_settings;
mod pyra;
mod search;
mod spectrum_image;
mod stations_model;
mod titlebar;
mod trouble;
mod updater;

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use radiopyra_app::piwnica::{self, Piwnica};
use radiopyra_app::{library, paths};
use radiopyra_engine::error::ErrorKind;
use radiopyra_engine::icy::CodePage;
use radiopyra_engine::player::{self, PlayerEvent, PlayerHandle, PlayerOptions, RecordError};
use radiopyra_engine::spectrum::Analyzer;
use radiopyra_stations::db::StationDb;
use radiopyra_stations::model::Station;
use radiopyra_stations::update::UpdateOutcome;
use slint::{ComponentHandle, ModelRc, SharedString, Timer, TimerMode, VecModel, Weak};

use stations_model::StationsModel;
use titlebar::Notice;

slint::include_modules!();

const BANDS: usize = 24;
/// Crossfade length unless set in the options (spec F2.3: 0.5–5 s).
pub(crate) const CROSSFADE_DEFAULT_MS: i32 = 1500;
const MAX_SONGS: usize = radiopyra_app::piwnica::MAX_SONGS as usize;

pub(crate) struct AppState {
    db: Option<Rc<StationDb>>,
    model: Option<Rc<StationsModel>>,
    player: Option<PlayerHandle>,
    current: Option<Station>,
    /// Row of the current station in the current result list, if known.
    current_row: Option<usize>,
    volume: f32,
    muted: bool,
    playing_since: Option<Instant>,
    /// When the current recording began (for its time on the status line).
    recording_since: Option<Instant>,
    /// Rotating top line: index into [home page, station, track].
    rotate_step: usize,
    pub(crate) analyzer: Analyzer,
    last_frame: Instant,
    /// From the command line: search text and whether to play the first hit.
    startup: Option<(String, bool)>,
    /// `--station <name|uuid>` given at start, played once the database is in.
    startup_station: Option<String>,
    piwnica: Option<Piwnica>,
    favs: Rc<RefCell<HashSet<String>>>,
    /// URLs of favourites that are not in the station database.
    gone: Rc<RefCell<HashSet<String>>>,
    /// Address of the station that could not be played just now.
    silent: Option<String>,
    favorites: Vec<Station>,
    history: Vec<Station>,
    current_url: Option<String>,
    /// Last saved snapshot of window settings, to save only on change.
    saved_settings: String,
    autoplay: bool,
    /// Titles heard in this session: (time, title, station).
    /// Song history: (played at, Unix seconds; title; station), oldest first.
    pub(crate) songs: Vec<(i64, String, String)>,
    /// Sleep timer: when to stop, and the chosen length in minutes.
    sleep_deadline: Option<Instant>,
    /// Sleep timer "after the current song": stop at the next title change.
    sleep_after_track: bool,
    /// Auto-reconnect: attempts so far, and whether one is scheduled.
    retry: usize,
    reconnect_pending: bool,
    /// The station is expected to play soon though it has not yet: started
    /// with the program, perhaps before the network was ready.
    patient: bool,
    /// The current station has played at least once since it was chosen.
    played_ok: bool,
    /// `--record` / `--record-track`: start recording once playback starts.
    record_on_start: Option<bool>,
    /// The same for the current station: recording was asked for while it
    /// was connecting, or broken off with the connection.
    record_when_playing: Option<bool>,
    /// Muted automatically because the session was locked.
    lock_muted: bool,
    /// Crossfade: the previous station keeps playing until the new one
    /// starts, then fades out over `fade_len`.
    fading_out: Option<PlayerHandle>,
    fade_start: Option<Instant>,
    /// Length of the running crossfade.
    fade_len: Duration,
    /// A newer RadioPyra release, once radiopyra.com has announced one.
    new_release: Option<radiopyra_app::app_update::Release>,
    /// Link of the rotating top line while it shows one.
    rotated_link: Option<String>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            db: None,
            model: None,
            player: None,
            current: None,
            current_row: None,
            volume: 0.7,
            muted: false,
            playing_since: None,
            recording_since: None,
            rotate_step: 0,
            new_release: None,
            rotated_link: None,
            analyzer: Analyzer::new(BANDS),
            last_frame: Instant::now(),
            startup: None,
            startup_station: None,
            piwnica: None,
            favs: Rc::new(RefCell::new(HashSet::new())),
            gone: Rc::new(RefCell::new(HashSet::new())),
            silent: None,
            favorites: Vec::new(),
            history: Vec::new(),
            current_url: None,
            saved_settings: String::new(),
            autoplay: true,
            songs: Vec::new(),
            sleep_deadline: None,
            sleep_after_track: false,
            retry: 0,
            reconnect_pending: false,
            played_ok: false,
            record_on_start: None,
            record_when_playing: None,
            patient: false,
            lock_muted: false,
            fading_out: None,
            fade_start: None,
            fade_len: Duration::from_millis(CROSSFADE_DEFAULT_MS as u64),
        }
    }
}

thread_local! {
    static TRAY: RefCell<Option<PyraTray>> = const { RefCell::new(None) };
    static HOTKEYS: RefCell<Option<hotkeys::Hotkeys>> = const { RefCell::new(None) };
    /// The cover found for a track title (shown in the window and in the
    /// system's media panel).
    static COVER: RefCell<Option<(String, std::path::PathBuf)>> = const { RefCell::new(None) };
    pub(crate) static STATE: RefCell<AppState> = RefCell::new(AppState::default());
}

/// Incremented on every play/stop; events from an older player are ignored.
static GENERATION: AtomicU64 = AtomicU64::new(0);

/// With `RADIOPYRA_TIMING` set, print how long the start took until
/// `what` (measuring spec chapter 4: start to a ready window).
fn startup_mark(what: &str) {
    static START: OnceLock<Instant> = OnceLock::new();
    static ENABLED: OnceLock<bool> = OnceLock::new();
    let start = *START.get_or_init(Instant::now);
    if *ENABLED.get_or_init(|| std::env::var_os("RADIOPYRA_TIMING").is_some()) {
        eprintln!("timing: {what} after {} ms", start.elapsed().as_millis());
    }
}

fn main() -> Result<(), slint::PlatformError> {
    startup_mark("main");
    // before any thread: may set an environment variable
    radiopyra_engine::output::prepare_environment();
    radiopyra_app::log::init(&paths::data_dir());
    radiopyra_engine::decode_lib::on_abort(radiopyra_app::log::error);
    // a copy is running already: hand it our command line and quit
    let cli: Vec<String> = std::env::args().skip(1).collect();
    if !cli.iter().any(|a| a == "--new-instance") && instance::forward(&cli) {
        return Ok(());
    }
    // nothing to close (e.g. the uninstaller asks a copy to quit)
    if cli.iter().any(|a| a == "--quit") {
        return Ok(());
    }
    // before the first window: the system's media panel names the app by it
    appid::register();
    let ui = MainWindow::new()?;
    languages::add_fonts();
    let dir = paths::db_dir();
    STATE.with(|s| s.borrow_mut().startup = parse_args());
    // --station <name|uuid>: played instead of the last station
    if let Some(name) = cli
        .iter()
        .position(|a| a == "--station")
        .and_then(|i| cli.get(i + 1))
    {
        STATE.with(|s| s.borrow_mut().startup_station = Some(name.clone()));
    }
    open_piwnica(&ui);
    dialogs::wire(&ui);
    let single = STATE.with(|s| {
        s.borrow()
            .piwnica
            .as_ref()
            .is_none_or(|p| p.get_bool("single_instance", true))
    });
    if single {
        let weak = ui.as_weak();
        instance::listen(move |args| {
            let _ = weak.upgrade_in_event_loop(move |ui| remote_command(&ui, &args));
        });
    }
    if std::env::args().any(|a| a == "--compact") {
        ui.set_compact(true);
    }
    // --theme auto|light|dark (the menu Okno → Motyw does the same)
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--theme") {
        let mode = match args.get(i + 1).map(String::as_str) {
            Some("light") => 1,
            Some("dark") => 2,
            _ => 0,
        };
        ui.invoke_apply_theme(mode);
    }

    ui.set_spectrum(spectrum_image::render(
        &[0.0; BANDS],
        &[0.0; BANDS],
        ui.window().scale_factor(),
    ));

    wire_callbacks(&ui);
    wire_m3(&ui);
    wire_filters(&ui);
    // --record / --record-track: record once playing; --sleep <minutes>
    STATE.with(|s| {
        s.borrow_mut().record_on_start = if args.iter().any(|a| a == "--record-track") {
            Some(true)
        } else if args.iter().any(|a| a == "--record") {
            Some(false)
        } else {
            None
        }
    });
    if let Some(i) = args
        .iter()
        .position(|a| a == "--sleep" || a == "--duration")
        && let Some(m) = args.get(i + 1).and_then(|m| m.parse::<i32>().ok())
    {
        set_sleep(&ui, m);
    }

    // Spectrum, buffer and volume fades: 20 fps while the window shows them
    // (one spectrum image per frame, spectrum_image.rs). Minimised or in the
    // tray, the timer only looks twice a second whether that has changed.
    let frame_timer = Rc::new(Timer::default());
    {
        let weak = ui.as_weak();
        let fps: u64 = std::env::var("RADIOPYRA_FPS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(20);
        // fps 0 = no spectrum (measurement)
        let fast = Duration::from_millis(1000u64.checked_div(fps).unwrap_or(3_600_000));
        let idle = Duration::from_millis(500).max(fast);
        let timer = Rc::downgrade(&frame_timer);
        frame_timer.start(TimerMode::Repeated, fast, move || {
            let Some(ui) = weak.upgrade() else { return };
            let wanted = if on_frame(&ui) { fast } else { idle };
            if let Some(t) = timer.upgrade()
                && t.interval() != wanted
            {
                t.set_interval(wanted);
            }
        });
    }
    // 1 s: play time and the rotating info line.
    let slow_timer = Timer::default();
    {
        let weak = ui.as_weak();
        slow_timer.start(TimerMode::Repeated, Duration::from_secs(1), move || {
            if let Some(ui) = weak.upgrade() {
                on_second(&ui);
            }
        });
    }

    update_info_line(&ui);
    // --url <address>: play a stream that is not in the database
    let start_url = args
        .iter()
        .position(|a| a == "--url")
        .and_then(|i| args.get(i + 1))
        .filter(|u| u.starts_with("http://") || u.starts_with("https://"))
        .cloned();
    if start_url.is_some() {
        STATE.with(|s| s.borrow_mut().autoplay = false);
    }
    load_database(&ui, dir);
    watch_app_updates(&ui);
    if let Some(url) = start_url {
        let st = Station {
            name: url.clone(),
            url: url.clone(),
            ..Default::default()
        };
        play(&ui, st, url, None);
    }
    // developer aid: open a dialog at start (--open options|about|details|new)
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--open") {
        match args.get(i + 1).map(String::as_str) {
            Some(o) if o.starts_with("options") => ui.invoke_open_options(),
            Some("about") => ui.invoke_open_about(),
            Some("details") => ui.invoke_show_details(0),
            Some("new") => ui.invoke_new_station(),
            Some("songs") => ui.invoke_show_songs(),
            #[cfg(debug_assertions)]
            Some("update-example") => updater::open_example(ui.as_weak()),
            #[cfg(debug_assertions)]
            Some("update-notice") => updater::announce_example(ui.as_weak()),
            Some("update") => updater::check_now(ui.as_weak(), |text| println!("{text}")),
            Some("eq") => ui.invoke_open_eq(),
            Some("favmenu") => ui.invoke_request_menu(0),
            _ => {}
        }
    }
    create_tray(&ui);
    titlebar::start_modal_timer_pump();
    HOTKEYS.with(|h| *h.borrow_mut() = hotkeys::Hotkeys::new());
    configure_hotkeys();
    let hotkey_timer = Timer::default();
    {
        let weak = ui.as_weak();
        hotkey_timer.start(TimerMode::Repeated, Duration::from_millis(80), move || {
            let actions =
                HOTKEYS.with(|h| h.borrow().as_ref().map(|h| h.poll()).unwrap_or_default());
            if let Some(ui) = weak.upgrade() {
                for a in actions {
                    hotkey_action(&ui, a);
                }
                if media::tick(ui.window()) {
                    // the panel takes the media keys now
                    configure_hotkeys();
                }
                for c in media::poll() {
                    media_command(&ui, c);
                }
                sync_media(&ui);
            }
        });
    }
    ui.window().on_close_requested({
        let weak = ui.as_weak();
        move || {
            if let Some(ui) = weak.upgrade() {
                ui.invoke_quit();
            }
            slint::CloseRequestResponse::HideWindow
        }
    });
    accept_dropped_files(&ui);
    restore_window_position(&ui);
    ui.show()?;
    startup_mark("window shown");
    hook_context_menus(&ui);
    // first start: language, RadioSure import, recordings, privacy
    if STATE.with(|s| {
        s.borrow()
            .piwnica
            .as_ref()
            .is_some_and(|p| p.get("initialized").is_none())
    }) {
        // from the running event loop: windows shown before it starts appear
        // in reverse order, and the wizard would hide behind this one
        let weak = ui.as_weak();
        let _ = slint::invoke_from_event_loop(move || dialogs::open_welcome(weak));
    }
    if args.iter().any(|a| a == "--hidden") {
        hide_to_tray(&ui);
    }
    // keeps running while the window is hidden in the tray
    slint::run_event_loop_until_quit()
}

thread_local! {
    static MENU_BUSY: Cell<bool> = const { Cell::new(false) };
    /// Which button menu closed last, and when (see `on_request_menu`).
    static MENU_CLOSED: Cell<Option<(i32, Instant)>> = const { Cell::new(None) };
}

/// Show a native menu: the spectrum first switches to the pixel pyra and gets
/// a frame painted, then the menu opens outside winit's event handler (on
/// Windows `show` returns once the menu is closed).
fn open_menu(ui: &MainWindow, show: impl FnOnce(&MainWindow) + 'static) {
    if MENU_BUSY.with(|b| b.replace(true)) {
        return;
    }
    ui.set_menu_open(true);
    let weak = ui.as_weak();
    titlebar::run_outside_event_after(60, move || {
        if let Some(ui) = weak.upgrade() {
            show(&ui);
            ui.set_menu_open(false);
        }
        MENU_BUSY.with(|b| b.set(false));
    });
}

/// Right-click menus (window, station list) go through [`open_menu`] too:
/// the click is taken from Windows and replayed to Slint afterwards.
fn hook_context_menus(ui: &MainWindow) {
    let weak = ui.as_weak();
    let on_right: Rc<dyn Fn(f32, f32)> = Rc::new(move |x, y| {
        let Some(ui) = weak.upgrade() else { return };
        let scale = ui.window().scale_factor();
        let position = slint::LogicalPosition::new(x / scale, y / scale);
        languages::refresh_menu(&ui);
        open_menu(&ui, move |ui| {
            use slint::platform::{PointerEventButton, WindowEvent};
            let button = PointerEventButton::Right;
            ui.window()
                .dispatch_event(WindowEvent::PointerPressed { position, button });
            ui.window()
                .dispatch_event(WindowEvent::PointerReleased { position, button });
        });
    });
    // the native window appears once the event loop runs: retry until then
    let weak = ui.as_weak();
    let timer = Rc::new(Timer::default());
    let keep = timer.clone();
    timer.start(TimerMode::Repeated, Duration::from_millis(50), move || {
        let Some(ui) = weak.upgrade() else { return };
        if titlebar::hook_right_click(ui.window(), on_right.clone()) {
            keep.stop();
        }
    });
}

fn wire_callbacks(ui: &MainWindow) {
    ui.on_search({
        let weak = ui.as_weak();
        move |text| {
            LIST_USED.set(Some(Instant::now()));
            if let Some(ui) = weak.upgrade() {
                set_results(&ui, &text);
            }
        }
    });

    ui.on_select_row({
        let weak = ui.as_weak();
        move |row| {
            LIST_USED.set(Some(Instant::now()));
            if let Some(ui) = weak.upgrade() {
                let st = station_at(row);
                if !ui.get_playing() {
                    ui.set_badge_text(st.as_ref().map(badge).unwrap_or_default().into());
                }
            }
        }
    });

    ui.on_play_row({
        let weak = ui.as_weak();
        move |row| {
            if let (Some(st), Some(ui)) = (station_at(row), weak.upgrade()) {
                let url = st.url.clone();
                play(&ui, st, url, Some(row.max(0) as usize));
            }
        }
    });

    ui.on_play_row_alt({
        let weak = ui.as_weak();
        move |row| {
            if let (Some(st), Some(ui)) = (station_at(row), weak.upgrade())
                && let Some(alt) = st.url_alt.clone()
            {
                play(&ui, st, alt, Some(row.max(0) as usize));
            }
        }
    });

    ui.on_toggle_play({
        let weak = ui.as_weak();
        move || {
            let Some(ui) = weak.upgrade() else { return };
            if ui.get_playing() {
                stop(&ui);
                return;
            }
            let sel = ui.get_selected();
            let (st, row) = STATE.with(|s| {
                let s = s.borrow();
                match (&s.current, sel) {
                    (Some(c), _) => (Some(c.clone()), s.current_row),
                    (None, r) => (
                        s.model.as_ref().and_then(|m| m.station(r.max(0) as usize)),
                        Some(r.max(0) as usize),
                    ),
                }
            });
            if let Some(st) = st {
                let url = st.url.clone();
                play(&ui, st, url, row);
            }
        }
    });

    ui.on_prev({
        let weak = ui.as_weak();
        move || {
            if let Some(ui) = weak.upgrade() {
                step_station(&ui, -1);
            }
        }
    });
    ui.on_next({
        let weak = ui.as_weak();
        move || {
            if let Some(ui) = weak.upgrade() {
                step_station(&ui, 1);
            }
        }
    });

    ui.on_toggle_mute({
        let weak = ui.as_weak();
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let muted = STATE.with(|s| {
                let mut s = s.borrow_mut();
                s.muted = !s.muted;
                let gain = if s.muted { 0.0 } else { perceptual(s.volume) };
                if let Some(p) = &s.player {
                    p.set_volume(gain);
                }
                s.muted
            });
            ui.set_muted(muted);
        }
    });

    ui.on_volume_changed({
        let weak = ui.as_weak();
        move |v| {
            let unmuted = STATE.with(|s| {
                let mut s = s.borrow_mut();
                s.volume = v;
                let was_muted = s.muted;
                s.muted = false;
                if let Some(p) = &s.player {
                    p.set_volume(perceptual(v));
                }
                was_muted
            });
            if unmuted && let Some(ui) = weak.upgrade() {
                ui.set_muted(false);
            }
        }
    });

    let weak = ui.as_weak();
    ui.on_open_update(move || {
        let release = STATE.with(|s| s.borrow().new_release.clone());
        if let Some(release) = release {
            updater::open(weak.clone(), release);
        }
    });

    ui.on_open_link(|| {
        if let Some(url) = STATE.with(|s| s.borrow().rotated_link.clone())
            && (url.starts_with("http://") || url.starts_with("https://"))
        {
            let _ = open::that_detached(url);
        }
    });

    ui.on_copy_url(|| {
        if let Some(url) = STATE.with(|s| s.borrow().current.as_ref().map(|c| c.url.clone())) {
            set_clipboard(&url);
        }
    });

    ui.on_copy_title({
        let weak = ui.as_weak();
        move || {
            if let Some(ui) = weak.upgrade() {
                let t = ui.get_track_title();
                if !t.is_empty() {
                    set_clipboard(&t);
                }
            }
        }
    });

    ui.on_play_clipboard({
        let weak = ui.as_weak();
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let text = arboard::Clipboard::new()
                .and_then(|mut c| c.get_text())
                .unwrap_or_default();
            let url = text.trim().to_string();
            if url.starts_with("http://") || url.starts_with("https://") {
                let st = Station {
                    name: url.clone(),
                    url: url.clone(),
                    ..Default::default()
                };
                play(&ui, st, url, None);
            } else {
                ui.set_status_text(crate::tr!("Schowek nie zawiera adresu http(s)").into());
            }
        }
    });

    ui.on_cover_view_changed({
        let weak = ui.as_weak();
        move || {
            let Some(ui) = weak.upgrade() else { return };
            STATE.with(|s| {
                if let Some(p) = &s.borrow().piwnica {
                    let _ = p.set("cover_view", if ui.get_cover_view() { "1" } else { "0" });
                }
            });
            if ui.get_cover_view() && !ui.get_has_cover() {
                request_cover(&ui, &ui.get_track_title());
            }
        }
    });
    ui.on_request_menu({
        let weak = ui.as_weak();
        move |which| {
            // Clicking the button of an open menu closes the menu, and Windows
            // then passes the click on to the button: don't reopen it, so the
            // button toggles its menu.
            let just_closed = MENU_CLOSED
                .with(|c| c.take())
                .is_some_and(|(w, at)| w == which && at.elapsed() < Duration::from_millis(500));
            if just_closed {
                return;
            }
            if let Some(ui) = weak.upgrade() {
                open_menu(&ui, move |ui| {
                    ui.invoke_show_menu(which);
                    MENU_CLOSED.with(|c| c.set(Some((which, Instant::now()))));
                });
            }
        }
    });
    // header click: sort by that column, again = reverse, third time = off
    ui.on_sort_by({
        let weak = ui.as_weak();
        move |col| {
            let Some(ui) = weak.upgrade() else { return };
            if ui.get_sort_column() != col {
                ui.set_sort_column(col);
                ui.set_sort_descending(false);
            } else if !ui.get_sort_descending() {
                ui.set_sort_descending(true);
            } else {
                ui.set_sort_column(-1);
                ui.set_sort_descending(false);
            }
            set_results(&ui, &ui.get_search_text());
        }
    });
    ui.on_set_eq({
        let weak = ui.as_weak();
        move |preset| {
            let Some(ui) = weak.upgrade() else { return };
            set_eq(&ui, preset);
            STATE.with(|s| {
                if let Some(p) = &s.borrow().piwnica {
                    let _ = p.set("eq", &ui.get_eq_preset().to_string());
                }
            });
        }
    });
    ui.on_set_language({
        let weak = ui.as_weak();
        move |choice| {
            let Some(ui) = weak.upgrade() else { return };
            if languages::choose(&ui, &choice) {
                language_changed(&ui);
                STATE.with(|s| {
                    if let Some(p) = &s.borrow().piwnica {
                        let _ = p.set("language", &languages::chosen());
                    }
                });
            }
        }
    });
    ui.on_open_translations_folder({
        let weak = ui.as_weak();
        move || {
            if let Some(ui) = weak.upgrade() {
                languages::open_folder(&ui);
            }
        }
    });
    ui.on_quit({
        let weak = ui.as_weak();
        move || {
            if let Some(ui) = weak.upgrade() {
                save_settings_if_changed(&ui);
                finish_recording(&ui); // flush the file before exiting
                let _ = ui.hide();
            }
            STATE.with(|s| {
                if let Some(p) = s.borrow_mut().player.take() {
                    p.cancel();
                }
            });
            // remove the tray icon now, or Windows leaves a ghost behind
            if let Some(t) = TRAY.with(|t| t.borrow_mut().take()) {
                t.set_shown(false);
                drop(t);
            }
            let _ = slint::quit_event_loop();
        }
    });

    ui.on_play_favorite({
        let weak = ui.as_weak();
        move |i| {
            let st = STATE.with(|s| s.borrow().favorites.get(i as usize).cloned());
            if let (Some(st), Some(ui)) = (st, weak.upgrade()) {
                let url = st.url.clone();
                play(&ui, st, url, None);
            }
        }
    });
    ui.on_move_favorite({
        let weak = ui.as_weak();
        move |up| {
            let Some(ui) = weak.upgrade() else { return };
            STATE.with(|s| {
                let s = s.borrow();
                if let (Some(p), Some(c)) = (&s.piwnica, &s.current) {
                    let _ = p.move_favorite(&c.url, up);
                }
            });
            refresh_lists(&ui);
        }
    });
    ui.on_clear_history({
        let weak = ui.as_weak();
        move || {
            let Some(ui) = weak.upgrade() else { return };
            STATE.with(|s| {
                if let Some(p) = &s.borrow().piwnica {
                    let _ = p.clear_history();
                }
            });
            refresh_lists(&ui);
        }
    });
    ui.on_play_history({
        let weak = ui.as_weak();
        move |i| {
            let st = STATE.with(|s| s.borrow().history.get(i as usize).cloned());
            if let (Some(st), Some(ui)) = (st, weak.upgrade()) {
                let url = st.url.clone();
                play(&ui, st, url, None);
            }
        }
    });
    ui.on_toggle_favorite_current({
        let weak = ui.as_weak();
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let remove = STATE.with(|s| {
                let s = s.borrow();
                let (p, c) = (s.piwnica.as_ref()?, s.current.as_ref()?);
                if p.is_favorite(&c.url) {
                    return Some(c.clone());
                }
                let _ = p.add_favorite(c);
                if s.playing_since.is_some() {
                    let _ = p.favorite_heard(&c.url);
                }
                None
            });
            match remove {
                Some(station) => remove_favorite(&ui, &station),
                None => refresh_lists(&ui),
            }
        }
    });
    ui.on_set_fav_group({
        let weak = ui.as_weak();
        move |group| {
            if let Some(ui) = weak.upgrade() {
                set_current_fav_group(&ui, &group);
            }
        }
    });
    ui.on_new_fav_group({
        let weak = ui.as_weak();
        move || dialogs::open_group_dialog(weak.clone())
    });
    ui.on_add_favorite_row({
        let weak = ui.as_weak();
        move |row| {
            let Some(ui) = weak.upgrade() else { return };
            if let Some(st) = station_at(row) {
                STATE.with(|s| {
                    if let Some(p) = &s.borrow().piwnica {
                        let _ = p.add_favorite(&st);
                    }
                });
                refresh_lists(&ui);
            }
        }
    });
    ui.on_remove_favorite_row({
        let weak = ui.as_weak();
        move |row| {
            let Some(ui) = weak.upgrade() else { return };
            if let Some(st) = station_at(row) {
                remove_favorite(&ui, &st);
            }
        }
    });
    ui.on_pick_search({
        let weak = ui.as_weak();
        move |text| {
            if let Some(ui) = weak.upgrade() {
                ui.set_search_text(text.clone());
                ui.set_selected(-1);
                set_results(&ui, &text);
            }
        }
    });
    ui.on_play_source({
        let weak = ui.as_weak();
        move |i| {
            let Some(ui) = weak.upgrade() else { return };
            let (st, row) = STATE.with(|s| {
                let s = s.borrow();
                (s.current.clone(), s.current_row)
            });
            if let Some(st) = st {
                let url = if i == 0 {
                    Some(st.url.clone())
                } else {
                    st.url_alt.clone()
                };
                if let Some(url) = url {
                    play(&ui, st, url, row);
                }
            }
        }
    });
}

/// Open `piwnica.pyra`, import from RadioSure on the very first start, and
/// apply the saved settings.
fn open_piwnica(ui: &MainWindow) {
    let path = paths::data_dir().join(piwnica::FILE);
    let p = match Piwnica::open(&path) {
        Ok(p) => p,
        Err(e) => {
            ui.set_status_text(crate::tr!("Błąd danych użytkownika: {e}", e = e).into());
            return;
        }
    };
    let args: Vec<String> = std::env::args().collect();
    let asked = args
        .iter()
        .position(|a| a == "--lang")
        .and_then(|i| args.get(i + 1));
    let saved = p.get("language");
    if let Some(instead) = languages::start(asked.map(String::as_str), saved.as_deref()) {
        let _ = p.set("language", &instead);
    }
    languages::fill_menu(ui);
    language_changed(ui);
    // own equalizer gains, "g1,g2,g3,g4,g5" in dB (F2.9)
    if let Some(text) = p.get("eq_custom") {
        let mut g = [0.0f32; 5];
        for (slot, v) in g.iter_mut().zip(text.split(',')) {
            *slot = v.trim().parse().unwrap_or(0.0);
        }
        radiopyra_engine::eq::set_custom(g);
    }
    set_eq(ui, p.get_i32("eq", 0));
    ui.set_cover_view(p.get_bool("cover_view", false));
    restore_columns(ui, &p);
    ui.set_volume(p.get_f32("volume", 0.7));
    ui.set_compact(p.get_bool("compact", false));
    ui.set_on_top(p.get_bool("on_top", false));
    ui.invoke_apply_theme(p.get_i32("theme", 0));
    // the first start after an update goes on as the old version left off
    let updated = updater::just_updated(&p);
    let mut autoplay = p.get_bool("autoplay", true);
    if let Some(playing) = p.get("resume_after_update").filter(|r| !r.is_empty()) {
        if updated.is_some() {
            autoplay = playing == "1";
        }
        let _ = p.set("resume_after_update", "");
    }
    if let Some(version) = updated {
        // once the tray icon is there
        Timer::single_shot(Duration::from_secs(2), move || {
            titlebar::tray_notify(
                "RadioPyra",
                &tr!("Zaktualizowano do wersji {v}.", v = version),
                Notice::Other,
            );
        });
    }
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.volume = p.get_f32("volume", 0.7);
        // --station picks the station instead
        s.autoplay = autoplay && s.startup_station.is_none();
        s.songs = p.songs().unwrap_or_default();
        proxy_settings::start(&p);
        s.piwnica = Some(p);
    });
    refresh_lists(ui);
    let snapshot = settings_snapshot(ui);
    STATE.with(|s| s.borrow_mut().saved_settings = snapshot);
}

/// "Imported from RadioSure: ..." for the status line and the dialog.
pub(crate) fn radiosure_import_message(f: usize, h: usize, o: usize) -> String {
    if o == 0 {
        crate::tr!(
            "Zaimportowano z RadioSure: {f} ulubionych, {h} w historii",
            f = f,
            h = h
        )
    } else {
        crate::tr!(
            "Zaimportowano z RadioSure: {f} ulubionych, {h} w historii, {o} własnych stacji",
            f = f,
            h = h,
            o = o
        )
    }
}

/// RadioSure's own stations (`mystations.rsd`) next to its `RadioSure.xml`
/// or in its `Stations` folder. Returns how many were imported.
pub(crate) fn import_radiosure_own(p: &Piwnica, xml_path: &std::path::Path) -> usize {
    let Some(dir) = xml_path.parent() else {
        return 0;
    };
    [
        dir.join("mystations.rsd"),
        dir.join("Stations").join("mystations.rsd"),
    ]
    .iter()
    .find_map(|f| std::fs::read(f).ok())
    .and_then(|b| p.import_radiosure_own(&String::from_utf8_lossy(&b)).ok())
    .unwrap_or(0)
}

/// The old RadioSure keeps its settings next to the program, usually in
/// `%LOCALAPPDATA%\RadioSure`. Only the user's own local file is read.
pub(crate) fn radiosure_xml_path() -> Option<std::path::PathBuf> {
    let mut candidates = Vec::new();
    if let Some(d) = std::env::var_os("LOCALAPPDATA") {
        candidates.push(
            std::path::PathBuf::from(d)
                .join("RadioSure")
                .join("RadioSure.xml"),
        );
    }
    candidates.push(std::path::PathBuf::from(
        r"C:\Program Files (x86)\RadioSure\RadioSure.xml",
    ));
    candidates.into_iter().find(|p| p.exists())
}

/// Choose an equalizer preset (applies to the playing station at once).
fn set_eq(ui: &MainWindow, preset: i32) {
    let i = usize::try_from(preset).unwrap_or(0);
    radiopyra_engine::eq::set_preset(i);
    ui.set_eq_preset(radiopyra_engine::eq::preset() as i32);
}

/// The interface has another language now. `@tr()` texts of the windows
/// follow by themselves; here are the font and the texts set from Rust.
fn language_changed(ui: &MainWindow) {
    ui.global::<Theme>()
        .set_font_family(i18n::language().font_family().into());
    if !ui.get_playing() {
        ui.set_status_text(tr!("Zatrzymano").into());
    }
    update_info_line(ui);
    show_update_button(ui);
    refresh_lists(ui);
    update_filter_menus(ui);
    dialogs::sync_language();
}

fn settings_snapshot(ui: &MainWindow) -> String {
    format!(
        "{:.3}|{}|{}|{}|{:?}|{}|{}",
        ui.get_volume(),
        ui.get_compact(),
        ui.get_on_top(),
        ui.global::<Theme>().get_mode(),
        window_position(ui),
        column_widths(ui),
        sort_setting(ui),
    )
}

fn column_widths(ui: &MainWindow) -> String {
    format!(
        "{:.0},{:.0},{:.0},{:.0}",
        ui.get_col_name_w(),
        ui.get_col_country_w(),
        ui.get_col_tags_w(),
        ui.get_col_lang_w()
    )
}

fn sort_setting(ui: &MainWindow) -> String {
    format!(
        "{}{}",
        ui.get_sort_column(),
        if ui.get_sort_descending() { "d" } else { "" }
    )
}

/// Restore column widths from the settings; the sort always starts by name.
fn restore_columns(ui: &MainWindow, p: &Piwnica) {
    let w: Vec<f32> = p
        .get("columns")
        .unwrap_or_default()
        .split(',')
        .filter_map(|v| v.parse().ok())
        .collect();
    // only a complete set with the fixed total width is valid
    if w.len() == 4 && w.iter().all(|v| *v >= 30.0) && (w.iter().sum::<f32>() - 445.0).abs() < 2.0 {
        ui.set_col_name_w(w[0]);
        ui.set_col_country_w(w[1]);
        ui.set_col_tags_w(w[2]);
        ui.set_col_lang_w(w[3]);
    }
    // the list always starts sorted by name, A to Z
    ui.set_sort_column(0);
    ui.set_sort_descending(false);
}

/// The window's screen position, while it is shown normally (a minimised
/// window sits at -32000 on Windows and must not be remembered).
fn window_position(ui: &MainWindow) -> Option<(i32, i32)> {
    let w = ui.window();
    if !w.is_visible() || w.is_minimized() {
        return None;
    }
    let p = w.position();
    (p.x > -10000 && p.y > -10000).then_some((p.x, p.y))
}

/// Put the window where it was last time, if that place is still on a screen.
fn restore_window_position(ui: &MainWindow) {
    let pos = STATE.with(|s| {
        let s = s.borrow();
        let p = s.piwnica.as_ref()?;
        Some((
            p.get("win_x")?.parse::<i32>().ok()?,
            p.get("win_y")?.parse::<i32>().ok()?,
        ))
    });
    if let Some((x, y)) = pos
        && titlebar::point_on_screen(x + 60, y + 15)
    {
        ui.window().set_position(slint::PhysicalPosition::new(x, y));
    }
}

fn save_settings_if_changed(ui: &MainWindow) {
    let snap = settings_snapshot(ui);
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        if s.saved_settings == snap {
            return;
        }
        if let Some(p) = &s.piwnica {
            let _ = p.set("volume", &format!("{:.3}", ui.get_volume()));
            let _ = p.set("compact", if ui.get_compact() { "1" } else { "0" });
            let _ = p.set("on_top", if ui.get_on_top() { "1" } else { "0" });
            let _ = p.set("theme", &ui.global::<Theme>().get_mode().to_string());
            let _ = p.set("columns", &column_widths(ui));
            let _ = p.set("sort", &sort_setting(ui));
            if let Some((x, y)) = window_position(ui) {
                let _ = p.set("win_x", &x.to_string());
                let _ = p.set("win_y", &y.to_string());
            }
        }
        s.saved_settings = snap;
    });
}

/// Put the current station (a favourite) into a group ('' = no group).
pub(crate) fn set_current_fav_group(ui: &MainWindow, group: &str) {
    STATE.with(|s| {
        let s = s.borrow();
        if let (Some(p), Some(c)) = (&s.piwnica, &s.current) {
            let _ = p.set_favorite_group(&c.url, group);
        }
    });
    refresh_lists(ui);
}

/// Remove a favourite. One that is not in the station database may still
/// broadcast, so offer to try it first - unless it has just stayed silent.
fn remove_favorite(ui: &MainWindow, station: &Station) {
    let ask = STATE.with(|s| {
        let s = s.borrow();
        s.gone.borrow().contains(&station.url)
            && s.silent.as_ref() != Some(&station.url)
            && s.playing_since
                .is_none_or(|_| s.current.as_ref().is_none_or(|c| c.url != station.url))
    });
    if ask {
        dialogs::open_gone_dialog(ui, station.clone());
    } else {
        remove_favorite_now(ui, station);
    }
}

pub(crate) fn remove_favorite_now(ui: &MainWindow, station: &Station) {
    STATE.with(|s| {
        if let Some(p) = &s.borrow().piwnica {
            let _ = p.remove_favorite(&station.url);
        }
    });
    refresh_lists(ui);
    // the list may be showing the favourites
    if FILTERS.with(|f| f.borrow().only) == 1 {
        set_results(ui, &ui.get_search_text());
    }
}

/// The current station plays. If it is a favourite, it broadcasts, whatever
/// the station database says.
fn current_heard(ui: &MainWindow) {
    let was_gone = STATE.with(|s| {
        let s = s.borrow();
        let (Some(p), Some(c)) = (&s.piwnica, &s.current) else {
            return false;
        };
        matches!(p.favorite_heard(&c.url), Ok(true)) && s.gone.borrow().contains(&c.url)
    });
    if was_gone {
        refresh_lists(ui);
        ui.set_rotated_text(tr!("Ta stacja nadal nadaje – zostaje w ulubionych.").into());
        ui.set_rotated_is_link(false);
    }
}

/// Reload favourites, history and searches into the menus.
pub(crate) fn refresh_lists(ui: &MainWindow) {
    let (favs, hist, searches, current, playing_url, model) = STATE.with(|s| {
        let mut s = s.borrow_mut();
        let (favs, hist, searches, times) = match &s.piwnica {
            Some(p) => (
                p.favorites_grouped().unwrap_or_default(),
                p.history().unwrap_or_default(),
                p.searches().unwrap_or_default(),
                p.history_times().unwrap_or_default(),
            ),
            None => Default::default(),
        };
        *s.favs.borrow_mut() = favs.iter().map(|(_, f)| f.url.clone()).collect();
        s.favorites = favs.iter().map(|(_, f)| f.clone()).collect();
        s.history = hist.clone();
        (
            favs,
            (hist, times),
            searches,
            s.current.clone(),
            s.current_url.clone().unwrap_or_default(),
            s.model.clone(),
        )
    });
    let cur_url = current.as_ref().map(|c| c.url.clone()).unwrap_or_default();
    // favourites the station database does not (or no longer) have (F4.2)
    let gone: HashSet<String> = STATE.with(|s| {
        let s = s.borrow();
        let gone = s
            .piwnica
            .as_ref()
            .zip(s.db.as_ref())
            .and_then(|(p, db)| p.gone_favorites(db).ok())
            .unwrap_or_default();
        s.gone.borrow_mut().clone_from(&gone);
        gone
    });
    let entries = |list: &[Station]| -> ModelRc<MenuEntry> {
        ModelRc::new(VecModel::from(
            list.iter()
                .map(|st| MenuEntry {
                    title: st.name.as_str().into(),
                    checked: !cur_url.is_empty() && st.url == cur_url,
                    gone: gone.contains(&st.url),
                })
                .collect::<Vec<_>>(),
        ))
    };
    // ungrouped favourites at the top, each group as a submenu
    let loose: Vec<Station> = favs
        .iter()
        .take_while(|(g, _)| g.is_empty())
        .map(|(_, s)| s.clone())
        .collect();
    let mut groups: Vec<FavGroup> = Vec::new();
    let mut names: Vec<SharedString> = Vec::new();
    let mut i = loose.len();
    while i < favs.len() {
        let name = favs[i].0.clone();
        let members: Vec<Station> = favs[i..]
            .iter()
            .take_while(|(g, _)| *g == name)
            .map(|(_, s)| s.clone())
            .collect();
        groups.push(FavGroup {
            title: name.as_str().into(),
            first: i as i32,
            items: entries(&members),
        });
        names.push(name.as_str().into());
        i += members.len();
    }
    let current_group = favs
        .iter()
        .find(|(_, f)| !cur_url.is_empty() && f.url == cur_url)
        .map(|(g, _)| g.clone())
        .unwrap_or_default();
    let groups = ModelRc::new(VecModel::from(groups));
    ui.set_favorites(entries(&loose));
    ui.set_fav_groups(groups.clone());
    ui.set_group_names(ModelRc::new(VecModel::from(names)));
    ui.set_current_fav_group(current_group.into());
    TRAY.with(|t| {
        if let Some(t) = t.borrow().as_ref() {
            t.set_favorites(ui.get_favorites());
            t.set_fav_groups(groups);
        }
    });
    // all 50 stations of the history, each with when it was played
    let (hist, times) = hist;
    let today = chrono::Local::now().date_naive();
    ui.set_history(ModelRc::new(VecModel::from(
        hist.iter()
            .enumerate()
            .map(|(i, st)| {
                let when = times
                    .get(i)
                    .and_then(|t| chrono::DateTime::from_timestamp(*t, 0))
                    .map(|t| t.with_timezone(&chrono::Local))
                    .map(|t| {
                        if t.date_naive() == today {
                            t.format("%H:%M").to_string()
                        } else {
                            i18n::day_and_time(t)
                        }
                    })
                    .unwrap_or_default();
                MenuEntry {
                    title: format!("{}  ({when})", st.name).into(),
                    checked: !cur_url.is_empty() && st.url == cur_url,
                    gone: false,
                }
            })
            .collect::<Vec<_>>(),
    )));
    ui.set_searches(ModelRc::new(VecModel::from(
        searches
            .into_iter()
            .map(SharedString::from)
            .collect::<Vec<_>>(),
    )));
    ui.set_current_is_fav(!cur_url.is_empty() && favs.iter().any(|(_, f)| f.url == cur_url));
    let mut sources = Vec::new();
    if let Some(c) = &current {
        sources.push(MenuEntry {
            title: c.url.as_str().into(),
            checked: playing_url == c.url,
            gone: false,
        });
        if let Some(alt) = &c.url_alt {
            sources.push(MenuEntry {
                title: alt.as_str().into(),
                checked: playing_url == *alt,
                gone: false,
            });
        }
    }
    ui.set_sources(ModelRc::new(VecModel::from(sources)));
    if let Some(m) = model {
        m.refresh();
    }
}

fn set_clipboard(text: &str) {
    if let Ok(mut c) = arboard::Clipboard::new() {
        let _ = c.set_text(text.to_string());
    }
}

pub(crate) fn station_at(row: i32) -> Option<Station> {
    if row < 0 {
        return None;
    }
    STATE.with(|s| {
        s.borrow()
            .model
            .as_ref()
            .and_then(|m| m.station(row as usize))
    })
}

/// Slider position → gain. A squared curve sounds even across the range.
fn perceptual(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    v * v
}

fn badge(st: &Station) -> String {
    match (st.codec.as_deref(), st.bitrate) {
        (Some(c), Some(b)) => format!("{c}, {b} kbps"),
        (Some(c), None) => c.to_string(),
        (None, Some(b)) => format!("{b} kbps"),
        (None, None) => String::new(),
    }
}

fn step_station(ui: &MainWindow, delta: i64) {
    let (row, count) = STATE.with(|s| {
        let s = s.borrow();
        let count = s.model.as_ref().map(|m| m.count()).unwrap_or(0);
        let base = s
            .current_row
            .map(|r| r as i64)
            .unwrap_or(ui.get_selected() as i64);
        (base + delta, count as i64)
    });
    if count == 0 {
        return;
    }
    let row = row.rem_euclid(count) as i32;
    ui.set_selected(row);
    if let Some(st) = station_at(row) {
        let url = st.url.clone();
        play(ui, st, url, Some(row as usize));
    }
}

/// Levels, peaks and scale (bits) of a spectrum image.
type SpectrumKey = (Vec<f32>, Vec<f32>, u32);

thread_local! {
    /// What the spectrum image shown last was drawn from.
    static LAST_SPECTRUM: RefCell<Option<SpectrumKey>> = const { RefCell::new(None) };
}

/// One spectrum frame. Returns whether frames are needed now: the window
/// shows the spectrum, or a volume fade is running.
fn on_frame(ui: &MainWindow) -> bool {
    let fading = update_fades();
    let window = ui.window();
    if window.is_minimized() || !window.is_visible() {
        return fading;
    }
    let data = STATE.with(|s| {
        let mut s = s.borrow_mut();
        let now = Instant::now();
        let dt = (now - s.last_frame).as_secs_f32();
        s.last_frame = now;
        let playing = s.player.is_some();
        let (tap, buffer) = match &s.player {
            Some(p) => (Some(p.spectrum_tap()), p.buffer_percent()),
            None => (None, 0),
        };
        if let Some(tap) = tap {
            s.analyzer.update(&tap, dt);
        } else {
            // let the bars fall to zero after stopping
            let a = &mut s.analyzer;
            for v in a.levels.iter_mut().chain(a.peaks.iter_mut()) {
                *v = (*v - dt * 1.6).max(0.0);
            }
        }
        (
            s.analyzer.levels.clone(),
            s.analyzer.peaks.clone(),
            buffer,
            playing,
        )
    });
    let (lv, pk, buffer, playing) = data;
    ui.set_buffer_percent(buffer as i32);
    // nothing moves: keep the last image (no repaint)
    let still = !playing && lv.iter().chain(pk.iter()).all(|v| *v == 0.0);
    let scale = ui.window().scale_factor();
    let key = (lv, pk, scale.to_bits());
    let changed = LAST_SPECTRUM.with(|l| {
        let mut l = l.borrow_mut();
        let changed = l.as_ref() != Some(&key);
        if changed {
            *l = Some(key.clone());
        }
        changed
    });
    if changed && !(still && ui.get_compact()) {
        ui.set_spectrum(spectrum_image::render(&key.0, &key.1, scale));
    }
    true
}

fn on_second(ui: &MainWindow) {
    save_settings_if_changed(ui);
    titlebar::apply(ui.global::<Theme>().get_dark());
    check_recording(ui);
    check_sleep_timer(ui);
    sync_tray(ui);
    check_session_lock(ui);
    let since = STATE.with(|s| s.borrow().playing_since);
    if let Some(t) = since
        && ui.get_playing()
    {
        let clock = |d: Duration| {
            let secs = d.as_secs();
            if secs >= 3600 {
                format!("{}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60)
            } else {
                format!("{:02}:{:02}", secs / 60, secs % 60)
            }
        };
        // recording: its own time and size (spec F5.1)
        let recording = STATE.with(|s| {
            let s = s.borrow();
            let bytes = s.player.as_ref().and_then(|p| p.recorded_bytes())?;
            Some((s.recording_since?.elapsed(), bytes))
        });
        let text = match recording {
            Some((d, bytes)) if ui.get_recording() => {
                let mb = i18n::decimal(&format!("{:.1}", bytes as f64 / 1_048_576.0));
                format!("{} ({}, {mb} MB)", crate::tr!("Nagrywanie"), clock(d))
            }
            _ => format!("{} ({})", crate::tr!("Odtwarzanie"), clock(t.elapsed())),
        };
        ui.set_status_text(text.into());
    }
    // advance the rotating line every 5 s
    let step = STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.rotate_step += 1;
        s.rotate_step
    });
    if step.is_multiple_of(5) {
        update_info_line(ui);
    }
}

/// The top line cycles through the station's home page (as a link), the
/// station name and the current track.
fn update_info_line(ui: &MainWindow) {
    let (home, name) = STATE.with(|s| {
        let s = s.borrow();
        (
            s.current.as_ref().and_then(|c| c.homepage.clone()),
            s.current.as_ref().map(|c| c.name.clone()),
        )
    });
    let track = ui.get_track_title().to_string();
    // (text, link)
    let mut items: Vec<(String, Option<String>)> = Vec::new();
    if let Some(h) = home {
        items.push((h.clone(), Some(h)));
    }
    if let Some(n) = name {
        items.push((n, None));
    }
    if !track.is_empty() {
        items.push((track, None));
    }
    if items.is_empty() {
        items.push((crate::tr!("RadioPyra – radio internetowe"), None));
    }
    let idx = STATE.with(|s| s.borrow().rotate_step / 5) % items.len();
    let (text, link) = items.swap_remove(idx);
    ui.set_rotated_text(text.into());
    ui.set_rotated_is_link(link.is_some());
    STATE.with(|s| s.borrow_mut().rotated_link = link);
}

fn load_database(ui: &MainWindow, dir: std::path::PathBuf) {
    match library::open_installed(&dir) {
        Ok(Some(db)) => {
            install_db(ui, db);
            watch_database_updates(ui, dir, true);
        }
        Ok(None) => fetch_first_database(ui, dir),
        // a damaged file, or one of another format: a new one replaces it
        Err(e) => {
            radiopyra_app::log::error(&format!("station database: {e}"));
            fetch_first_database(ui, dir);
        }
    }
}

/// Look for a newer station database now and every 6 hours (spec F9.1),
/// in the background, and put it in place while the program runs.
fn watch_database_updates(ui: &MainWindow, dir: std::path::PathBuf, now: bool) {
    fn check(ui: &MainWindow, dir: &std::path::Path) {
        let enabled = STATE.with(|s| {
            s.borrow().piwnica.as_ref().is_none_or(|p| {
                // not before the first-start wizard has asked (F11)
                p.get_bool("check_updates", true) && p.get("initialized").is_some()
            })
        });
        if enabled {
            let dir = dir.to_path_buf();
            let weak = ui.as_weak();
            std::thread::spawn(move || match library::download_update(&dir) {
                Ok(UpdateOutcome::Downloaded { .. }) => {
                    let _ = weak.upgrade_in_event_loop(move |ui| replace_database(&ui, dir));
                }
                Ok(UpdateOutcome::UpToDate { .. }) => {}
                Err(e) => radiopyra_app::log::error(&format!("station database update: {e}")),
            });
        }
    }
    if now {
        check(ui, &dir);
    }
    let weak = ui.as_weak();
    let timer = Timer::default();
    timer.start(
        TimerMode::Repeated,
        Duration::from_secs(6 * 3600),
        move || {
            if let Some(ui) = weak.upgrade() {
                check(&ui, &dir);
            }
        },
    );
    // the timer lives as long as the program
    std::mem::forget(timer);
}

thread_local! {
    /// When the user last did something with the station list.
    static LIST_USED: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// The list has to have been left alone this long before a new database
/// takes its place, so that no row changes under the user's hand.
const LIST_QUIET: Duration = Duration::from_secs(20);

/// Put a downloaded station database in the place of the one in use. What is
/// playing goes on; the list keeps its search, filters, place and selection.
fn replace_database(ui: &MainWindow, dir: std::path::PathBuf) {
    let in_use = LIST_USED
        .get()
        .is_some_and(|at| at.elapsed() < LIST_QUIET)
        // a search is on its way
        || SEARCH_THEN.with(|t| t.borrow().is_some());
    if in_use {
        let weak = ui.as_weak();
        Timer::single_shot(Duration::from_secs(5), move || {
            if let Some(ui) = weak.upgrade() {
                replace_database(&ui, dir);
            }
        });
        return;
    }
    // Windows does not replace a file that is open anywhere
    if !search::close() {
        radiopyra_app::log::error("station database: the search did not end, trying again later");
        return;
    }
    let place = ListPlace::of(ui);
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        if let Some(model) = &s.model {
            model.detach();
        }
        s.db = None;
    });
    // if it cannot be replaced now (a second copy of the program has it
    // open), this opens the old one again
    match library::open_installed(&dir) {
        Ok(Some(db)) => {
            use_db(ui, db);
            dialogs::sync_database();
            set_results_then(ui, &ui.get_search_text(), move |ui| place.restore(ui));
        }
        Ok(None) => fetch_first_database(ui, dir),
        Err(e) => {
            radiopyra_app::log::error(&format!("station database: {e}"));
            fetch_first_database(ui, dir);
        }
    }
}

/// Where the user is in the station list, by station rather than by row.
struct ListPlace {
    /// The first rows on the screen; the topmost one still there counts.
    top: Vec<Station>,
    /// How much of the topmost row is scrolled out of sight.
    offset: f32,
    selected: Option<Station>,
    playing: Option<Station>,
}

impl ListPlace {
    /// Height of a row (`row-h` in main.slint).
    const ROW: f32 = 17.0;

    fn of(ui: &MainWindow) -> Self {
        let scroll = ui.invoke_list_scroll().max(0.0);
        let first = (scroll / Self::ROW) as i32;
        let current_row = STATE.with(|s| s.borrow().current_row);
        Self {
            // at the very top the list stays at the top, whatever is new there
            top: (first..first + 10)
                .filter(|_| scroll > 0.0)
                .filter_map(station_at)
                .collect(),
            offset: scroll % Self::ROW,
            selected: station_at(ui.get_selected()),
            playing: current_row.and_then(|r| station_at(r as i32)),
        }
    }

    fn restore(self, ui: &MainWindow) {
        let Some(model) = STATE.with(|s| s.borrow().model.clone()) else {
            return;
        };
        let row = |st: &Option<Station>| st.as_ref().and_then(|st| model.row_of(st));
        ui.set_selected(row(&self.selected).map_or(-1, |r| r as i32));
        STATE.with(|s| s.borrow_mut().current_row = row(&self.playing));
        let top = self
            .top
            .iter()
            .enumerate()
            .find_map(|(i, st)| Some(model.row_of(st)?.saturating_sub(i)));
        if let Some(top) = top {
            ui.invoke_set_list_scroll(top as f32 * Self::ROW + self.offset);
        }
    }
}

/// Ask radiopyra.com for a newer RadioPyra now and every 12 hours
/// (spec F9.2; can be switched off in the options, F9.4).
fn watch_app_updates(ui: &MainWindow) {
    fn check(ui: &MainWindow) {
        let enabled = STATE.with(|s| {
            s.borrow()
                .piwnica
                .as_ref()
                // not before the first-start wizard has asked
                .is_none_or(|p| {
                    p.get_bool("check_app_updates", true) && p.get("initialized").is_some()
                })
        });
        if !enabled {
            return;
        }
        let weak = ui.as_weak();
        std::thread::spawn(move || {
            let found = match radiopyra_app::app_update::check() {
                Ok(found) => found,
                Err(e) => {
                    radiopyra_app::log::error(&format!("program update check: {e}"));
                    return;
                }
            };
            let Some(release) = found else { return };
            let _ = weak.upgrade_in_event_loop(move |ui| announce_release(&ui, release));
        });
    }
    check(ui);
    let weak = ui.as_weak();
    let timer = Timer::default();
    timer.start(
        TimerMode::Repeated,
        Duration::from_secs(12 * 3600),
        move || {
            if let Some(ui) = weak.upgrade() {
                check(&ui);
            }
        },
    );
    // the timer lives as long as the program
    std::mem::forget(timer);
}

/// Show the button for a newer release, and once per version a notification
/// with what is new. A click on either opens the window with the update.
pub(crate) fn announce_release(ui: &MainWindow, release: radiopyra_app::app_update::Release) {
    let first_time = STATE.with(|s| {
        let s = s.borrow();
        let Some(p) = &s.piwnica else { return false };
        let seen = p.get("announced_version").unwrap_or_default() == release.version;
        if !seen {
            let _ = p.set("announced_version", &release.version);
        }
        !seen
    });
    if first_time {
        let notes = release.notes_for(i18n::language().code).unwrap_or_default();
        let notes: String = notes.chars().take(200).collect();
        titlebar::tray_notify(
            &crate::tr!("Dostępna nowa wersja RadioPyra {v}", v = release.version),
            &notes,
            Notice::Update,
        );
    }
    STATE.with(|s| s.borrow_mut().new_release = Some(release));
    show_update_button(ui);
}

fn show_update_button(ui: &MainWindow) {
    if let Some(version) = STATE.with(|s| Some(s.borrow().new_release.as_ref()?.version.clone())) {
        ui.set_update_tip(
            crate::tr!(
                "Dostępna nowa wersja RadioPyra {v} – kliknij, aby zobaczyć",
                v = version
            )
            .into(),
        );
    }
}

/// A click on one of our notifications (Windows).
fn notice_clicked(ui: &MainWindow, about: Notice) {
    match about {
        Notice::Update => ui.invoke_open_update(),
        Notice::Other => {
            show_window(ui);
            sync_tray(ui);
        }
    }
}

/// First start: there is no station database yet, so download it. Without
/// internet the list stays empty; say so and keep trying until it works.
fn fetch_first_database(ui: &MainWindow, dir: std::path::PathBuf) {
    ui.set_status_text(crate::tr!("Pobieranie bazy stacji…").into());
    if ui.get_list_message() != "" {
        ui.set_list_message(crate::tr!("Pobieranie bazy stacji…").into());
    }
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let result = library::download_update(&dir).map_err(|e| e.to_string());
        let _ = weak.upgrade_in_event_loop(move |ui| {
            match result.and_then(|_| library::open_installed(&dir).map_err(|e| e.to_string())) {
                Ok(Some(db)) => {
                    ui.set_list_message("".into());
                    install_db(&ui, db);
                    watch_database_updates(&ui, dir, false);
                    ui.set_status_text(crate::tr!("Zatrzymano").into());
                }
                other => {
                    if let Err(e) = &other {
                        radiopyra_app::log::error(&format!(
                            "station database download failed: {e}"
                        ));
                    }
                    ui.set_status_text(crate::tr!("Brak bazy stacji").into());
                    ui.set_list_message(
                        crate::tr!(
                            "Nie udało się pobrać bazy stacji – sprawdź połączenie z internetem.\n\nRadioPyra spróbuje ponownie za 30 sekund."
                        )
                        .into(),
                    );
                    let weak = ui.as_weak();
                    slint::Timer::single_shot(Duration::from_secs(30), move || {
                        if let Some(ui) = weak.upgrade() {
                            fetch_first_database(&ui, dir);
                        }
                    });
                }
            }
        });
    });
}

/// Use this station database from now on: favourites, menus and searches.
fn use_db(ui: &MainWindow, db: StationDb) {
    // favourites and history imported without database details get them
    // (once per database version: a stations-wide pass takes ~30 ms)
    STATE.with(|s| {
        let s = s.borrow();
        let p = s.piwnica.as_ref()?;
        let version = db.version().ok()?;
        if p.get("db_filled").as_deref() == Some(version.as_str()) {
            return None;
        }
        p.fill_from_db(&db).ok()?;
        p.set("db_filled", &version).ok()
    });
    STATE.with(|s| s.borrow_mut().db = Some(Rc::new(db)));
    // favourites outside the database get their mark now (and new details)
    refresh_lists(ui);
    update_filter_menus(ui);
}

/// The first station database since the start: what the command line asks
/// for, or the station played last.
fn install_db(ui: &MainWindow, db: StationDb) {
    use_db(ui, db);
    if let Some(name) = STATE.with(|s| s.borrow_mut().startup_station.take()) {
        play_station_named(ui, &name);
    }
    let startup = STATE.with(|s| s.borrow_mut().startup.take());
    if let Some((text, play_first)) = startup {
        ui.set_search_text(text.as_str().into());
        set_results_then(ui, &text, move |ui| {
            if play_first && let Some(st) = station_at(0) {
                ui.set_selected(0);
                let url = st.url.clone();
                play(ui, st, url, Some(0));
            }
        });
    } else {
        set_results(ui, &ui.get_search_text());
        let last = STATE.with(|s| {
            let s = s.borrow();
            if s.autoplay {
                s.history.first().cloned()
            } else {
                None
            }
        });
        if let Some(st) = last {
            let url = st.url.clone();
            play(ui, st, url, None);
            STATE.with(|s| s.borrow_mut().patient = true);
        }
    }
}

/// Command line (spec F6.4, subset):
/// `--search <text>` fills the search box, `--play` plays the first result,
/// `--compact` starts in the collapsed window, `--theme auto|light|dark`.
fn parse_args() -> Option<(String, bool)> {
    let mut args = std::env::args().skip(1);
    let mut search = None;
    let mut play = false;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--search" => search = args.next(),
            "--play" => play = true,
            _ => {}
        }
    }
    (search.is_some() || play).then(|| (search.unwrap_or_default(), play))
}

/// List column number (0 title, 1 country, 2 genre, 3 language; -1 none).
fn sort_of(column: i32) -> radiopyra_stations::db::Sort {
    use radiopyra_stations::db::Sort;
    match column {
        0 => Sort::Name,
        1 => Sort::Country,
        2 => Sort::Tags,
        3 => Sort::Language,
        _ => Sort::Relevance,
    }
}

/// Active filters of the station list (F1.3, F1.6, D15).
#[derive(Default, Clone)]
pub(crate) struct Filters {
    /// (value, label) for country, tag, language and codec.
    values: [Option<(String, String)>; 4],
    /// 0 = all stations, 1 = only favourites, 2 = only own stations.
    only: i32,
}

thread_local! {
    pub(crate) static FILTERS: RefCell<Filters> = RefCell::new(Filters::default());
}

/// Fill the filter menus (most common values with counts) and the label.
fn update_filter_menus(ui: &MainWindow) {
    use radiopyra_stations::db::FacetKind;
    let f = FILTERS.with(|f| f.borrow().clone());
    let Some(db) = STATE.with(|s| s.borrow().db.clone()) else {
        return;
    };
    let kinds = [
        FacetKind::Country,
        FacetKind::Tag,
        FacetKind::Language,
        FacetKind::Codec,
    ];
    let mut menus = kinds.iter().enumerate().map(|(i, kind)| {
        let chosen = f.values[i].as_ref().map(|(v, _)| v.clone());
        ModelRc::new(VecModel::from(
            db.facets(*kind, 25)
                .unwrap_or_default()
                .into_iter()
                .map(|x| FilterEntry {
                    title: format!("{} ({})", x.label, x.count).into(),
                    checked: chosen.as_deref() == Some(x.value.as_str()),
                    value: x.value.into(),
                })
                .collect::<Vec<_>>(),
        ))
    });
    ui.set_filter_countries(menus.next().unwrap_or_default());
    ui.set_filter_tags(menus.next().unwrap_or_default());
    ui.set_filter_languages(menus.next().unwrap_or_default());
    ui.set_filter_codecs(menus.next().unwrap_or_default());
    let mut parts: Vec<String> = f.values.iter().flatten().map(|(_, l)| l.clone()).collect();
    match f.only {
        1 => parts.insert(0, tr!("ulubione")),
        2 => parts.insert(0, tr!("moje stacje")),
        _ => {}
    }
    ui.set_filter_label(parts.join(", ").into());
    ui.set_only_mode(f.only);
}

fn wire_filters(ui: &MainWindow) {
    ui.on_set_filter({
        let weak = ui.as_weak();
        move |kind, value| {
            let Some(ui) = weak.upgrade() else { return };
            let label = STATE.with(|s| {
                let kinds = [
                    radiopyra_stations::db::FacetKind::Country,
                    radiopyra_stations::db::FacetKind::Tag,
                    radiopyra_stations::db::FacetKind::Language,
                    radiopyra_stations::db::FacetKind::Codec,
                ];
                s.borrow().db.as_ref().and_then(|db| {
                    db.facets(*kinds.get(kind as usize)?, 25)
                        .ok()?
                        .into_iter()
                        .find(|x| x.value == value.as_str())
                        .map(|x| x.label)
                })
            });
            FILTERS.with(|f| {
                let mut f = f.borrow_mut();
                let Some(slot) = f.values.get_mut(kind as usize) else {
                    return;
                };
                // the chosen value again switches that filter off
                *slot = match slot {
                    Some((v, _)) if *v == value.as_str() => None,
                    _ => Some((
                        value.to_string(),
                        label.unwrap_or_else(|| value.to_string()),
                    )),
                };
                // a database filter shows the database again
                f.only = 0;
            });
            update_filter_menus(&ui);
            set_results(&ui, &ui.get_search_text());
        }
    });
    ui.on_set_only({
        let weak = ui.as_weak();
        move |only| {
            let Some(ui) = weak.upgrade() else { return };
            FILTERS.with(|f| f.borrow_mut().only = only);
            update_filter_menus(&ui);
            set_results(&ui, &ui.get_search_text());
        }
    });
    ui.on_clear_filters({
        let weak = ui.as_weak();
        move || {
            let Some(ui) = weak.upgrade() else { return };
            FILTERS.with(|f| *f.borrow_mut() = Filters::default());
            update_filter_menus(&ui);
            set_results(&ui, &ui.get_search_text());
        }
    });
}

/// What to do once search number N's result is shown.
type AfterSearch = Option<(u64, Box<dyn FnOnce(&MainWindow)>)>;

thread_local! {
    /// Number of the newest search; older results arriving late are dropped.
    static SEARCH_GEN: Cell<u64> = const { Cell::new(0) };
    /// What to do once a search's result is shown, by search number.
    static SEARCH_THEN: RefCell<AfterSearch> = const { RefCell::new(None) };
}

/// Search the stations for `text` (with the current sort) and show them.
/// The search runs on the search thread; the window stays responsive.
pub(crate) fn set_results(ui: &MainWindow, text: &str) {
    set_results_then(ui, text, |_| {});
}

/// Like [`set_results`], then run `then` once the new list is shown.
pub(crate) fn set_results_then(
    ui: &MainWindow,
    text: &str,
    then: impl FnOnce(&MainWindow) + 'static,
) {
    let Some(db) = STATE.with(|s| s.borrow().db.clone()) else {
        return;
    };
    let generation = SEARCH_GEN.with(|g| {
        g.set(g.get() + 1);
        g.get()
    });
    SEARCH_THEN.with(|t| *t.borrow_mut() = Some((generation, Box::new(then))));
    let sort = sort_of(ui.get_sort_column());
    let descending = ui.get_sort_descending();
    let filters = FILTERS.with(|f| f.borrow().clone());
    let value = |i: usize| filters.values[i].as_ref().map(|(v, _)| v.clone());
    let query = radiopyra_stations::db::SearchQuery {
        text: text.to_string(),
        country: value(0),
        tag: value(1),
        language: value(2),
        codec: value(3),
        sort,
        descending,
        ..Default::default()
    };
    let text = text.to_string();
    // only favourites / own stations: no database search
    if filters.only != 0 {
        show_results(ui, generation, &text, Vec::new(), sort, descending);
        return;
    }
    let Some(path) = db.path() else {
        // no file to open a second connection to: search right here
        let ids = db.ids(&query).unwrap_or_default();
        show_results(ui, generation, &text, ids, sort, descending);
        return;
    };
    let weak = ui.as_weak();
    search::request(
        generation,
        path,
        query,
        Box::new(move |generation, ids| {
            let _ = weak.upgrade_in_event_loop(move |ui| {
                show_results(&ui, generation, &text, ids, sort, descending);
            });
        }),
    );
}

fn show_results(
    ui: &MainWindow,
    generation: u64,
    text: &str,
    ids: Vec<i64>,
    sort: radiopyra_stations::db::Sort,
    descending: bool,
) {
    if SEARCH_GEN.with(|g| g.get()) != generation {
        return;
    }
    if generation == 1 {
        startup_mark("station list shown");
    }
    let model = STATE.with(|s| {
        let s = s.borrow();
        let only = FILTERS.with(|f| f.borrow().only);
        let own = s
            .piwnica
            .as_ref()
            .map(|p| p.own_stations().unwrap_or_default())
            .unwrap_or_default();
        // database filters leave out the own stations (they have no codes)
        let filtered = FILTERS.with(|f| f.borrow().values.iter().any(Option::is_some));
        let (extra, mine) = match only {
            1 => (s.favorites.clone(), false),
            2 => (own, true),
            _ if filtered => (Vec::new(), true),
            _ => (own, true),
        };
        s.db.as_ref().map(|db| {
            Rc::new(StationsModel::new(
                db.clone(),
                text,
                ids,
                s.favs.clone(),
                s.gone.clone(),
                &extra,
                mine,
                (sort, descending),
            ))
        })
    });
    let Some(model) = model else { return };
    ui.set_found_count(model.count() as i32);
    ui.set_stations(ModelRc::from(
        model.clone() as Rc<dyn slint::Model<Data = StationRow>>
    ));
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.model = Some(model);
        // the current station's row is unknown in a new result list
        s.current_row = None;
    });
    let then = SEARCH_THEN.with(|t| {
        let mut t = t.borrow_mut();
        match t.take() {
            Some((g, f)) if g == generation => Some(f),
            other => {
                *t = other;
                None
            }
        }
    });
    if let Some(then) = then {
        then(ui);
    }
}

pub(crate) fn play(ui: &MainWindow, station: Station, url: String, row: Option<usize>) {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.retry = 0;
        s.played_ok = false;
        s.patient = false;
        s.record_when_playing = None;
    });
    play_inner(ui, station, url, row, false);
}

/// How to read titles that are not UTF-8: by the station's country, or by
/// the user's language for a station that has none (their own, mostly).
fn code_page(station: &Station) -> CodePage {
    if !station.countrycode.is_empty() {
        return CodePage::of_country(&station.countrycode);
    }
    CodePage::of_country(match i18n::language().code {
        "pl" => "PL",
        "cs" => "CZ",
        "sk" => "SK",
        "ru" => "RU",
        _ => "",
    })
}

fn play_inner(ui: &MainWindow, station: Station, url: String, row: Option<usize>, reconnect: bool) {
    finish_recording(ui);
    let generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let (tx, rx) = crossbeam_channel::unbounded();
    let (volume, muted, crossfade) = STATE.with(|s| {
        let s = s.borrow();
        let fade = !reconnect
            && s.playing_since.is_some()
            && s.piwnica
                .as_ref()
                .is_some_and(|p| p.get_bool("crossfade", false));
        (s.volume, s.muted, fade)
    });
    let device = STATE.with(|s| {
        s.borrow()
            .piwnica
            .as_ref()
            .and_then(|p| p.get("audio_device"))
            .filter(|d| !d.is_empty())
    });
    let from_start = STATE.with(|s| {
        s.borrow()
            .piwnica
            .as_ref()
            .is_none_or(|p| p.get_bool("record_from_start", true))
    });
    let opts = PlayerOptions {
        device,
        // the current song in memory, for recording from its start (F5.5)
        backlog: from_start,
        code_page: code_page(&station),
        // with crossfade the new station starts silent and fades in
        volume: if muted || crossfade {
            0.0
        } else {
            perceptual(volume)
        },
        ..Default::default()
    };
    let handle = player::play(&url, opts, tx);

    ui.set_station_name(SharedString::from(station.name.as_str()));
    ui.set_track_title("".into());
    ui.set_has_cover(false);
    ui.set_badge_text(badge(&station).into());
    ui.set_status_text(crate::tr!("Łączenie…").into());
    ui.set_buffer_percent(0);
    ui.set_playing(true);

    STATE.with(|s| {
        let mut s = s.borrow_mut();
        if let Some(old) = s.fading_out.take() {
            old.cancel();
        }
        if let Some(old) = s.player.take() {
            if crossfade {
                s.fading_out = Some(old);
            } else {
                old.cancel(); // its thread finishes on its own
            }
        }
        s.fade_start = None;
        s.reconnect_pending = false;
        s.player = Some(handle);
        if reconnect {
            // keep history and searches as they are
        } else if let Some(p) = &s.piwnica {
            let _ = p.push_history(&station);
            let text = ui.get_search_text();
            if !text.trim().is_empty() && row.is_some() {
                let _ = p.add_search(&text);
            }
        }
        s.current_url = Some(url.clone());
        s.current = Some(station);
        s.current_row = row;
        s.playing_since = None;
        s.rotate_step = 0;
    });
    update_info_line(ui);
    refresh_lists(ui);

    let weak = ui.as_weak();
    std::thread::spawn(move || forward_events(weak, rx, generation));
}

fn stop(ui: &MainWindow) {
    finish_recording(ui);
    GENERATION.fetch_add(1, Ordering::SeqCst);
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        if let Some(p) = s.player.take() {
            p.cancel();
        }
        if let Some(p) = s.fading_out.take() {
            p.cancel();
        }
        s.fade_start = None;
        s.reconnect_pending = false;
        s.playing_since = None;
        s.record_when_playing = None;
    });
    ui.set_playing(false);
    ui.set_buffer_percent(0);
    ui.set_status_text(crate::tr!("Zatrzymano").into());
}

fn forward_events(
    weak: Weak<MainWindow>,
    rx: crossbeam_channel::Receiver<PlayerEvent>,
    generation: u64,
) {
    for ev in rx {
        let w = weak.clone();
        let _ = w.upgrade_in_event_loop(move |ui| {
            if GENERATION.load(Ordering::SeqCst) != generation {
                return; // a newer station took over
            }
            apply_event(&ui, ev);
        });
    }
}

fn apply_event(ui: &MainWindow, ev: PlayerEvent) {
    match ev {
        PlayerEvent::Connecting(_) => ui.set_status_text(crate::tr!("Łączenie…").into()),
        PlayerEvent::Connected(info) => {
            ui.set_status_text(crate::tr!("Buforowanie…").into());
            if ui.get_badge_text().is_empty() {
                let codec = info
                    .content_type
                    .as_deref()
                    .map(short_codec)
                    .unwrap_or_default();
                let text = match info.icy_bitrate {
                    Some(b) if !codec.is_empty() => format!("{codec}, {b} kbps"),
                    Some(b) => format!("{b} kbps"),
                    None => codec,
                };
                ui.set_badge_text(text.into());
            }
        }
        PlayerEvent::Playing { .. } => {
            STATE.with(|s| {
                let mut s = s.borrow_mut();
                s.playing_since = Some(Instant::now());
                s.played_ok = true;
                s.silent = None;
                if s.fading_out.is_some() {
                    let ms = s
                        .piwnica
                        .as_ref()
                        .map(|p| p.get_i32("crossfade_ms", CROSSFADE_DEFAULT_MS))
                        .unwrap_or(CROSSFADE_DEFAULT_MS)
                        .clamp(500, 5000);
                    s.fade_len = Duration::from_millis(ms as u64);
                    s.fade_start = Some(Instant::now());
                }
            });
            ui.set_status_text(crate::tr!("Odtwarzanie (00:00)").into());
            current_heard(ui);
            let record = STATE.with(|s| {
                let mut s = s.borrow_mut();
                let asked = s.record_when_playing.take();
                s.record_on_start.take().or(asked)
            });
            if let Some(track) = record {
                start_recording(ui, track);
            }
        }
        PlayerEvent::Title(t) => {
            // sleep timer "after the current song": the next one has begun
            let before = ui.get_track_title();
            if before == t.as_str() {
                return;
            }
            if !before.is_empty() && STATE.with(|s| s.borrow().sleep_after_track) {
                stop(ui);
                set_sleep(ui, 0);
                ui.set_status_text(crate::tr!("Zatrzymano po utworze (wyłącznik czasowy)").into());
                return;
            }
            add_song(&t);
            request_cover(ui, &t);
            ui.set_track_title(t.into());
            update_info_line(ui);
        }
        PlayerEvent::Error(e) => {
            let station = STATE.with(|s| {
                s.borrow()
                    .current
                    .as_ref()
                    .map(|c| format!("{} <{}>", c.name, c.url))
                    .unwrap_or_default()
            });
            radiopyra_app::log::error(&format!("station {station}: {e}"));
            if schedule_reconnect(ui, e.kind) {
                return;
            }
            finish_recording(ui);
            STATE.with(|s| {
                let mut s = s.borrow_mut();
                s.player = None;
                s.playing_since = None;
                s.silent = s.current.as_ref().map(|c| c.url.clone());
                if let Some(p) = s.fading_out.take() {
                    p.cancel();
                }
            });
            ui.set_status_text(trouble::text(e.kind).into());
            ui.set_playing(false);
            ui.set_buffer_percent(0);
        }
        PlayerEvent::Stopped if ui.get_playing() => {
            // the server closed the stream: try to reconnect
            if schedule_reconnect(ui, ErrorKind::Ended) {
                return;
            }
            finish_recording(ui);
            STATE.with(|s| s.borrow_mut().player = None);
            ui.set_playing(false);
            ui.set_buffer_percent(0);
            ui.set_status_text(trouble::text(ErrorKind::Ended).into());
        }
        _ => {}
    }
}

fn short_codec(content_type: &str) -> String {
    match content_type {
        "audio/mpeg" | "audio/mp3" => "MP3",
        "audio/aac" | "audio/x-aac" => "AAC",
        "audio/aacp" | "audio/x-aacp" => "AAC+",
        "audio/ogg" | "application/ogg" => "OGG",
        "audio/opus" => "Opus",
        "audio/flac" => "FLAC",
        _ => "",
    }
    .to_string()
}

// ------------------------------------------------------------------ M3

/// Folder for recordings: the user's choice or Music/RadioPyra.
pub(crate) fn record_dir() -> std::path::PathBuf {
    STATE
        .with(|s| {
            s.borrow()
                .piwnica
                .as_ref()
                .and_then(|p| p.get("record_dir"))
                .filter(|d| !d.trim().is_empty())
        })
        .map(std::path::PathBuf::from)
        .unwrap_or_else(paths::default_recordings_dir)
}

fn start_recording(ui: &MainWindow, only_current: bool) {
    let dir = record_dir();
    let (split, mp3, skip_short, skip_recorded, from_start_rec) = STATE.with(|s| {
        let s = s.borrow();
        let p = s.piwnica.as_ref();
        let split = p.map(|p| p.get_bool("record_split", true)).unwrap_or(true);
        // F5.6: ads and jingles under 90 s, songs already in the folder
        let skip_short = p.is_some_and(|p| p.get_bool("record_skip_short", false));
        let skip_recorded = p.is_some_and(|p| p.get_bool("record_skip_recorded", false));
        let from_start = p.is_none_or(|p| p.get_bool("record_from_start", true));
        // optional re-encoding to MP3 (decision D13), 192 kb/s by default
        let mp3 = p.filter(|p| p.get_bool("record_mp3", false)).map(|p| {
            p.get("record_mp3_kbps")
                .and_then(|k| k.parse().ok())
                .unwrap_or(192)
        });
        (split, mp3, skip_short, skip_recorded, from_start)
    });
    let title = ui.get_track_title().to_string();
    let title = (!title.is_empty()).then_some(title);
    let result = STATE.with(|s| {
        let s = s.borrow();
        match (&s.player, &s.current) {
            (Some(p), Some(st)) => p.start_recording(
                &dir,
                &st.name,
                &radiopyra_engine::player::RecordSetup {
                    split_by_track: split || only_current,
                    only_current,
                    current_title: title.clone(),
                    mp3_kbps: mp3,
                    skip_shorter: (skip_short && !only_current).then(|| Duration::from_secs(90)),
                    skip_recorded: skip_recorded && !only_current,
                    from_start: from_start_rec,
                },
            ),
            _ => Err(RecordError::NotConnected),
        }
    });
    match result {
        Ok(()) => {
            STATE.with(|s| s.borrow_mut().recording_since = Some(Instant::now()));
            ui.set_recording(true);
            ui.set_recording_track(only_current);
        }
        Err(RecordError::NotConnected) => {
            // begin with the first sound; asked for once more: changed their mind
            let waiting = STATE.with(|s| {
                let mut s = s.borrow_mut();
                s.record_when_playing = match s.record_when_playing {
                    Some(_) => None,
                    None => Some(only_current),
                };
                s.record_when_playing.is_some()
            });
            let text = if waiting {
                crate::tr!("Nagrywanie ruszy, gdy stacja zagra")
            } else {
                crate::tr!("Łączenie…")
            };
            ui.set_status_text(text.into());
        }
        Err(RecordError::Io(e)) => ui.set_status_text(crate::tr!("Nagrywanie: {e}", e = e).into()),
    }
}

/// Stop recording (if any) and show where the files went.
fn finish_recording(ui: &MainWindow) {
    if !ui.get_recording() {
        return;
    }
    let files = STATE.with(|s| {
        s.borrow()
            .player
            .as_ref()
            .map(|p| p.stop_recording())
            .unwrap_or_default()
    });
    ui.set_recording(false);
    ui.set_recording_track(false);
    if let Some(last) = files.last() {
        let name = last
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        ui.set_rotated_text(crate::tr!("Zapisano: {name}", name = name).into());
        ui.set_rotated_is_link(false);
    }
}

/// Called every second: notice a recording that finished on its own
/// (only the current track) or failed (disk full, stream ended).
fn check_recording(ui: &MainWindow) {
    if !ui.get_recording() {
        return;
    }
    let state = STATE.with(|s| s.borrow().player.as_ref().and_then(|p| p.recording_state()));
    match state {
        Some(false) => {}
        Some(true) | None => finish_recording(ui),
    }
}

fn wire_m3(ui: &MainWindow) {
    // dark title bar: right after start and whenever the theme changes
    let refresh_title_bar = {
        let weak = ui.as_weak();
        move || {
            let weak = weak.clone();
            Timer::single_shot(Duration::from_millis(30), move || {
                if let Some(ui) = weak.upgrade() {
                    dialogs::sync_theme(ui.global::<Theme>().get_mode());
                    titlebar::apply(ui.global::<Theme>().get_dark());
                }
            });
        }
    };
    ui.on_theme_changed(refresh_title_bar.clone());
    refresh_title_bar();
    ui.on_toggle_record({
        let weak = ui.as_weak();
        move || {
            let Some(ui) = weak.upgrade() else { return };
            if ui.get_recording() {
                finish_recording(&ui);
            } else if ui.get_playing() {
                start_recording(&ui, false);
            }
        }
    });
    ui.on_record_track({
        let weak = ui.as_weak();
        move || {
            let Some(ui) = weak.upgrade() else { return };
            if ui.get_recording() {
                finish_recording(&ui);
            } else if ui.get_playing() {
                start_recording(&ui, true);
            }
        }
    });
    ui.on_set_sleep({
        let weak = ui.as_weak();
        move |minutes| {
            let Some(ui) = weak.upgrade() else { return };
            set_sleep(&ui, minutes);
        }
    });
}

/// Sleep timer: `minutes` > 0, 0 = off, -1 = after the current song.
fn set_sleep(ui: &MainWindow, minutes: i32) {
    let deadline = (minutes > 0).then(|| Instant::now() + Duration::from_secs(minutes as u64 * 60));
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.sleep_deadline = deadline;
        s.sleep_after_track = minutes == -1;
        // restore the volume if a fade was in progress
        let gain = if s.muted { 0.0 } else { perceptual(s.volume) };
        if s.fade_start.is_none()
            && let Some(p) = &s.player
        {
            p.set_volume(gain);
        }
    });
    ui.set_sleep_minutes(minutes.max(-1));
}

/// Sleep timer: fade out during the last 30 seconds, then stop.
fn check_sleep_timer(ui: &MainWindow) {
    let Some(deadline) = STATE.with(|s| s.borrow().sleep_deadline) else {
        return;
    };
    let left = deadline.saturating_duration_since(Instant::now());
    if left.is_zero() {
        stop(ui);
        set_sleep(ui, 0);
        ui.set_status_text(crate::tr!("Zatrzymano (wyłącznik czasowy)").into());
        return;
    }
    let fade = STATE.with(|s| {
        s.borrow()
            .piwnica
            .as_ref()
            .map(|p| p.get_bool("sleep_fade", true))
            .unwrap_or(true)
    });
    const FADE: Duration = Duration::from_secs(30);
    if fade && left < FADE {
        STATE.with(|s| {
            let s = s.borrow();
            if s.fade_start.is_none()
                && !s.muted
                && let Some(p) = &s.player
            {
                p.set_volume(perceptual(s.volume) * left.as_secs_f32() / FADE.as_secs_f32());
            }
        });
    }
}

/// Crossfade step (called with every frame).
/// Step a running crossfade; returns whether one is still running.
fn update_fades() -> bool {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let Some(start) = s.fade_start else {
            return false;
        };
        let t = (start.elapsed().as_secs_f32() / s.fade_len.as_secs_f32().max(0.1)).min(1.0);
        let gain = if s.muted { 0.0 } else { perceptual(s.volume) };
        if let Some(p) = &s.player {
            p.set_volume(gain * t);
        }
        if let Some(p) = &s.fading_out {
            p.set_volume(gain * (1.0 - t));
        }
        if t >= 1.0 {
            if let Some(p) = s.fading_out.take() {
                p.cancel();
            }
            s.fade_start = None;
        }
        s.fade_start.is_some()
    })
}

/// Look up the album cover of a new song, if the cover view is on.
fn request_cover(ui: &MainWindow, title: &str) {
    ui.set_has_cover(false);
    let enabled = STATE.with(|s| {
        s.borrow()
            .piwnica
            .as_ref()
            .is_some_and(|p| p.get_bool("covers", true))
    });
    // looked up for the cover view in the window and for the media panel
    if !enabled || !(ui.get_cover_view() || media::active()) || title.trim().is_empty() {
        return;
    }
    let weak = ui.as_weak();
    let title = title.to_string();
    covers::lookup(&title.clone(), move |file| {
        let Some(file) = file else { return };
        let _ = weak.upgrade_in_event_loop(move |ui| {
            // the song may have changed meanwhile
            if ui.get_track_title() != title.as_str() {
                return;
            }
            COVER.with(|c| *c.borrow_mut() = Some((title.clone(), file.clone())));
            if !ui.get_cover_view() {
                return;
            }
            if let Ok(img) = slint::Image::load_from_path(&file) {
                ui.set_cover(img);
                ui.set_has_cover(true);
            }
        });
    });
}

/// Remember a track title for "Historia utworów".
fn add_song(title: &str) {
    let title = title.trim();
    if title.is_empty() {
        return;
    }
    let notify = STATE.with(|s| {
        let mut s = s.borrow_mut();
        let station = s
            .current
            .as_ref()
            .map(|c| c.name.clone())
            .unwrap_or_default();
        if s.songs
            .last()
            .is_some_and(|(_, t, st)| t == title && *st == station)
        {
            return None;
        }
        let now = chrono::Local::now().timestamp();
        s.songs.push((now, title.to_string(), station.clone()));
        if s.songs.len() > MAX_SONGS {
            let extra = s.songs.len() - MAX_SONGS;
            s.songs.drain(..extra);
        }
        if let Some(p) = &s.piwnica {
            let _ = p.push_song(now, title, &station);
        }
        let notify = s
            .piwnica
            .as_ref()
            .is_some_and(|p| p.get_bool("notify_songs", false));
        notify.then_some(station)
    });
    if let Some(station) = notify {
        let heading = if station.is_empty() {
            "RadioPyra"
        } else {
            &station
        };
        titlebar::tray_notify(heading, title, Notice::Other);
    }
    dialogs::refresh_songs();
}

/// How to connect to the current station again.
#[derive(Clone)]
struct Reconnect {
    station: Station,
    url: String,
    row: Option<usize>,
}

/// After a connection error or an unexpected end of stream, try again with
/// growing pauses, alternating with the backup address (see
/// [`trouble::retry_after`]); without a network, as soon as it is back.
/// Returns false when giving up (or nothing to reconnect).
fn schedule_reconnect(ui: &MainWindow, why: ErrorKind) -> bool {
    if STATE.with(|s| s.borrow().reconnect_pending) {
        return true; // already scheduled
    }
    let plan = STATE.with(|s| {
        let mut s = s.borrow_mut();
        let station = s.current.clone()?;
        // a station that played for a while gets a fresh set of attempts
        if s.playing_since
            .is_some_and(|t| t.elapsed() > Duration::from_secs(60))
        {
            s.retry = 0;
        }
        let current = s.current_url.clone().unwrap_or_else(|| station.url.clone());
        let offline = !trouble::network_for(&current);
        let wait = if offline {
            s.retry = 0;
            s.patient = true;
            trouble::NETWORK_CHECK
        } else {
            let wait = trouble::retry_after(s.retry + 1, why, s.played_ok, s.patient)?;
            s.retry += 1;
            wait
        };
        s.reconnect_pending = true;
        s.playing_since = None;
        if let Some(p) = s.player.take() {
            p.cancel();
        }
        let url = match &station.url_alt {
            // switch between the main and the backup address on each attempt
            Some(alt) if !offline && s.retry % 2 == 0 => {
                if current == *alt {
                    station.url.clone()
                } else {
                    alt.clone()
                }
            }
            _ => current,
        };
        let text = if offline {
            crate::tr!("Brak sieci – czekam, aż wróci")
        } else if wait == trouble::LATER {
            crate::tr!("Brak połączenia – próbuję co 30 s")
        } else {
            crate::tr!(
                "Ponowne łączenie ({attempt}/{max})…",
                attempt = s.retry,
                max = trouble::soon(s.played_ok || s.patient)
            )
        };
        let row = s.current_row;
        Some((Reconnect { station, url, row }, wait, text))
    });
    let Some((to, wait, text)) = plan else {
        return false;
    };
    // a recording goes on in a new file; of one song there is nothing left
    let recording = ui.get_recording() && !ui.get_recording_track();
    finish_recording(ui);
    if recording {
        STATE.with(|s| s.borrow_mut().record_when_playing = Some(false));
    }
    ui.set_status_text(text.into());
    ui.set_buffer_percent(0);
    reconnect_after(ui, wait, to);
    true
}

fn reconnect_after(ui: &MainWindow, wait: Duration, to: Reconnect) {
    let generation = GENERATION.load(Ordering::SeqCst);
    let weak = ui.as_weak();
    Timer::single_shot(wait, move || {
        let Some(ui) = weak.upgrade() else { return };
        // stopped or another station chosen in the meantime
        if GENERATION.load(Ordering::SeqCst) != generation || !ui.get_playing() {
            return;
        }
        if trouble::network_for(&to.url) {
            play_inner(&ui, to.station, to.url, to.row, true);
        } else {
            ui.set_status_text(crate::tr!("Brak sieci – czekam, aż wróci").into());
            reconnect_after(&ui, trouble::NETWORK_CHECK, to);
        }
    });
}

/// Command line of a later launch (or a remote-control call such as
/// `radiopyra --toggle`), delivered to the running copy.
fn remote_command(ui: &MainWindow, args: &[String]) {
    let value = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let has = |name: &str| args.iter().any(|a| a == name);
    let control = [
        "--toggle",
        "--stop",
        "--mute",
        "--next",
        "--prev",
        "--record",
        "--sleep",
        "--duration",
        "--quit",
        "--lang",
        "--eq",
        "--open",
        "--sort",
        "--fav-group",
    ];
    if has("--quit") {
        ui.invoke_quit();
        return;
    }
    // a plain second launch brings the window to the front
    if !control.iter().any(|c| has(c)) || has("--show") {
        show_window(ui);
    }
    if has("--compact") {
        ui.set_compact(true);
    }
    // developer aid: open the favourites menu (tests the menu timer pump)
    match value("--open").as_deref() {
        Some("favmenu") => ui.invoke_request_menu(0),
        Some("group") => ui.invoke_new_fav_group(),
        Some("details") => ui.invoke_show_details(0),
        Some("eq") => ui.invoke_open_eq(),
        _ => {}
    }
    // put the current station (a favourite) into a group, "" = none
    if let Some(group) = value("--fav-group") {
        ui.invoke_set_fav_group(group.into());
    }
    // like clicking a list header (0 title, 1 country, 2 genre, 3 language)
    if let Some(col) = value("--sort").and_then(|v| v.parse::<i32>().ok()) {
        ui.invoke_sort_by(col);
    }
    if let Some(eq) = value("--eq").and_then(|v| v.parse::<i32>().ok()) {
        ui.invoke_set_eq(eq);
    }
    if let Some(lang) = value("--lang") {
        ui.invoke_set_language(lang.into());
    }
    if let Some(url) =
        value("--url").filter(|u| u.starts_with("http://") || u.starts_with("https://"))
    {
        let st = Station {
            name: url.clone(),
            url: url.clone(),
            ..Default::default()
        };
        play(ui, st, url, None);
    } else if let Some(name) = value("--station") {
        play_station_named(ui, &name);
    } else if let Some(text) = value("--search") {
        ui.set_search_text(text.as_str().into());
        let then_play = has("--play");
        set_results_then(ui, &text, move |ui| {
            if then_play && let Some(st) = station_at(0) {
                ui.set_selected(0);
                let url = st.url.clone();
                play(ui, st, url, Some(0));
            }
        });
    } else if has("--play") && !ui.get_playing() {
        ui.invoke_toggle_play();
    }
    if has("--toggle") || (has("--stop") && ui.get_playing()) {
        ui.invoke_toggle_play();
    }
    if has("--mute") {
        ui.invoke_toggle_mute();
    }
    if has("--next") {
        ui.invoke_next();
    }
    if has("--prev") {
        ui.invoke_prev();
    }
    if has("--record") {
        ui.invoke_toggle_record();
    }
    if let Some(m) = value("--sleep")
        .or_else(|| value("--duration"))
        .and_then(|m| m.parse::<i32>().ok())
    {
        set_sleep(ui, m);
    }
}

/// `--station <name|uuid>`: play the station with this database id, else
/// the one with exactly this name (any letter case), else the best match.
fn play_station_named(ui: &MainWindow, name: &str) {
    let Some(db) = STATE.with(|s| s.borrow().db.clone()) else {
        return;
    };
    let found = db.by_uuid(name.trim()).ok().flatten().or_else(|| {
        let q = radiopyra_stations::db::SearchQuery {
            text: name.to_string(),
            limit: 50,
            ..Default::default()
        };
        let hits = db.search(&q).unwrap_or_default();
        let wanted = name.trim().to_lowercase();
        hits.iter()
            .find(|s| s.name.trim().to_lowercase() == wanted)
            .cloned()
            .or_else(|| hits.into_iter().next())
    });
    match found {
        Some(st) => {
            let url = st.url.clone();
            play(ui, st, url, None);
        }
        None => ui.set_status_text(tr!("Nie znaleziono stacji „{name}”", name = name).into()),
    }
}

/// A playlist, `.url` shortcut or `.asx` file dropped on the window plays
/// the station it points to (spec F2.11).
fn accept_dropped_files(ui: &MainWindow) {
    use slint::winit_030::{EventResult, WinitWindowAccessor, winit::event::WindowEvent};
    let weak = ui.as_weak();
    ui.window().on_winit_window_event(move |_, event| {
        if let WindowEvent::DroppedFile(path) = event {
            let path = path.clone();
            let weak = weak.clone();
            // outside winit's event handler: playing opens the audio device
            Timer::single_shot(Duration::ZERO, move || {
                let Some(ui) = weak.upgrade() else { return };
                let text = std::fs::read(&path)
                    .ok()
                    .filter(|b| b.len() < 1 << 20)
                    .map(|b| String::from_utf8_lossy(&b).into_owned())
                    .unwrap_or_default();
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                match radiopyra_app::playlist_files::station_from_file(name, &text) {
                    Some((title, url)) => {
                        let st = Station {
                            name: title,
                            url: url.clone(),
                            ..Default::default()
                        };
                        play(&ui, st, url, None);
                    }
                    None => ui.set_status_text(
                        tr!("W pliku nie ma adresu radiostacji: {name}", name = name).into(),
                    ),
                }
            });
        }
        EventResult::Propagate
    });
}

/// Show the main window (also from the tray or minimised) and focus it.
pub(crate) fn show_window(ui: &MainWindow) {
    let _ = ui.show();
    ui.window().set_minimized(false);
    let title = [ui.get_track_title(), ui.get_station_name()]
        .into_iter()
        .find(|t| !t.is_empty())
        .map(|t| t.to_string())
        .unwrap_or_else(|| "RadioPyra".into());
    // after the window had a moment to appear
    Timer::single_shot(Duration::from_millis(50), move || {
        titlebar::bring_to_front(&title)
    });
}

// ------------------------------------------------------------------ tray

fn create_tray(ui: &MainWindow) {
    let Ok(tray) = PyraTray::new() else { return };
    let w = ui.as_weak();
    tray.on_toggle_window({
        let w = w.clone();
        move || {
            if let Some(ui) = w.upgrade() {
                if ui.window().is_visible() && !ui.window().is_minimized() {
                    hide_to_tray(&ui);
                } else {
                    show_window(&ui);
                }
                sync_tray(&ui);
            }
        }
    });
    macro_rules! forward {
        ($on:ident, $invoke:ident) => {{
            let w = w.clone();
            tray.$on(move || {
                if let Some(ui) = w.upgrade() {
                    ui.$invoke();
                    sync_tray(&ui);
                }
            });
        }};
    }
    forward!(on_toggle_play, invoke_toggle_play);
    forward!(on_toggle_mute, invoke_toggle_mute);
    forward!(on_toggle_record, invoke_toggle_record);
    forward!(on_next, invoke_next);
    forward!(on_prev, invoke_prev);
    forward!(on_quit, invoke_quit);
    tray.on_play_favorite({
        let w = w.clone();
        move |i| {
            if let Some(ui) = w.upgrade() {
                ui.invoke_play_favorite(i);
                sync_tray(&ui);
            }
        }
    });
    ui.on_hide_to_tray({
        let w = w.clone();
        move || {
            if let Some(ui) = w.upgrade() {
                hide_to_tray(&ui);
            }
        }
    });
    tray.set_favorites(ui.get_favorites());
    tray.set_fav_groups(ui.get_fav_groups());
    TRAY.with(|t| *t.borrow_mut() = Some(tray));
    sync_tray(ui);
    let w = ui.as_weak();
    titlebar::on_notice_click(move |about| {
        if let Some(ui) = w.upgrade() {
            notice_clicked(&ui, about);
        }
    });
}

fn hide_to_tray(ui: &MainWindow) {
    if TRAY.with(|t| t.borrow().is_some()) {
        let _ = ui.hide();
        sync_tray(ui);
    }
}

/// Keep the tray menu and tooltip in step with the player.
fn sync_tray(ui: &MainWindow) {
    // "Minimalizuj do zasobnika": a minimised window goes to the tray
    let to_tray = STATE.with(|s| {
        s.borrow()
            .piwnica
            .as_ref()
            .is_some_and(|p| p.get_bool("tray_minimize", false))
    });
    if to_tray && ui.window().is_visible() && ui.window().is_minimized() {
        let _ = ui.hide();
    }
    TRAY.with(|t| {
        let t = t.borrow();
        let Some(t) = t.as_ref() else { return };
        t.set_playing(ui.get_playing());
        t.set_muted(ui.get_muted());
        t.set_recording(ui.get_recording());
        t.set_window_shown(ui.window().is_visible() && !ui.window().is_minimized());
        let station = ui.get_station_name();
        let track = ui.get_track_title();
        let tip = match (station.is_empty(), track.is_empty()) {
            (true, _) => "RadioPyra".to_string(),
            (false, true) => format!("RadioPyra – {station}"),
            (false, false) => format!("{station}\n{track}"),
        };
        // Windows limits tray tooltips to 127 characters
        let tip: String = tip.chars().take(127).collect();
        if t.get_tip() != tip.as_str() {
            t.set_tip(tip.into());
        }
    });
}

// ------------------------------------------------------------------ hotkeys

/// (Re)register media keys and global shortcuts from the settings; returns
/// how many keys are taken by other programs.
pub(crate) fn configure_hotkeys() -> usize {
    let (media, global) = STATE.with(|s| {
        s.borrow()
            .piwnica
            .as_ref()
            .map(|p| {
                (
                    p.get_bool("media_keys", true),
                    p.get_bool("global_hotkeys", false),
                )
            })
            .unwrap_or((true, false))
    });
    // with the system's media panel up, the system delivers the media keys
    media::set_wanted(media);
    let media_keys = media && !media::active();
    HOTKEYS.with(|h| {
        h.borrow_mut()
            .as_mut()
            .map(|h| h.configure(media_keys, global))
            .unwrap_or(0)
    })
}

/// A button pressed in the system's media panel (or a media key it got).
fn media_command(ui: &MainWindow, command: media::Command) {
    use media::Command::*;
    match command {
        Play if !ui.get_playing() => ui.invoke_toggle_play(),
        Pause | Stop if ui.get_playing() => ui.invoke_toggle_play(),
        Toggle => ui.invoke_toggle_play(),
        Next => ui.invoke_next(),
        Prev => ui.invoke_prev(),
        Raise => show_window(ui),
        _ => {}
    }
    sync_tray(ui);
}

/// Show the station, song and cover in the system's media panel.
fn sync_media(ui: &MainWindow) {
    if !media::active() {
        return;
    }
    let track = ui.get_track_title().to_string();
    let cover = COVER.with(|c| {
        c.borrow()
            .as_ref()
            .filter(|(title, _)| *title == track)
            .map(|(_, file)| file.clone())
    });
    media::update(&media::NowPlaying {
        playing: ui.get_playing(),
        station: ui.get_station_name().to_string(),
        track,
        cover,
    });
}

fn hotkey_action(ui: &MainWindow, action: hotkeys::Action) {
    use hotkeys::Action::*;
    match action {
        TogglePlay => ui.invoke_toggle_play(),
        Stop => {
            if ui.get_playing() {
                ui.invoke_toggle_play();
            }
        }
        Mute => ui.invoke_toggle_mute(),
        Record => ui.invoke_toggle_record(),
        Next => ui.invoke_next(),
        Prev => ui.invoke_prev(),
        ShowHide => {
            if ui.window().is_visible() && !ui.window().is_minimized() {
                if TRAY.with(|t| t.borrow().is_some()) {
                    hide_to_tray(ui);
                } else {
                    ui.window().set_minimized(true);
                }
            } else {
                show_window(ui);
            }
        }
        VolumeUp | VolumeDown => {
            let step = if action == VolumeUp { 0.05 } else { -0.05 };
            let v = (ui.get_volume() + step).clamp(0.0, 1.0);
            ui.set_volume(v);
            ui.invoke_volume_changed(v);
        }
    }
    sync_tray(ui);
}

/// "Wycisz, gdy sesja użytkownika jest zablokowana".
fn check_session_lock(ui: &MainWindow) {
    let (enabled, lock_muted) = STATE.with(|s| {
        let s = s.borrow();
        let on = s
            .piwnica
            .as_ref()
            .is_some_and(|p| p.get_bool("mute_on_lock", false));
        (on, s.lock_muted)
    });
    if !enabled && !lock_muted {
        return;
    }
    let locked = enabled && titlebar::session_locked();
    if locked && !lock_muted && !ui.get_muted() {
        ui.invoke_toggle_mute();
        STATE.with(|s| s.borrow_mut().lock_muted = true);
    } else if !locked && lock_muted {
        if ui.get_muted() {
            ui.invoke_toggle_mute();
        }
        STATE.with(|s| s.borrow_mut().lock_muted = false);
    }
}
