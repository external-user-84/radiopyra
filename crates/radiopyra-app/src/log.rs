//! Local error log (spec F11.4): `radiopyra.log` in the data folder, never
//! sent anywhere. When it passes 2.5 MB it becomes `radiopyra.log.1`
//! (replacing the older one), so both together stay under 5 MB.
//! Panics anywhere in the program are written here too.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const FILE: &str = "radiopyra.log";
const ROTATE_AT: u64 = 2_500_000;

static PATH: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Log into `dir` from now on and record panics there as well.
pub fn init(dir: &Path) {
    let _ = std::fs::create_dir_all(dir);
    if let Ok(mut p) = PATH.lock() {
        *p = Some(dir.join(FILE));
    }
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let place = info
            .location()
            .map(|l| format!(" at {}:{}", l.file(), l.line()))
            .unwrap_or_default();
        let msg = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_default();
        let thread = std::thread::current();
        error(&format!(
            "panic in thread '{}'{place}: {msg}",
            thread.name().unwrap_or("?")
        ));
        previous(info);
    }));
}

/// Write one line (with date and time) to the log and to stderr.
pub fn error(message: &str) {
    eprintln!("{message}");
    let Ok(guard) = PATH.lock() else { return };
    let Some(path) = guard.as_ref() else { return };
    write_line(
        path,
        &format!(
            "{} {message}",
            chrono::Local::now().format("%Y-%m-%d %H:%M:%S")
        ),
    );
}

fn write_line(path: &Path, line: &str) {
    if std::fs::metadata(path).is_ok_and(|m| m.len() > ROTATE_AT) {
        let _ = std::fs::rename(path, path.with_extension("log.1"));
    }
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(f, "{}", line.replace(['\r', '\n'], " "));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotates_at_the_limit() {
        let dir = std::env::temp_dir().join(format!("radiopyra-log-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(FILE);
        let big = "x".repeat(1000);
        for _ in 0..2600 {
            write_line(&path, &big);
        }
        let old = std::fs::metadata(path.with_extension("log.1"))
            .unwrap()
            .len();
        let new = std::fs::metadata(&path).unwrap().len();
        assert!(old > ROTATE_AT && old < ROTATE_AT + 2000, "{old}");
        assert!(new < 200_000, "{new}");
        write_line(&path, "line\nwith break");
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.ends_with("line with break\n"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
