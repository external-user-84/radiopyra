//! Station search on its own thread, so typing never waits for the
//! database. Broad queries (one letter matches ~40 000 stations) take up to
//! ~100 ms to rank; meanwhile the window keeps responding, and only the
//! newest query's result is shown.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, OnceLock};

use radiopyra_stations::db::{SearchQuery, StationDb};

/// The result of request `generation`: ids of all matches in display order.
pub type Done = Box<dyn FnOnce(u64, Vec<i64>) + Send>;

struct Job {
    generation: u64,
    db: PathBuf,
    query: SearchQuery,
    done: Done,
}

static WORKER: OnceLock<Mutex<Sender<Job>>> = OnceLock::new();

/// Find the matches of `query` in the database file `db`; `done` runs on
/// the search thread (newer requests replace waiting older ones).
pub fn request(generation: u64, db: PathBuf, query: SearchQuery, done: Done) {
    let tx = WORKER.get_or_init(|| {
        let (tx, rx) = channel::<Job>();
        std::thread::Builder::new()
            .name("search".into())
            .spawn(move || worker(rx))
            .expect("search thread");
        Mutex::new(tx)
    });
    if let Ok(tx) = tx.lock() {
        let _ = tx.send(Job {
            generation,
            db,
            query,
            done,
        });
    }
}

fn worker(rx: Receiver<Job>) {
    let mut conn: Option<(PathBuf, StationDb)> = None;
    while let Ok(mut job) = rx.recv() {
        // only the newest query matters
        while let Ok(newer) = rx.try_recv() {
            job = newer;
        }
        if conn.as_ref().is_none_or(|(p, _)| *p != job.db) {
            conn = StationDb::open(&job.db).ok().map(|d| (job.db.clone(), d));
        }
        // a panic must not end the thread: searching would stop working
        let ids = radiopyra_engine::player::catch_panic(|| {
            Ok(conn
                .as_ref()
                .and_then(|(_, db)| db.ids(&job.query).ok())
                .unwrap_or_default())
        })
        .unwrap_or_default();
        (job.done)(job.generation, ids);
    }
}
