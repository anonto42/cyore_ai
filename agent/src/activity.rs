// "Working…" while a command runs, and Esc to stop it (claude-code-style-ui).
//
//   ✻ Working… (3s · esc to stop)
//
// A small thread draws that line on stderr every 100 ms and watches the keyboard: Esc (or
// Ctrl-C) sets the shared `cancel` flag, and the runner then kills the process. The terminal is
// in raw mode while this runs, so a single key press arrives at once instead of after Enter;
// the program Cyore runs gets no input (its stdin is closed), so it is not affected. When the
// command starts printing its own lines, `quiet` hides the spinner so the two never mix.
//
// Only at a terminal on Unix; elsewhere `Activity` does nothing.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

/// Frames of the spinner, one per 100 ms.
const FRAMES: &[&str] = &["·", "✢", "✳", "✶", "✻", "✽", "✻", "✶", "✳", "✢"];

/// What the spinner line says after `secs` seconds (frame `tick`).
pub fn spinner_line(tick: usize, secs: u64) -> String {
    format!(
        "{} Working… ({secs}s · esc to stop)",
        FRAMES[tick % FRAMES.len()]
    )
}

struct Shared {
    stop: AtomicBool,
    quiet: AtomicBool,
    /// Held while drawing or clearing, and true while the spinner line is on screen.
    drawn: Mutex<bool>,
}

/// The spinner and Esc watcher for one running command; stopping is dropping it.
pub struct Activity {
    shared: Arc<Shared>,
    handle: Option<JoinHandle<()>>,
    #[cfg(unix)]
    _raw: Option<crate::editor::RawMode>,
}

impl Activity {
    /// Start drawing and watching for Esc, which sets `cancel`. `color` paints the spinner.
    pub fn start(cancel: Arc<AtomicBool>, color: bool) -> Self {
        let shared = Arc::new(Shared {
            stop: AtomicBool::new(false),
            quiet: AtomicBool::new(false),
            drawn: Mutex::new(false),
        });
        #[cfg(unix)]
        {
            let raw = crate::editor::RawMode::enable().ok();
            let thread_shared = shared.clone();
            let handle = std::thread::spawn(move || run(thread_shared, cancel, color));
            Activity {
                shared,
                handle: Some(handle),
                _raw: raw,
            }
        }
        #[cfg(not(unix))]
        {
            let _ = (cancel, color);
            Activity {
                shared,
                handle: None,
            }
        }
    }

    /// Hide the spinner for good: the command is printing its own lines now.
    pub fn quiet(&self) {
        if self.shared.quiet.swap(true, Ordering::Relaxed) {
            return; // already quiet
        }
        let mut drawn = self.shared.drawn.lock().unwrap_or_else(|e| e.into_inner());
        if *drawn {
            eprint!("\r\x1b[K");
            *drawn = false;
        }
    }
}

impl Drop for Activity {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
        // The raw-mode guard is dropped after this, restoring the terminal.
    }
}

/// The thread: every 100 ms, read any keys (Esc or Ctrl-C → cancel) and redraw the line.
#[cfg(unix)]
fn run(shared: Arc<Shared>, cancel: Arc<AtomicBool>, color: bool) {
    let started = std::time::Instant::now();
    let mut tick = 0;
    loop {
        // Wait up to 100 ms for a key; that is also the animation speed.
        let mut fds = libc::pollfd {
            fd: 0,
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: one valid pollfd for stdin.
        if unsafe { libc::poll(&mut fds, 1, 100) } > 0 {
            let mut buf = [0u8; 32];
            // SAFETY: fd 0 is stdin and `buf` is writable for its length.
            let n = unsafe { libc::read(0, buf.as_mut_ptr().cast(), buf.len()) };
            if n > 0 && buf[..n as usize].iter().any(|b| *b == 0x1b || *b == 0x03) {
                cancel.store(true, Ordering::Relaxed);
            }
        }
        let mut drawn = shared.drawn.lock().unwrap_or_else(|e| e.into_inner());
        if shared.stop.load(Ordering::Relaxed) {
            if *drawn {
                eprint!("\r\x1b[K");
            }
            return;
        }
        if !shared.quiet.load(Ordering::Relaxed) {
            let line = spinner_line(tick, started.elapsed().as_secs());
            if color {
                eprint!("\r\x1b[K\x1b[2m{line}\x1b[0m");
            } else {
                eprint!("\r\x1b[K{line}");
            }
            *drawn = true;
        }
        tick += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spinner_line() {
        assert_eq!(spinner_line(0, 3), "· Working… (3s · esc to stop)");
        assert_eq!(spinner_line(FRAMES.len(), 0), spinner_line(0, 0));
    }
}
