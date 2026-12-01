//! Single running copy: a second launch hands its command line to the first
//! one (which shows its window and acts on it) and exits.
//!
//! The first instance listens on a local socket (a named pipe on Windows,
//! a socket in the abstract namespace / temp folder elsewhere). The name
//! includes a hash of the data folder, so portable copies and test setups
//! with their own data never talk to each other.

use std::io::{BufRead, BufReader, Write};

use interprocess::local_socket::{GenericNamespaced, ListenerOptions, Stream, prelude::*};

/// Separates arguments in the one-line message.
const SEP: char = '\u{1f}';

fn socket_name() -> String {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    radiopyra_app::paths::data_dir().hash(&mut h);
    let user = std::env::var("USERNAME")
        .or_else(|_| std::env::var("USER"))
        .unwrap_or_default();
    user.hash(&mut h);
    format!("radiopyra-{:016x}.sock", h.finish())
}

/// Try to pass `args` to a running copy. `true` means it took them and this
/// process should exit.
pub fn forward(args: &[String]) -> bool {
    let Ok(name) = socket_name().to_ns_name::<GenericNamespaced>() else {
        return false;
    };
    let Ok(mut conn) = Stream::connect(name) else {
        return false;
    };
    // let the running copy bring its window to the front
    #[cfg(windows)]
    unsafe {
        windows_sys::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(u32::MAX);
    }
    let mut line: String = args.join(&SEP.to_string());
    line = line.replace('\n', " ");
    line.push('\n');
    if conn.write_all(line.as_bytes()).is_err() {
        return false;
    }
    // wait for the acknowledgement so the message is not lost
    let mut ack = String::new();
    BufReader::new(conn).read_line(&mut ack).is_ok() && ack.starts_with("ok")
}

/// Start listening for later launches; `on_args` runs on the listener thread.
pub fn listen(on_args: impl Fn(Vec<String>) + Send + 'static) {
    let Ok(name) = socket_name().to_ns_name::<GenericNamespaced>() else {
        return;
    };
    let Ok(listener) = ListenerOptions::new().name(name).create_sync() else {
        return; // another copy listens already, or no permission: run alone
    };
    std::thread::spawn(move || {
        for conn in listener.incoming().filter_map(Result::ok) {
            let mut reader = BufReader::new(conn);
            let mut line = String::new();
            if reader.read_line(&mut line).is_err() {
                continue;
            }
            let _ = reader.get_mut().write_all(b"ok\n");
            let args: Vec<String> = line
                .trim_end_matches('\n')
                .split(SEP)
                .filter(|a| !a.is_empty())
                .map(str::to_string)
                .collect();
            on_args(args);
        }
    });
}
