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
// In the full-screen frame (claude-style-viewport) the line is *pinned*: drawn on the frame's hint
// row, just above the input, for as long as the command runs (output scrolls above it), instead of
// on the current line.
//
// Only at a terminal on Unix; elsewhere `Activity` does nothing.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

/// Frames of the spinner, one per 100 ms.
const FRAMES: &[&str] = &["·", "✢", "✳", "✶", "✻", "✽", "✻", "✶", "✳", "✢"];

/// What the spinner line says after `secs` seconds (frame `tick`): `Working` while a command
/// runs, `Thinking` while the model writes its answer.
pub fn spinner_line(label: &str, tick: usize, secs: u64) -> String {
    format!(
        "{} {label}… ({secs}s · esc to stop)",
        FRAMES[tick % FRAMES.len()]
    )
}

struct Shared {
    stop: AtomicBool,
    quiet: AtomicBool,
    /// Held while drawing or clearing, and true while the spinner line is on screen.
    drawn: Mutex<bool>,
    /// Draw on the full-screen frame's hint row instead of the current line (and never go quiet).
    pinned: bool,
    /// The word on the line: "Working" or "Thinking" (drawn by the Unix-only spinner).
    #[cfg_attr(not(unix), allow(dead_code))]
    label: &'static str,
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
        Self::begin(cancel, color, false, "Working")
    }

    /// The same in the full-screen frame: the line sits on the hint row above the input.
    pub fn start_pinned(cancel: Arc<AtomicBool>, color: bool) -> Self {
        Self::begin(cancel, color, true, "Working")
    }

    /// "✻ Thinking… (2s · esc to stop)" while the model writes its answer (live.rs); Esc sets
    /// `cancel`, which stops the generation.
    pub fn thinking(cancel: Arc<AtomicBool>, color: bool, pinned: bool) -> Self {
        Self::begin(cancel, color, pinned, "Thinking")
    }

    fn begin(cancel: Arc<AtomicBool>, color: bool, pinned: bool, label: &'static str) -> Self {
        let shared = Arc::new(Shared {
            stop: AtomicBool::new(false),
            quiet: AtomicBool::new(false),
            drawn: Mutex::new(false),
            pinned,
            label,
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

    /// Hide the spinner for good: the command is printing its own lines now. (A pinned spinner
    /// stays: the output scrolls above it, so the two never mix.)
    pub fn quiet(&self) {
        if self.shared.pinned || self.shared.quiet.swap(true, Ordering::Relaxed) {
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
            if n > 0 && is_stop_key(&buf[..n as usize]) {
                cancel.store(true, Ordering::Relaxed);
            }
        }
        let mut drawn = shared.drawn.lock().unwrap_or_else(|e| e.into_inner());
        if shared.stop.load(Ordering::Relaxed) {
            if *drawn {
                paint(shared.pinned, "");
            }
            return;
        }
        if !shared.quiet.load(Ordering::Relaxed) {
            let line = spinner_line(shared.label, tick, started.elapsed().as_secs());
            if color {
                paint(shared.pinned, &format!("\x1b[2m{line}\x1b[0m"));
            } else {
                paint(shared.pinned, &line);
            }
            *drawn = true;
        }
        tick += 1;
    }
}

/// Does this read hold a stop key? Ctrl-C anywhere, or Esc pressed on its own. A longer read that
/// starts with Esc is an arrow key or (in the full-screen frame) a mouse-wheel event: not a stop.
#[cfg_attr(not(unix), allow(dead_code))]
fn is_stop_key(bytes: &[u8]) -> bool {
    bytes.contains(&0x03) || bytes == [0x1b]
}

/// Draw `line` (empty clears it): on the current line, or pinned on the frame's hint row. The pinned
/// draw saves and restores the cursor and goes out through the frame's own terminal writer, so it
/// never lands in the middle of a frame redraw.
#[cfg(unix)]
fn paint(pinned: bool, line: &str) {
    if pinned {
        // A screen too short for the hint row gets no spinner (Esc still stops the command).
        if let Some(row) = crate::screen::Screen::idle_hint_row(crate::ui::terminal_height()) {
            let text = format!("\x1b7\x1b[{row};1H\x1b[K {line}\x1b8");
            let _ = crate::frame::write_terminal(text.as_bytes());
        }
    } else {
        eprint!("\r\x1b[K{line}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stop_keys() {
        assert!(is_stop_key(&[0x1b]));
        assert!(is_stop_key(&[0x03]));
        assert!(is_stop_key(b"x\x03"));
        // An arrow key and a mouse-wheel event start with Esc but do not stop the command.
        assert!(!is_stop_key(b"\x1b[A"));
        assert!(!is_stop_key(b"\x1b[<64;10;5M"));
        assert!(!is_stop_key(b"a"));
    }

    #[test]
    fn test_spinner_line() {
        assert_eq!(
            spinner_line("Working", 0, 3),
            "· Working… (3s · esc to stop)"
        );
        assert_eq!(
            spinner_line("Thinking", 1, 2),
            "✢ Thinking… (2s · esc to stop)"
        );
        assert_eq!(
            spinner_line("Working", FRAMES.len(), 0),
            spinner_line("Working", 0, 0)
        );
    }
}
