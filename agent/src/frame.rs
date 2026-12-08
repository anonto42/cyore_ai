// Driving the full-screen viewport (add-fullscreen-viewport): this ties the in-memory conversation
// buffer (screen.rs) to the real terminal. On an interactive Unix terminal the agent's output is
// captured into the buffer and the whole frame is redrawn from it, so the conversation scrolls
// inside a fixed bordered box with the input pinned at the bottom, instead of flowing into the
// terminal's own scrollback.
//
// Three small pieces are shared through one `Rc<RefCell<…>>` so the agent can keep using its plain
// `&mut dyn Write` / `&mut dyn BufRead` signatures:
//   * `FrameWriter` — where the agent's output goes (`out`): each write appends to the buffer and
//     redraws the frame. `\x1b[2J` (the `/clear` escape) clears the buffer instead of being shown.
//   * `FrameReader` — where confirmations are read (`input`): each line is typed into the pinned
//     input box with the same line editor, scroll keys and all.
//   * `Frame::read_line_framed` — the main request prompt, driven directly so ↑ uses live history.
//
// The whole module is Unix-only (raw mode and `libc::read`); the agent falls back to plain streamed
// lines everywhere else, so pipes, scripts, tests and non-Unix builds never touch this.
#![cfg(unix)]

use std::cell::RefCell;
use std::io::{self, BufRead, Read, Write};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use crate::editor::{self, Action, Key, LineEditor, RawMode};
use crate::screen::Screen;
use crate::ui::{terminal_height, terminal_width};

/// The latest release worth advertising, filled in by a background check (upgrade::check_latest).
/// `None` until (or unless) a newer release is found.
pub type Updates = Arc<Mutex<Option<String>>>;

/// The buffer and the terminal it is drawn on, shared by the writer, the reader and the prompt.
struct Shared {
    screen: Screen,
    out: io::Stdout,
}

/// The full-screen viewport. Cloneable handles (`writer`, `reader`) point at the same `Shared`.
pub struct Frame {
    shared: Rc<RefCell<Shared>>,
    updates: Updates,
}

impl Frame {
    /// A frame sized to the current terminal. The caller switches to the alternate screen around it
    /// (main.rs) so the real terminal is restored on exit.
    pub fn new(updates: Updates) -> Self {
        let screen = Screen::new(terminal_width(), terminal_height());
        Frame {
            shared: Rc::new(RefCell::new(Shared {
                screen,
                out: io::stdout(),
            })),
            updates,
        }
    }

    /// The update indicator to show at the input box's bottom right, e.g. `v0.11.0 ⬆`, or `None`.
    fn indicator(&self) -> Option<String> {
        self.updates
            .lock()
            .ok()
            .and_then(|u| u.clone())
            .map(|v| format!("v{v} \u{2b06}"))
    }

    /// Redraw the whole frame from the buffer, with `input` on the input row, then park the cursor
    /// after the input text. Re-reads the terminal size first so resizing just works.
    fn render(&self, input: &str) -> io::Result<()> {
        let indicator = self.indicator();
        let mut s = self.shared.borrow_mut();
        s.screen.set_size(terminal_width(), terminal_height());
        let height = terminal_height();
        let frame = s.screen.frame(input, indicator.as_deref());
        let row = Screen::input_row(height);
        let col = Screen::input_cursor_col(crate::screen::visible_width(input));
        write!(s.out, "{frame}\x1b[{row};{col}H")?;
        s.out.flush()
    }

    /// `out` for the agent: output captured into the buffer, redrawn each write.
    pub fn writer(&self) -> FrameWriter {
        FrameWriter {
            shared: Rc::clone(&self.shared),
            updates: Arc::clone(&self.updates),
        }
    }

    /// `input` for the agent's confirmations: one typed line per `read_line`, in the input box.
    pub fn reader(&self, cwd: PathBuf, home: Option<String>) -> FrameReader {
        FrameReader {
            frame: Frame {
                shared: Rc::clone(&self.shared),
                updates: Arc::clone(&self.updates),
            },
            cwd,
            home,
            buf: Vec::new(),
            pos: 0,
        }
    }

    /// Put a finished line of conversation into the buffer (used to echo `› request`). The newline
    /// finishes it so the next output starts on its own line.
    pub fn echo(&self, line: &str) {
        self.shared.borrow_mut().screen.push(&format!("{line}\n"));
    }

    /// Read one line of input in the pinned box, with the full line editor plus conversation
    /// scrolling (PageUp/PageDown, Ctrl-Up/Ctrl-Down, mouse wheel). `None` at end of input (Ctrl-D
    /// on an empty line). `history`/`slash` drive ↑/↓ recall and the slash menu.
    pub fn read_line_framed(
        &self,
        history: &[String],
        slash: &[String],
        cwd: &Path,
        home: Option<&str>,
    ) -> io::Result<Option<String>> {
        // A prompt waiting on this answer (e.g. "Run this? (y/n) ") becomes its own line first.
        self.shared.borrow_mut().screen.flush_partial();
        let _raw = RawMode::enable()?; // cooked mode returns when this drops, even on error
        let mut editor = LineEditor::new(history).with_slash(slash);
        let mut pending: Vec<u8> = Vec::new();
        let mut chunk = [0u8; 256];
        self.render_input(&editor)?;
        loop {
            // SAFETY: fd 0 is stdin and `chunk` is a writable buffer of the length we pass.
            let n = unsafe { libc::read(0, chunk.as_mut_ptr().cast(), chunk.len()) };
            if n < 0 {
                let error = io::Error::last_os_error();
                if error.kind() == io::ErrorKind::Interrupted {
                    self.render_input(&editor)?; // e.g. a window resize; redraw at the new size
                    continue;
                }
                return Err(error);
            }
            if n == 0 {
                return Ok(None); // the terminal went away
            }
            pending.extend_from_slice(&chunk[..n as usize]);
            let (keys, used) = editor::decode(&pending);
            pending.drain(..used);
            let page = self.shared.borrow().screen.page_rows();
            for key in keys {
                match key {
                    Key::ScrollUp => {
                        self.shared.borrow_mut().screen.scroll_up(1);
                    }
                    Key::ScrollDown => {
                        self.shared.borrow_mut().screen.scroll_down(1);
                    }
                    Key::PageUp => {
                        self.shared.borrow_mut().screen.scroll_up(page);
                    }
                    Key::PageDown => {
                        self.shared.borrow_mut().screen.scroll_down(page);
                    }
                    other => match editor.key(other, cwd, home) {
                        Action::Edit => {}
                        Action::Submit(line) => return Ok(Some(line)),
                        Action::Eof => return Ok(None),
                    },
                }
            }
            self.render_input(&editor)?;
        }
    }

    /// Redraw with the line editor's current text in the input box, cursor in the right place.
    fn render_input(&self, editor: &LineEditor) -> io::Result<()> {
        let inner = Screen::inner_width(self.shared.borrow().screen.width());
        let room = inner.saturating_sub(2).max(1); // columns after the `› ` prompt
        let (shown, _) = editor::visible(&editor.buffer, editor.cursor, room);
        let input = format!("\u{203a} {shown}");
        self.render(&input)
    }
}

/// Captures the agent's output into the frame's buffer and redraws. A `\x1b[2J` (screen clear, used
/// by `/clear`) empties the buffer rather than being shown as text.
pub struct FrameWriter {
    shared: Rc<RefCell<Shared>>,
    updates: Updates,
}

impl FrameWriter {
    fn indicator(&self) -> Option<String> {
        self.updates
            .lock()
            .ok()
            .and_then(|u| u.clone())
            .map(|v| format!("v{v} \u{2b06}"))
    }
}

impl Write for FrameWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let text = String::from_utf8_lossy(buf);
        let indicator = self.indicator();
        let mut s = self.shared.borrow_mut();
        if text.contains("\x1b[2J") {
            // `/clear`: drop the conversation and ignore the cursor-home codes that came with it.
            s.screen.clear();
            let rest: String = text
                .replace("\x1b[2J", "")
                .replace("\x1b[H", "")
                .replace("\x1b[3J", "");
            if !rest.is_empty() {
                s.screen.push(&rest);
            }
        } else {
            s.screen.push(&text);
        }
        // Redraw from the buffer, cursor parked at the start of the (empty) input.
        let height = terminal_height();
        s.screen.set_size(terminal_width(), height);
        let frame = s.screen.frame("\u{203a} ", indicator.as_deref());
        let row = Screen::input_row(height);
        let col = Screen::input_cursor_col(2);
        write!(s.out, "{frame}\x1b[{row};{col}H")?;
        s.out.flush()?;
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.shared.borrow_mut().out.flush()
    }
}

/// Reads confirmations as typed lines in the input box. Each `read_line` runs one editor prompt and
/// hands back the line followed by `\n` (an empty buffer, i.e. end of input, reads as 0 bytes).
pub struct FrameReader {
    frame: Frame,
    cwd: PathBuf,
    home: Option<String>,
    buf: Vec<u8>,
    pos: usize,
}

impl BufRead for FrameReader {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        if self.pos >= self.buf.len() {
            self.pos = 0;
            match self
                .frame
                .read_line_framed(&[], &[], &self.cwd, self.home.as_deref())?
            {
                Some(line) => {
                    self.buf = line.into_bytes();
                    self.buf.push(b'\n');
                }
                None => self.buf = Vec::new(), // end of input
            }
        }
        Ok(&self.buf[self.pos..])
    }

    fn consume(&mut self, amt: usize) {
        self.pos = (self.pos + amt).min(self.buf.len());
    }
}

impl Read for FrameReader {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        let available = self.fill_buf()?;
        let n = available.len().min(out.len());
        out[..n].copy_from_slice(&available[..n]);
        self.consume(n);
        Ok(n)
    }
}
