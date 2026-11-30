//! RadioPyra desktop application (Slint UI).
//!
//! M1 scope: open or download the station database, search as you type,
//! browse all stations in a virtualised list, play with the in-process
//! FFmpeg decoder, show station/track/status, change volume.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod stations_model;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use radiopyra_app::{library, paths};
use radiopyra_engine::player::{self, PlayerEvent, PlayerHandle, PlayerOptions};
use radiopyra_stations::db::StationDb;
use radiopyra_stations::model::Station;
use radiopyra_stations::update::UpdateOutcome;
use slint::{ComponentHandle, ModelRc, SharedString, Weak};

use stations_model::StationsModel;

slint::include_modules!();

#[derive(Default)]
struct AppState {
    db: Option<Rc<StationDb>>,
    model: Option<Rc<StationsModel>>,
    player: Option<PlayerHandle>,
    current: Option<Station>,
    volume: f32,
    /// From the command line: search text and whether to play the first hit.
    startup: Option<(String, bool)>,
}

thread_local! {
    static STATE: RefCell<AppState> = RefCell::new(AppState { volume: 0.7, ..Default::default() });
}

/// Incremented on every play/stop; events from an older player are ignored.
static GENERATION: AtomicU64 = AtomicU64::new(0);

fn main() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;
    let dir = paths::db_dir();
    let startup = parse_args();
    STATE.with(|s| s.borrow_mut().startup = startup);

    ui.on_search({
        let weak = ui.as_weak();
        move |text| {
            if let Some(ui) = weak.upgrade() {
                set_results(&ui, &text);
            }
        }
    });

    ui.on_play_row({
        let weak = ui.as_weak();
        move |row| {
            let station = STATE.with(|s| {
                let s = s.borrow();
                s.model
                    .as_ref()
                    .and_then(|m| m.station(row.max(0) as usize))
            });
            if let (Some(st), Some(ui)) = (station, weak.upgrade()) {
                play(&ui, st);
            }
        }
    });

    ui.on_toggle_play({
        let weak = ui.as_weak();
        move || {
            let Some(ui) = weak.upgrade() else { return };
            if ui.get_playing() {
                stop(&ui);
            } else {
                let station = STATE.with(|s| {
                    let s = s.borrow();
                    s.current.clone().or_else(|| {
                        let sel = ui.get_selected().max(0) as usize;
                        s.model.as_ref().and_then(|m| m.station(sel))
                    })
                });
                if let Some(st) = station {
                    play(&ui, st);
                }
            }
        }
    });

    ui.on_volume_changed(|v| {
        let gain = perceptual(v);
        STATE.with(|s| {
            let mut s = s.borrow_mut();
            s.volume = v;
            if let Some(p) = &s.player {
                p.set_volume(gain);
            }
        });
    });

    load_database(&ui, dir);
    ui.run()
}

/// Slider position → gain. A squared curve sounds even across the range.
fn perceptual(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    v * v
}

fn load_database(ui: &MainWindow, dir: std::path::PathBuf) {
    match library::open_installed(&dir) {
        Ok(Some(db)) => {
            install_db(ui, db);
            // Check for a newer database in the background; it is activated
            // on the next start (an open database cannot be replaced on Windows).
            let weak = ui.as_weak();
            std::thread::spawn(move || {
                if let Ok(UpdateOutcome::Downloaded { version, .. }) =
                    library::download_update(&dir)
                {
                    let _ = weak.upgrade_in_event_loop(move |ui| {
                        let text = format!("{}  ·  pobrano nowszą bazę ({}), zostanie użyta po ponownym uruchomieniu", ui.get_db_text(), short_date(&version));
                        ui.set_db_text(text.into());
                    });
                }
            });
        }
        Ok(None) => {
            ui.set_db_text("Pobieranie bazy stacji z radiopyra.com…".into());
            ui.set_status_text("Pierwsze uruchomienie: pobieram bazę stacji (ok. 8 MB)".into());
            let weak = ui.as_weak();
            std::thread::spawn(move || {
                let result = library::download_update(&dir).map_err(|e| e.to_string());
                let _ = weak.upgrade_in_event_loop(move |ui| {
                    match result
                        .and_then(|_| library::open_installed(&dir).map_err(|e| e.to_string()))
                    {
                        Ok(Some(db)) => {
                            install_db(&ui, db);
                            ui.set_status_text("Wybierz stację z listy".into());
                        }
                        Ok(None) => ui.set_db_text("Baza stacji niedostępna".into()),
                        Err(e) => {
                            ui.set_db_text(format!("Nie udało się pobrać bazy stacji: {e}").into())
                        }
                    }
                });
            });
        }
        Err(e) => ui.set_db_text(format!("Błąd bazy stacji: {e}").into()),
    }
}

fn install_db(ui: &MainWindow, db: StationDb) {
    let version = db.version().unwrap_or_default();
    let count = db.station_count().unwrap_or(0);
    ui.set_db_text(
        format!(
            "Baza: {} stacji  ·  aktualizacja {}  ·  dane: Radio-Browser.info",
            thousands(count),
            short_date(&version)
        )
        .into(),
    );
    STATE.with(|s| s.borrow_mut().db = Some(Rc::new(db)));
    let startup = STATE.with(|s| s.borrow_mut().startup.take());
    if let Some((text, play_first)) = startup {
        ui.set_search_text(text.as_str().into());
        set_results(ui, &text);
        if play_first {
            let first = STATE.with(|s| s.borrow().model.as_ref().and_then(|m| m.station(0)));
            if let Some(st) = first {
                ui.set_selected(0);
                play(ui, st);
            }
        }
    } else {
        set_results(ui, &ui.get_search_text());
    }
}

/// Command line (spec F6.4, subset for M1):
/// `--search <text>` fills the search box, `--play` plays the first result.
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
    STATE.with(|s| s.borrow_mut().model = Some(model));
}

fn play(ui: &MainWindow, station: Station) {
    let generation = GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let (tx, rx) = crossbeam_channel::unbounded();
    let volume = STATE.with(|s| s.borrow().volume);
    let opts = PlayerOptions {
        volume: perceptual(volume),
        ..Default::default()
    };
    let handle = player::play(&station.url, opts, tx);

    ui.set_station_name(SharedString::from(station.name.as_str()));
    ui.set_track_title("".into());
    ui.set_codec_text("".into());
    ui.set_status_text("Łączenie…".into());
    ui.set_playing(true);

    STATE.with(|s| {
        let mut s = s.borrow_mut();
        if let Some(old) = s.player.take() {
            old.cancel(); // its thread finishes on its own
        }
        s.player = Some(handle);
        s.current = Some(station);
    });

    let weak = ui.as_weak();
    std::thread::spawn(move || forward_events(weak, rx, generation));
}

fn stop(ui: &MainWindow) {
    GENERATION.fetch_add(1, Ordering::SeqCst);
    STATE.with(|s| {
        if let Some(p) = s.borrow_mut().player.take() {
            p.cancel();
        }
    });
    ui.set_playing(false);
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
        PlayerEvent::Connected(_) => ui.set_status_text("Buforowanie…".into()),
        PlayerEvent::Codec(c) => ui.set_codec_text(c.into()),
        PlayerEvent::Playing { startup_ms, .. } => ui.set_status_text(
            format!("Gra  ·  start {:.1} s", startup_ms as f64 / 1000.0)
                .replace('.', ",")
                .into(),
        ),
        PlayerEvent::Title(t) => ui.set_track_title(t.into()),
        PlayerEvent::Error(e) => {
            ui.set_status_text(format!("Błąd: {e}").into());
            ui.set_playing(false);
        }
        PlayerEvent::Stopped
            if ui.get_playing() => {
                ui.set_playing(false);
                if !ui.get_status_text().starts_with("Błąd") {
                    ui.set_status_text("Zatrzymano".into());
                }
            }
        _ => {}
    }
}

fn thousands(n: i64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push('\u{a0}');
        }
        out.push(c);
    }
    out
}

/// `2026-11-30T21:45:14Z` → `30.11.2026`
fn short_date(rfc3339: &str) -> String {
    let d = rfc3339.get(..10).unwrap_or(rfc3339);
    let parts: Vec<&str> = d.split('-').collect();
    if parts.len() == 3 {
        format!("{}.{}.{}", parts[2], parts[1], parts[0])
    } else {
        d.to_string()
    }
}
