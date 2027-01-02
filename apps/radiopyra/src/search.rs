//! Station search on its own thread, so typing never waits for the
//! database. Broad queries (one letter matches ~40 000 stations) take up to
//! ~100 ms to rank; meanwhile the window keeps responding, and only the
//! newest query's result is shown.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use radiopyra_stations::db::{SearchQuery, StationDb};

/// The result of request `generation`: ids of all matches in display order.
pub type Done = Box<dyn FnOnce(u64, Vec<i64>) + Send>;

struct Job {
    generation: u64,
    db: PathBuf,
    query: SearchQuery,
    done: Done,
}

enum Message {
    Search(Job),
    /// Close the database file, then answer.
    Close(Sender<()>),
}

static WORKER: OnceLock<Mutex<Sender<Message>>> = OnceLock::new();

/// Find the matches of `query` in the database file `db`; `done` runs on
/// the search thread (newer requests replace waiting older ones).
pub fn request(generation: u64, db: PathBuf, query: SearchQuery, done: Done) {
    let tx = WORKER.get_or_init(|| {
        let (tx, rx) = channel::<Message>();
        std::thread::Builder::new()
            .name("search".into())
            .spawn(move || worker(rx))
            .expect("search thread");
        Mutex::new(tx)
    });
    if let Ok(tx) = tx.lock() {
        let _ = tx.send(Message::Search(Job {
            generation,
            db,
            query,
            done,
        }));
    }
}

/// Close the search thread's database file, so that it can be replaced; the
/// next search opens it anew. A search still waiting is dropped without an
/// answer. Returns `false` if the thread did not answer in time.
pub fn close() -> bool {
    let Some(tx) = WORKER.get() else {
        return true; // nothing was searched yet
    };
    let (done, closed) = channel();
    tx.lock()
        .is_ok_and(|tx| tx.send(Message::Close(done)).is_ok())
        && closed.recv_timeout(Duration::from_secs(2)).is_ok()
}

fn worker(rx: Receiver<Message>) {
    let mut conn: Option<(PathBuf, StationDb)> = None;
    while let Ok(first) = rx.recv() {
        // only the newest query matters
        let mut newest = None;
        for message in std::iter::once(first).chain(rx.try_iter()) {
            match message {
                Message::Search(job) => newest = Some(job),
                Message::Close(done) => {
                    newest = None;
                    conn = None;
                    let _ = done.send(());
                }
            }
        }
        let Some(job) = newest else { continue };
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
