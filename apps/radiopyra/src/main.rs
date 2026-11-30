//! RadioPyra desktop application (Slint UI).
//!
//! Classic RadioSure-style window: search, browse all stations, play with
//! the in-process FFmpeg decoder, spectrum, buffer, volume/mute, prev/next,
//! compact mode, clipboard, station home page link.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod stations_model;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use radiopyra_app::{library, paths};
use radiopyra_engine::player::{self, PlayerEvent, PlayerHandle, PlayerOptions};
use radiopyra_engine::spectrum::Analyzer;
use radiopyra_stations::db::StationDb;
use radiopyra_stations::model::Station;
use slint::{ComponentHandle, Model, ModelRc, SharedString, Timer, TimerMode, VecModel, Weak};

use stations_model::StationsModel;

slint::include_modules!();

const BANDS: usize = 24;

struct AppState {
    db: Option<Rc<StationDb>>,
    model: Option<Rc<StationsModel>>,
    player: Option<PlayerHandle>,
    current: Option<Station>,
    /// Row of the current station in the current result list, if known.
    current_row: Option<usize>,
    volume: f32,
    muted: bool,
    playing_since: Option<Instant>,
    /// Rotating top line: index into [home page, station, track].
    rotate_step: usize,
    analyzer: Analyzer,
    last_frame: Instant,
    /// From the command line: search text and whether to play the first hit.
    startup: Option<(String, bool)>,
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
            rotate_step: 0,
            analyzer: Analyzer::new(BANDS),
            last_frame: Instant::now(),
            startup: None,
        }
    }
}

thread_local! {
    static STATE: RefCell<AppState> = RefCell::new(AppState::default());
}

/// Incremented on every play/stop; events from an older player are ignored.
static GENERATION: AtomicU64 = AtomicU64::new(0);

fn main() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;
    let dir = paths::db_dir();
    STATE.with(|s| s.borrow_mut().startup = parse_args());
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

    let levels = Rc::new(VecModel::from(vec![0.0f32; BANDS]));
    let peaks = Rc::new(VecModel::from(vec![0.0f32; BANDS]));
    ui.set_spectrum(ModelRc::from(levels.clone()));
    ui.set_peaks(ModelRc::from(peaks.clone()));

    wire_callbacks(&ui);

    // Spectrum and buffer while playing. The software renderer redraws the
    // window on every frame (~1 ms each), so 20 fps keeps playback around 3%
    // CPU; when the window is minimised or hidden nothing is drawn (~1.25%).
    let frame_timer = Timer::default();
    {
        let weak = ui.as_weak();
        let fps: u64 = std::env::var("RADIOPYRA_FPS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(20);
        // fps 0 = no spectrum (measurement)
        let interval = Duration::from_millis(1000u64.checked_div(fps).unwrap_or(3_600_000));
        frame_timer.start(TimerMode::Repeated, interval, move || {
            if let Some(ui) = weak.upgrade() {
                on_frame(&ui, &levels, &peaks);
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
    load_database(&ui, dir);
    ui.run()
}

fn wire_callbacks(ui: &MainWindow) {
    ui.on_search({
        let weak = ui.as_weak();
        move |text| {
            if let Some(ui) = weak.upgrade() {
                set_results(&ui, &text);
            }
        }
    });

    ui.on_select_row({
        let weak = ui.as_weak();
        move |row| {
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

    ui.on_open_link(|| {
        let home = STATE.with(|s| s.borrow().current.as_ref().and_then(|c| c.homepage.clone()));
        if let Some(url) = home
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
                ui.set_status_text("Schowek nie zawiera adresu http(s)".into());
            }
        }
    });

    ui.on_quit(|| {
        STATE.with(|s| {
            if let Some(p) = s.borrow_mut().player.take() {
                p.cancel();
            }
        });
        let _ = slint::quit_event_loop();
    });
}

fn set_clipboard(text: &str) {
    if let Ok(mut c) = arboard::Clipboard::new() {
        let _ = c.set_text(text.to_string());
    }
}

fn station_at(row: i32) -> Option<Station> {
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

fn on_frame(ui: &MainWindow, levels: &VecModel<f32>, peaks: &VecModel<f32>) {
    let window = ui.window();
    if window.is_minimized() || !window.is_visible() {
        return;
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
    if ui.get_compact() && !playing && lv.iter().all(|v| *v == 0.0) {
        return;
    }
    for (i, v) in lv.iter().enumerate() {
        if levels.row_data(i) != Some(*v) {
            levels.set_row_data(i, *v);
        }
    }
    for (i, v) in pk.iter().enumerate() {
        if peaks.row_data(i) != Some(*v) {
            peaks.set_row_data(i, *v);
        }
    }
    ui.set_buffer_percent(buffer as i32);
}

fn on_second(ui: &MainWindow) {
    let since = STATE.with(|s| s.borrow().playing_since);
    if let Some(t) = since
        && ui.get_playing()
    {
        let secs = t.elapsed().as_secs();
        let time = if secs >= 3600 {
            format!("{}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60)
        } else {
            format!("{:02}:{:02}", secs / 60, secs % 60)
        };
        ui.set_status_text(format!("Odtwarzanie ({time})").into());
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
    let mut items: Vec<(String, bool)> = Vec::new();
    if let Some(h) = home {
        items.push((h, true));
    }
    if let Some(n) = name {
        items.push((n, false));
    }
    if !track.is_empty() {
        items.push((track, false));
    }
    if items.is_empty() {
        items.push(("RadioPyra – radio internetowe".into(), false));
    }
    let idx = STATE.with(|s| s.borrow().rotate_step / 5) % items.len();
    let (text, link) = items.swap_remove(idx);
    ui.set_rotated_text(text.into());
    ui.set_rotated_is_link(link);
}

fn load_database(ui: &MainWindow, dir: std::path::PathBuf) {
    match library::open_installed(&dir) {
        Ok(Some(db)) => {
            install_db(ui, db);
            // Check for a newer database in the background; it is activated
            // on the next start (an open database cannot be replaced on Windows).
            std::thread::spawn(move || {
                let _ = library::download_update(&dir);
            });
        }
        Ok(None) => {
            ui.set_status_text("Pobieranie bazy stacji…".into());
            let weak = ui.as_weak();
            std::thread::spawn(move || {
                let result = library::download_update(&dir).map_err(|e| e.to_string());
                let _ = weak.upgrade_in_event_loop(move |ui| {
                    match result
                        .and_then(|_| library::open_installed(&dir).map_err(|e| e.to_string()))
                    {
                        Ok(Some(db)) => {
                            install_db(&ui, db);
                            ui.set_status_text("Zatrzymano".into());
                        }
                        Ok(None) => ui.set_status_text("Baza stacji niedostępna".into()),
                        Err(e) => ui.set_status_text(format!("Brak bazy stacji: {e}").into()),
                    }
                });
            });
        }
        Err(e) => ui.set_status_text(format!("Błąd bazy stacji: {e}").into()),
    }
}

fn install_db(ui: &MainWindow, db: StationDb) {
    STATE.with(|s| s.borrow_mut().db = Some(Rc::new(db)));
    let startup = STATE.with(|s| s.borrow_mut().startup.take());
    if let Some((text, play_first)) = startup {
        ui.set_search_text(text.as_str().into());
        set_results(ui, &text);
        if play_first && let Some(st) = station_at(0) {
            ui.set_selected(0);
            let url = st.url.clone();
            play(ui, st, url, Some(0));
        }
    } else {
        set_results(ui, &ui.get_search_text());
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

fn set_results(ui: &MainWindow, text: &str) {
    let model = STATE.with(|s| {
        let s = s.borrow();
        s.db.as_ref()
            .map(|db| Rc::new(StationsModel::new(db.clone(), text)))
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
}

fn play(ui: &MainWindow, station: Station, url: String, row: Option<usize>) {
    let generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let (tx, rx) = crossbeam_channel::unbounded();
    let (volume, muted) = STATE.with(|s| {
        let s = s.borrow();
        (s.volume, s.muted)
    });
    let opts = PlayerOptions {
        volume: if muted { 0.0 } else { perceptual(volume) },
        ..Default::default()
    };
    let handle = player::play(&url, opts, tx);

    ui.set_station_name(SharedString::from(station.name.as_str()));
    ui.set_track_title("".into());
    ui.set_badge_text(badge(&station).into());
    ui.set_status_text("Łączenie…".into());
    ui.set_buffer_percent(0);
    ui.set_playing(true);

    STATE.with(|s| {
        let mut s = s.borrow_mut();
        if let Some(old) = s.player.take() {
            old.cancel(); // its thread finishes on its own
        }
        s.player = Some(handle);
        s.current = Some(station);
        s.current_row = row;
        s.playing_since = None;
        s.rotate_step = 0;
    });
    update_info_line(ui);

    let weak = ui.as_weak();
    std::thread::spawn(move || forward_events(weak, rx, generation));
}

fn stop(ui: &MainWindow) {
    GENERATION.fetch_add(1, Ordering::SeqCst);
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        if let Some(p) = s.player.take() {
            p.cancel();
        }
        s.playing_since = None;
    });
    ui.set_playing(false);
    ui.set_buffer_percent(0);
    ui.set_status_text("Zatrzymano".into());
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
        PlayerEvent::Connecting(_) => ui.set_status_text("Łączenie…".into()),
        PlayerEvent::Connected(info) => {
            ui.set_status_text("Buforowanie…".into());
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
            STATE.with(|s| s.borrow_mut().playing_since = Some(Instant::now()));
            ui.set_status_text("Odtwarzanie (00:00)".into());
        }
        PlayerEvent::Title(t) => {
            ui.set_track_title(t.into());
            update_info_line(ui);
        }
        PlayerEvent::Error(e) => {
            STATE.with(|s| {
                let mut s = s.borrow_mut();
                s.player = None;
                s.playing_since = None;
            });
            ui.set_status_text(format!("Błąd: {e}").into());
            ui.set_playing(false);
            ui.set_buffer_percent(0);
        }
        PlayerEvent::Stopped if ui.get_playing() => {
            STATE.with(|s| s.borrow_mut().player = None);
            ui.set_playing(false);
            ui.set_buffer_percent(0);
            if !ui.get_status_text().starts_with("Błąd") {
                ui.set_status_text("Zatrzymano".into());
            }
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
