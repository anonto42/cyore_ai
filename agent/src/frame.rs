// Driving the full-screen viewport (add-fullscreen-viewport): this ties the in-memory conversation
// buffer (screen.rs) to the real terminal. On an interactive Unix terminal the agent's output is
// captured into the buffer and the whole screen is redrawn from it, so the conversation scrolls
// above an input line pinned at the bottom between two rules (with a status line under it, like a
// terminal coding agent: claude-style-viewport), instead of flowing into the terminal's own
// scrollback.
//
// Small pieces share one `Rc<RefCell<…>>` so the agent can keep using its plain `&mut dyn Write` /
// `&mut dyn BufRead` signatures:
//   * `FrameWriter` — where the agent's output goes (`out`): each write appends to the buffer and
//     redraws the frame. `\x1b[2J` (the `/clear` escape) clears the buffer instead of being shown.
//   * `FrameReader` — where typed answers are read (`input`): each line is typed into the pinned
//     input with the same line editor, scroll keys and all.
//   * `Frame::read_line_framed` — the main request prompt, driven directly so ↑ uses live history.
//   * `Frame::choose` — a menu (the permission box) drawn in place of the input area.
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
use crate::ui::{Style, terminal_height, terminal_width, wrap_chars};

/// The input row's prompt. Continuation rows of a long request are indented by the same width.
pub const PROMPT: &str = "\u{276f} ";

/// At most this many input rows; a longer request scrolls inside them, following the cursor.
const MAX_INPUT_ROWS: usize = 6;

/// At most this many rows of the /command menu (or of Tab's choices) under the input.
const MAX_MENU_ROWS: usize = 10;

/// The latest release worth advertising, filled in by a background check (upgrade::check_latest).
/// `None` until (or unless) a newer release is found.
pub type Updates = Arc<Mutex<Option<String>>>;

/// Serializes everything drawn on the terminal in full screen: the frame (main thread) and the
/// pinned spinner (its own thread, activity.rs). Not Rust's stdout lock: main.rs holds that one for
/// the whole session, so another thread waiting on it would wait forever.
static TERMINAL: Mutex<()> = Mutex::new(());

/// Write `bytes` to the terminal (fd 1) as one piece, under `TERMINAL`, so a frame and a spinner
/// update never interleave. Straight to the file descriptor, past Rust's stdout buffer (nothing else
/// writes to stdout while the frame is up). Retries partial writes and interruptions (a resize
/// signal can interrupt a write).
pub fn write_terminal(bytes: &[u8]) -> io::Result<()> {
    let _guard = TERMINAL.lock().unwrap_or_else(|e| e.into_inner());
    let mut rest = bytes;
    while !rest.is_empty() {
        // SAFETY: fd 1 is stdout and `rest` is a valid buffer of the length we pass.
        let n = unsafe { libc::write(1, rest.as_ptr().cast(), rest.len()) };
        if n < 0 {
            let error = io::Error::last_os_error();
            if error.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err(error);
        }
        rest = &rest[n as usize..];
    }
    Ok(())
}

/// The buffer and the terminal it is drawn on, shared by the writer, the reader and the prompt.
struct Shared {
    screen: Screen,
    /// The terminal size of the last draw: when it changes, the whole screen is wiped first so no
    /// piece of the old layout is left behind.
    drawn: (usize, usize),
    updates: Updates,
}

impl Shared {
    /// The update indicator to show above the input, e.g. `v0.11.0 ⬆`, or `None`.
    fn indicator(&self) -> Option<String> {
        self.updates
            .lock()
            .ok()
            .and_then(|u| u.clone())
            .map(|v| format!("v{v} \u{2b06}"))
    }

    /// Redraw everything from the buffer at the terminal's current size, then put the cursor at
    /// `cursor` (input row, column; both 0-based) — or hide it while a panel is shown. One write
    /// per frame, wrapped in "synchronized output" (ignored by terminals that lack it) so the
    /// terminal shows the finished frame at once instead of drawing it row by row (no flicker).
    fn draw(&mut self, cursor: (usize, usize)) -> io::Result<()> {
        let size = (terminal_width(), terminal_height());
        let mut text = String::from("\x1b[?2026h");
        if size != self.drawn {
            text.push_str("\x1b[2J");
            self.drawn = size;
        }
        self.screen.set_size(size.0, size.1);
        let indicator = self.indicator();
        text.push_str(&self.screen.frame(indicator.as_deref()));
        if self.screen.has_panel() {
            text.push_str("\x1b[?25l");
        } else {
            let row = self.screen.input_row() + cursor.0;
            text.push_str(&format!("\x1b[{row};{}H\x1b[?25h", cursor.1 + 1));
        }
        text.push_str("\x1b[?2026l");
        write_terminal(text.as_bytes())
    }
}

/// The full-screen viewport. Clones (and the `writer`/`reader` handles) share the same screen.
#[derive(Clone)]
pub struct Frame {
    shared: Rc<RefCell<Shared>>,
}

impl Frame {
    /// A frame sized to the current terminal; `color` paints the chrome (rules, status line) dim.
    /// The caller switches to the alternate screen around it (main.rs) so the real terminal is
    /// restored on exit.
    pub fn new(updates: Updates, color: bool) -> Self {
        watch_resizes();
        let mut screen = Screen::new(terminal_width(), terminal_height());
        screen.set_color(color);
        screen.set_input(vec![PROMPT.to_string()]);
        Frame {
            shared: Rc::new(RefCell::new(Shared {
                screen,
                drawn: (0, 0),
                updates,
            })),
        }
    }

    /// The status line under the input: a hint on the left, where you are on the right (plain
    /// text; the agent updates it before each prompt, since `cd` moves the folder).
    pub fn set_status(&self, left: &str, right: &str) {
        self.shared.borrow_mut().screen.set_status(left, right);
    }

    /// `out` for the agent: output captured into the buffer, redrawn each write.
    pub fn writer(&self) -> FrameWriter {
        FrameWriter {
            shared: Rc::clone(&self.shared),
        }
    }

    /// `input` for the agent's typed answers: one line per `read_line`, in the input box.
    pub fn reader(&self, cwd: PathBuf, home: Option<String>) -> FrameReader {
        FrameReader {
            frame: self.clone(),
            cwd,
            home,
            buf: Vec::new(),
            pos: 0,
        }
    }

    /// Show the model's answer while it is being written (live.rs), replacing the last version;
    /// `""` removes it. Redraws at once, the cursor parked in the input.
    pub fn set_live(&self, text: &str) {
        let mut s = self.shared.borrow_mut();
        s.screen.set_live(text);
        let _ = s.draw((0, PROMPT_WIDTH));
    }

    /// Put a finished line of conversation into the buffer (used to echo `❯ request`). The newline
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
        // A prompt waiting on this answer (e.g. "Save it? (y/n) ") becomes its own line first.
        self.shared.borrow_mut().screen.flush_partial();
        let _raw = RawMode::enable()?; // cooked mode returns when this drops, even on error
        let mut editor = LineEditor::new(history).with_slash(slash);
        let mut pending: Vec<u8> = Vec::new();
        let mut chunk = [0u8; 256];
        self.render_input(&editor)?;
        let result = loop {
            // SAFETY: fd 0 is stdin and `chunk` is a writable buffer of the length we pass.
            let n = unsafe { libc::read(0, chunk.as_mut_ptr().cast(), chunk.len()) };
            if n < 0 {
                let error = io::Error::last_os_error();
                if error.kind() == io::ErrorKind::Interrupted {
                    self.render_input(&editor)?; // a window resize (SIGWINCH): redraw at the new size
                    continue;
                }
                return Err(error);
            }
            if n == 0 {
                break None; // the terminal went away
            }
            pending.extend_from_slice(&chunk[..n as usize]);
            let (keys, used) = editor::decode(&pending);
            pending.drain(..used);
            let page = self.shared.borrow().screen.page_rows();
            let mut done = None;
            for key in keys {
                let mut s = self.shared.borrow_mut();
                match key {
                    Key::ScrollUp => {
                        s.screen.scroll_up(1);
                    }
                    Key::ScrollDown => {
                        s.screen.scroll_down(1);
                    }
                    Key::PageUp => {
                        s.screen.scroll_up(page);
                    }
                    Key::PageDown => {
                        s.screen.scroll_down(page);
                    }
                    // A click on the "newer: PgDn/click" notice jumps to the newest output; a
                    // click on the conversation starts a selection, a drag grows it, and letting
                    // go copies it to the clipboard (clipboard.rs). Terminal rows and columns
                    // count from 1, the screen's from 0.
                    Key::Click { row, col } => {
                        let (row, col) = (row.saturating_sub(1), col.saturating_sub(1));
                        if s.screen.scrolled_back() && s.screen.hint_row_index() == Some(row) {
                            s.screen.scroll_to_newest();
                        } else {
                            s.screen.start_selection(row, col);
                        }
                    }
                    Key::Drag { row, col } => {
                        s.screen
                            .extend_selection(row.saturating_sub(1), col.saturating_sub(1));
                    }
                    Key::Release { .. } => {
                        if let Some(text) = s.screen.finish_selection() {
                            let osc = crate::clipboard::osc52(&text);
                            let notice = match write_terminal(osc.as_bytes()) {
                                Ok(()) => format!("Copied {} characters", text.chars().count()),
                                Err(_) => "Could not copy".to_string(),
                            };
                            s.screen.set_notice(&notice);
                        }
                    }
                    other => {
                        // Typing (or any editing key) while reading older replies brings the
                        // newest output back, so what you type next is seen with its answer.
                        s.screen.clear_selection();
                        s.screen.scroll_to_newest();
                        drop(s);
                        match editor.key(other, cwd, home) {
                            Action::Edit => {}
                            Action::Submit(line) => done = Some(Some(line)),
                            Action::Eof => done = Some(None),
                        }
                    }
                }
                if done.is_some() {
                    break;
                }
            }
            if let Some(line) = done {
                break line;
            }
            self.render_input(&editor)?;
        };
        // The line is handed over: the input goes back to an empty prompt with the status line.
        let mut s = self.shared.borrow_mut();
        s.screen.set_input(vec![PROMPT.to_string()]);
        s.screen.set_below(Vec::new());
        Ok(result)
    }

    /// Redraw with the line editor's current text in the input rows (and its menu or hint under
    /// them), the cursor where the editor's cursor is.
    fn render_input(&self, editor: &LineEditor) -> io::Result<()> {
        let mut s = self.shared.borrow_mut();
        let width = terminal_width();
        let (rows, cursor) = input_layout(&editor.buffer, editor.cursor, width);
        let style = Style {
            color: s.screen.color(),
            width,
            accent: crate::ui::DEFAULT_ACCENT,
        };
        s.screen.set_input(rows);
        s.screen.set_below(menu_rows(editor, width, &style));
        s.draw(cursor)
    }

    /// A menu drawn in place of the input area (the permission box): `panel(selected)` gives its
    /// rows. Arrow keys, a number, y/n, Enter and Esc pick (editor::choose). Returns the picked
    /// option, or `None` for Esc/No. The input comes back afterwards.
    pub fn choose(
        &self,
        count: usize,
        panel: &dyn Fn(usize) -> Vec<String>,
    ) -> io::Result<Option<usize>> {
        self.shared.borrow_mut().screen.flush_partial();
        let picked = editor::choose(count, &mut |selected| {
            let mut s = self.shared.borrow_mut();
            s.screen.set_panel(panel(selected));
            s.draw((0, 0))
        });
        let mut s = self.shared.borrow_mut();
        s.screen.set_panel(Vec::new());
        s.draw((0, PROMPT_WIDTH))?;
        picked
    }
}

/// Columns the `❯ ` prompt takes (and the indent of continuation rows).
const PROMPT_WIDTH: usize = 2;

/// Lay out the request being typed as input rows: `❯ ` then the text, wrapped onto more rows
/// (indented to line up) when it is longer than the screen is wide. Returns the rows and where the
/// cursor goes (row, column; 0-based). Past `MAX_INPUT_ROWS` rows, the rows shown follow the cursor.
/// The last column stays free so the cursor never sits past the edge.
pub fn input_layout(buffer: &[char], cursor: usize, width: usize) -> (Vec<String>, (usize, usize)) {
    let room = width.saturating_sub(PROMPT_WIDTH + 1).max(1);
    let cursor_row = cursor / room;
    let rows = buffer.len().div_ceil(room).max(cursor_row + 1).max(1);
    let start = (cursor_row + 1).saturating_sub(MAX_INPUT_ROWS);
    let end = rows.min(start + MAX_INPUT_ROWS);
    let lines = (start..end)
        .map(|r| {
            let from = (r * room).min(buffer.len());
            let to = ((r + 1) * room).min(buffer.len());
            let text: String = buffer[from..to].iter().collect();
            let lead = if r == 0 { PROMPT } else { "  " };
            format!("{lead}{text}")
        })
        .collect();
    (lines, (cursor_row - start, PROMPT_WIDTH + cursor % room))
}

/// What goes under the input while typing, in place of the status line: the matching /commands
/// with what each does (as soon as `/` is typed), the Ctrl-R search prompt, or Tab's choices.
/// Empty when there is nothing to show (the status line comes back).
pub fn menu_rows(editor: &LineEditor, width: usize, style: &Style) -> Vec<String> {
    let Some(hint) = &editor.hint else {
        return Vec::new();
    };
    let room = width.saturating_sub(3).max(1);
    if hint.starts_with("(reverse-search)") {
        let line: String = hint.chars().take(room).collect();
        return vec![format!("  {}", style.dim(&line))];
    }
    if let Some((names, pick)) = editor.slash_menu() {
        // Show a window of at most MAX_MENU_ROWS entries that always contains the highlight.
        let start = (pick + 1).saturating_sub(MAX_MENU_ROWS);
        return names
            .iter()
            .enumerate()
            .skip(start)
            .take(MAX_MENU_ROWS)
            .map(|(i, name)| {
                let help = crate::agent::SLASH_COMMANDS
                    .iter()
                    .find(|(n, _)| n == name)
                    .map_or("", |(_, h)| h);
                let name = format!("/{name}");
                // Name in a 14-column field, then what it does, cut to fit the line. The
                // highlighted entry (↑/↓) is marked and in the accent colour.
                let help: String = help.chars().take(room.saturating_sub(14)).collect();
                let field = format!("{name:<14}");
                if i == pick {
                    format!(
                        "{}{}",
                        style.accent(&style.bold(&format!("\u{276f} {field}"))),
                        style.dim(&help)
                    )
                } else {
                    format!("  {}{}", style.bold(&field), style.dim(&help))
                }
            })
            .collect();
    }
    wrap_chars(hint, room)
        .into_iter()
        .take(MAX_MENU_ROWS)
        .map(|line| format!("  {}", style.dim(&line)))
        .collect()
}

/// Catch the window-resize signal (SIGWINCH) so a blocked read returns `EINTR` and the screen is
/// redrawn at the new size right away. The handler itself does nothing: being interrupted is the
/// whole point. `sa_flags = 0` (no `SA_RESTART`) is what makes the read return. Children get the
/// default action back when they start (exec resets caught signals), so programs Cyore runs are
/// unaffected.
fn watch_resizes() {
    extern "C" fn on_resize(_signal: libc::c_int) {}
    // SAFETY: a zeroed `sigaction` is a valid starting point; we set the handler, an empty mask and
    // no flags, and pass valid pointers. The handler is async-signal-safe (it does nothing).
    unsafe {
        let mut action: libc::sigaction = std::mem::zeroed();
        action.sa_sigaction = on_resize as extern "C" fn(libc::c_int) as libc::sighandler_t;
        action.sa_flags = 0;
        libc::sigemptyset(&mut action.sa_mask);
        libc::sigaction(libc::SIGWINCH, &action, std::ptr::null_mut());
    }
}

/// Captures the agent's output into the frame's buffer and redraws. A `\x1b[2J` (screen clear, used
/// by `/clear`) empties the buffer rather than being shown as text.
pub struct FrameWriter {
    shared: Rc<RefCell<Shared>>,
}

impl Write for FrameWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let text = String::from_utf8_lossy(buf);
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
        s.draw((0, PROMPT_WIDTH))?;
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(()) // every write is already on the terminal (write_terminal)
    }
}

/// Reads typed answers as lines in the input box. Each `read_line` runs one editor prompt and hands
/// back the line followed by `\n` (an empty buffer, i.e. end of input, reads as 0 bytes).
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

#[cfg(test)]
mod tests {
    use super::*;

    fn chars(s: &str) -> Vec<char> {
        s.chars().collect()
    }

    #[test]
    fn test_input_layout_one_row_and_cursor() {
        let (rows, cursor) = input_layout(&chars("hello"), 5, 40);
        assert_eq!(rows, vec!["❯ hello"]);
        assert_eq!(cursor, (0, 7));
        // The cursor follows ← into the middle of the text.
        let (_, cursor) = input_layout(&chars("hello"), 1, 40);
        assert_eq!(cursor, (0, 3));
        // Empty input is still one row.
        assert_eq!(input_layout(&[], 0, 40), (vec!["❯ ".to_string()], (0, 2)));
    }

    #[test]
    fn test_input_layout_wraps_long_text() {
        // Width 10: 7 columns of text per row (2 for the prompt, the last one kept free).
        let (rows, cursor) = input_layout(&chars("abcdefghijklm"), 13, 10);
        assert_eq!(rows, vec!["❯ abcdefg", "  hijklm"]);
        assert_eq!(cursor, (1, 8));
        // A full row with the cursor at its end opens the next row for it.
        let (rows, cursor) = input_layout(&chars("abcdefg"), 7, 10);
        assert_eq!(rows, vec!["❯ abcdefg", "  "]);
        assert_eq!(cursor, (1, 2));
    }

    #[test]
    fn test_input_layout_caps_rows_and_follows_cursor() {
        let text = chars(&"x".repeat(7 * 10)); // 10 rows' worth at width 10
        let (rows, cursor) = input_layout(&text, text.len(), 10);
        assert_eq!(rows.len(), MAX_INPUT_ROWS);
        assert_eq!(cursor.0, MAX_INPUT_ROWS - 1);
        // At the start, the first rows (with the prompt) are shown.
        let (rows, cursor) = input_layout(&text, 0, 10);
        assert!(rows[0].starts_with("❯ "));
        assert_eq!(cursor, (0, 2));
    }

    #[test]
    fn test_menu_rows_slash_search_and_choices() {
        let plain = Style {
            color: false,
            width: 60,
            accent: crate::ui::DEFAULT_ACCENT,
        };
        let names = crate::agent::slash_names();
        let here = std::env::temp_dir();
        let mut e = LineEditor::new(&[]).with_slash(&names);
        // Nothing typed: no menu.
        assert!(menu_rows(&e, 60, &plain).is_empty());
        // `/h`: the matching commands with what they do.
        e.key(Key::Char('/'), &here, None);
        e.key(Key::Char('h'), &here, None);
        let rows = menu_rows(&e, 60, &plain);
        // The first match is highlighted; ↓ moves the highlight, Enter runs that command.
        assert!(rows[0].starts_with("\u{276f} /help"), "{rows:?}");
        assert!(rows.iter().any(|r| r.starts_with("  /history")));
        assert!(rows.iter().all(|r| !r.contains("/status")));
        assert!(rows[0].contains("what Cyore can do"));
        e.key(Key::Down, &here, None);
        let rows = menu_rows(&e, 60, &plain);
        assert!(rows[0].starts_with("  /help"), "{rows:?}");
        assert!(rows[1].starts_with("\u{276f} /history"), "{rows:?}");
        assert_eq!(
            e.key(Key::Enter, &here, None),
            Action::Submit("/history".into())
        );
        // Ctrl-R: the search prompt.
        let mut e = LineEditor::new(&["list files".to_string()]);
        e.key(Key::ReverseSearch, &here, None);
        let rows = menu_rows(&e, 60, &plain);
        assert_eq!(rows.len(), 1);
        assert!(rows[0].contains("reverse-search"), "{rows:?}");
    }
}
