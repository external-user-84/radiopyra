//! Cooperative cancellation that can also interrupt blocking I/O.
//!
//! Network reads block for up to the read timeout, and an FFmpeg child may sit
//! waiting on a socket of its own. `Cancel` therefore keeps handles to every
//! socket and child process it is told about, and closes or kills them when
//! cancelled, so stopping a station is immediate.

use std::net::{Shutdown, TcpStream};
use std::process::Child;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Default)]
pub struct Cancel {
    flag: AtomicBool,
    sockets: Mutex<Vec<TcpStream>>,
    children: Mutex<Vec<Arc<Mutex<Child>>>>,
}

impl Cancel {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::SeqCst)
    }

    pub fn cancel(&self) {
        self.flag.store(true, Ordering::SeqCst);
        if let Ok(mut sockets) = self.sockets.lock() {
            for s in sockets.drain(..) {
                let _ = s.shutdown(Shutdown::Both);
            }
        }
        if let Ok(mut children) = self.children.lock() {
            for c in children.drain(..) {
                if let Ok(mut c) = c.lock() {
                    let _ = c.kill();
                }
            }
        }
    }

    /// Remember a socket so that `cancel()` can shut it down.
    pub fn register_socket(&self, socket: TcpStream) {
        if self.is_cancelled() {
            let _ = socket.shutdown(Shutdown::Both);
            return;
        }
        if let Ok(mut sockets) = self.sockets.lock() {
            sockets.push(socket);
        }
    }

    /// Remember a child process so that `cancel()` can kill it.
    pub fn register_child(&self, child: Arc<Mutex<Child>>) {
        if self.is_cancelled() {
            if let Ok(mut c) = child.lock() {
                let _ = c.kill();
            }
            return;
        }
        if let Ok(mut children) = self.children.lock() {
            children.push(child);
        }
    }
}
