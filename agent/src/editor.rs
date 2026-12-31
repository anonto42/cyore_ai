// A small line editor for the input box (add-line-editor): arrow keys, history, Tab completion.
//
// A terminal normally hands a program whole lines ("cooked" mode): the program only sees the line
// after Enter, and the arrow keys arrive as junk such as `^[[A`. To edit a line ourselves, the
// terminal is switched to "raw" mode while the user types, so every key arrives at once as bytes;
// Cyore decodes them into keys, edits its own buffer and redraws the line. As soon as Enter is
// pressed the terminal goes back to cooked mode, so the y/n question and the commands Cyore runs
// see a normal terminal.
//
// The editing itself (`LineEditor`, `decode`, `complete`) is plain logic with unit tests; only
// `read_line` below touches the terminal, and only on Unix. Elsewhere (and when input is piped)
// the agent reads lines the normal way.

use std::path::Path;

/// One key press, decoded from the bytes the terminal sends.
#[derive(Debug, Clone, PartialEq)]
pub enum Key {
    Char(char),
    Enter,
    Backspace,
    Delete,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    Tab,
    /// Ctrl-C: drop the current line, like a shell.
    Interrupt,
    /// Ctrl-O on an empty line: show the last output in full (`/output`), as an agent expands a
    /// folded tool result.
    ExpandOutput,
    /// Ctrl-D: end of input on an empty line, otherwise delete under the cursor.
    Eof,
    /// Ctrl-U: delete everything before the cursor.
    KillStart,
    /// Ctrl-K: delete everything from the cursor on.
    KillEnd,
    /// Ctrl-W: delete the word before the cursor.
    KillWord,
    /// Ctrl-R: search earlier requests (and, while searching, step to an older match).
    ReverseSearch,
    /// Scroll the conversation up one line (Ctrl-Up or the mouse wheel; add-fullscreen-viewport).
    ScrollUp,
    /// Scroll the conversation down one line (Ctrl-Down or the mouse wheel).
    ScrollDown,
    /// Scroll the conversation up one page (PageUp).
    PageUp,
    /// Scroll the conversation down one page (PageDown).
    PageDown,
    /// A left click at this screen row and column (1-based, as the terminal counts): clicking
    /// the "newer" notice jumps to the newest output; elsewhere it starts a selection.
    Click {
        row: usize,
        col: usize,
    },
    /// The mouse moved with the left button held: the selection grows to here.
    Drag {
        row: usize,
        col: usize,
    },
    /// The left button was let go: a dragged selection is copied.
    Release {
        row: usize,
        col: usize,
    },
}

/// Decode raw terminal bytes into keys. Returns the keys and how many bytes were used; the rest
/// (an incomplete escape sequence or UTF-8 character) waits for the next read.
pub fn decode(bytes: &[u8]) -> (Vec<Key>, usize) {
    let mut keys = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let rest = &bytes[i..];
        let (key, used) = match rest[0] {
            b'\r' | b'\n' => (Some(Key::Enter), 1),
            0x7f | 0x08 => (Some(Key::Backspace), 1),
            b'\t' => (Some(Key::Tab), 1),
            0x01 => (Some(Key::Home), 1),
            0x05 => (Some(Key::End), 1),
            0x02 => (Some(Key::Left), 1),
            0x06 => (Some(Key::Right), 1),
            0x10 => (Some(Key::Up), 1),
            0x0e => (Some(Key::Down), 1),
            0x03 => (Some(Key::Interrupt), 1),
            0x04 => (Some(Key::Eof), 1),
            0x15 => (Some(Key::KillStart), 1),
            0x0b => (Some(Key::KillEnd), 1),
            0x17 => (Some(Key::KillWord), 1),
            0x12 => (Some(Key::ReverseSearch), 1),
            0x0f => (Some(Key::ExpandOutput), 1),
            0x1b => match escape(rest) {
                Some(found) => found,
                None => break, // incomplete: wait for more bytes
            },
            byte if byte < 0x20 => (None, 1), // other control keys: ignored
            _ => match utf8_char(rest) {
                Some((c, used)) => (Some(Key::Char(c)), used),
                None if rest.len() < 4 => break, // a character cut in half: wait
                None => (None, 1),               // invalid byte: skip it
            },
        };
        if let Some(key) = key {
            keys.push(key);
        }
        i += used;
    }
    (keys, i)
}

/// An escape sequence at the start of `bytes`: `ESC [ A` (up) and friends. `None` if it is not
/// complete yet; `Some((None, n))` for a sequence we do not use.
fn escape(bytes: &[u8]) -> Option<(Option<Key>, usize)> {
    let introducer = *bytes.get(1)?;
    if introducer != b'[' && introducer != b'O' {
        // Alt+key arrives as ESC + key: ignore the ESC, keep the key.
        return Some((None, 1));
    }
    // SGR mouse report: `ESC [ < button ; col ; row (M|m)`, M = press, m = release. The wheel is
    // buttons 64 (up) and 65 (down); button 0 pressed is a left click; anything else (other
    // buttons, releases, moves) is ignored (add-fullscreen-viewport). Wait if it is not complete.
    if introducer == b'[' && bytes.get(2) == Some(&b'<') {
        let end = bytes[3..].iter().position(|b| *b == b'M' || *b == b'm')? + 3;
        let numbers: Vec<usize> = std::str::from_utf8(&bytes[3..end])
            .unwrap_or("")
            .split(';')
            .map(|n| n.parse().unwrap_or(usize::MAX))
            .collect();
        let press = bytes[end] == b'M';
        let key = match numbers.as_slice() {
            [64 | 68 | 72 | 80, ..] => Some(Key::ScrollUp),
            [65 | 69 | 73 | 81, ..] => Some(Key::ScrollDown),
            [0, col, row] if press => Some(Key::Click {
                row: *row,
                col: *col,
            }),
            // 32 = motion with the left button held (sent because main.rs turns on ?1002h).
            [32, col, row] if press => Some(Key::Drag {
                row: *row,
                col: *col,
            }),
            [0, col, row] => Some(Key::Release {
                row: *row,
                col: *col,
            }),
            _ => None,
        };
        return Some((key, end + 1));
    }
    // Parameters (digits and `;`) up to a final letter or `~`.
    let end = bytes[2..]
        .iter()
        .position(|b| !(b.is_ascii_digit() || *b == b';'))?
        + 2;
    let params = &bytes[2..end];
    let key = match (params, bytes[end]) {
        // Shift/Alt/Ctrl-Up and -Down (`ESC [ 1 ; 2|3|5 A|B`) scroll the conversation a line at a time.
        (b"1;2" | b"1;3" | b"1;5", b'A') => Some(Key::ScrollUp),
        (b"1;2" | b"1;3" | b"1;5", b'B') => Some(Key::ScrollDown),
        (_, b'A') => Some(Key::Up),
        (_, b'B') => Some(Key::Down),
        (_, b'C') => Some(Key::Right),
        (_, b'D') => Some(Key::Left),
        (_, b'H') | (b"1" | b"7", b'~') => Some(Key::Home),
        (_, b'F') | (b"4" | b"8", b'~') => Some(Key::End),
        (b"3", b'~') => Some(Key::Delete),
        (p, b'~') if p == b"5" || p.starts_with(b"5;") => Some(Key::PageUp),
        (p, b'~') if p == b"6" || p.starts_with(b"6;") => Some(Key::PageDown),
        _ => None,
    };
    Some((key, end + 1))
}

/// The UTF-8 character at the start of `bytes`, and its length.
fn utf8_char(bytes: &[u8]) -> Option<(char, usize)> {
    let len = match bytes[0] {
        0x00..=0x7f => 1,
        0xc0..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf7 => 4,
        _ => return None,
    };
    let text = std::str::from_utf8(bytes.get(..len)?).ok()?;
    Some((text.chars().next()?, len))
}

/// What a key did to the line.
#[derive(Debug, PartialEq)]
pub enum Action {
    /// Keep editing (redraw).
    Edit,
    /// Enter: the finished line.
    Submit(String),
    /// Ctrl-D on an empty line: no more input.
    Eof,
}

/// The line being typed, the cursor, and the history to scroll through.
#[derive(Debug, Default)]
pub struct LineEditor {
    pub buffer: Vec<char>,
    /// Index into `buffer` (0 = before the first character).
    pub cursor: usize,
    history: Vec<String>,
    /// Which history entry is shown (`None` = the line being written).
    shown: Option<usize>,
    /// The line being written, kept while scrolling through history.
    draft: Vec<char>,
    /// Shown under the box: Tab's choices, or the matching /commands while one is typed.
    pub hint: Option<String>,
    /// The slash-command names, for completing `/…` and the live menu (add-rich-tui).
    slash: Vec<String>,
    /// Which entry of the live slash menu is highlighted (↑/↓ move it; Enter runs it, Tab fills
    /// it in). Back to the first one whenever the typed text changes.
    slash_pick: usize,
    /// Set while Ctrl-R reverse search is active (add-rich-tui).
    search: Option<Search>,
}

/// Ctrl-R reverse search: what has been typed, and which history entry currently matches.
#[derive(Debug, Default, Clone)]
struct Search {
    query: String,
    matched: Option<usize>,
}

impl LineEditor {
    /// A fresh line with the given history (oldest first).
    pub fn new(history: &[String]) -> Self {
        LineEditor {
            history: history.to_vec(),
            ..LineEditor::default()
        }
    }

    /// Give the editor the slash-command names, so Tab completes `/…` and the matches show live.
    pub fn with_slash(mut self, commands: &[String]) -> Self {
        self.slash = commands.to_vec();
        self
    }

    /// While a `/command` is being typed (no space yet), the matching command names (no `/`).
    fn slash_list(&self) -> Option<Vec<String>> {
        let text = self.text();
        let prefix = text.strip_prefix('/')?;
        if prefix.contains(' ') {
            return None;
        }
        let hits: Vec<String> = self
            .slash
            .iter()
            .filter(|c| c.starts_with(prefix))
            .cloned()
            .collect();
        (!hits.is_empty()).then_some(hits)
    }

    /// The live slash menu, if open: the matching names and which one is highlighted.
    pub fn slash_menu(&self) -> Option<(Vec<String>, usize)> {
        let hits = self.slash_list()?;
        let pick = self.slash_pick.min(hits.len() - 1);
        Some((hits, pick))
    }

    /// The matching commands as one line (the hint under a plain, unframed prompt).
    fn slash_matches(&self) -> Option<String> {
        let hits = self.slash_list()?;
        Some(
            hits.iter()
                .map(|c| format!("/{c}"))
                .collect::<Vec<_>>()
                .join("  "),
        )
    }

    /// Keys the open slash menu takes over: ↑/↓ move the highlight (instead of recalling
    /// history), Enter runs the highlighted command, Tab fills it in to add words after it.
    /// `None`: the key is not the menu's.
    fn slash_menu_key(&mut self, key: &Key) -> Option<Action> {
        let (hits, pick) = self.slash_menu()?;
        let n = hits.len();
        match key {
            Key::Up => self.slash_pick = (pick + n - 1) % n,
            Key::Down => self.slash_pick = (pick + 1) % n,
            Key::Enter => return Some(Action::Submit(format!("/{}", hits[pick]))),
            Key::Tab => {
                let text: Vec<char> = format!("/{} ", hits[pick]).chars().collect();
                self.set(&text);
            }
            _ => return None,
        }
        self.hint = self.slash_matches();
        Some(Action::Edit)
    }

    pub fn text(&self) -> String {
        self.buffer.iter().collect()
    }

    fn set(&mut self, text: &[char]) {
        self.buffer = text.to_vec();
        self.cursor = self.buffer.len();
    }

    /// Apply one key. `cwd` and `home` are for Tab completion of file names.
    pub fn key(&mut self, key: Key, cwd: &Path, home: Option<&str>) -> Action {
        self.hint = None;
        if self.search.is_some() {
            return self.search_key(key, cwd, home);
        }
        if let Some(action) = self.slash_menu_key(&key) {
            return action;
        }
        self.slash_pick = 0; // any other key changes the text: start again at the top
        match key {
            Key::ReverseSearch => {
                self.draft = self.buffer.clone();
                self.search = Some(Search::default());
                self.run_search(usize::MAX);
                return Action::Edit;
            }
            Key::Char(c) => {
                self.buffer.insert(self.cursor, c);
                self.cursor += 1;
            }
            Key::Enter => return Action::Submit(self.text()),
            Key::Backspace if self.cursor > 0 => {
                self.cursor -= 1;
                self.buffer.remove(self.cursor);
            }
            Key::Delete if self.cursor < self.buffer.len() => {
                self.buffer.remove(self.cursor);
            }
            Key::Eof if self.buffer.is_empty() => return Action::Eof,
            Key::Eof if self.cursor < self.buffer.len() => {
                self.buffer.remove(self.cursor);
            }
            Key::Left => self.cursor = self.cursor.saturating_sub(1),
            Key::Right => self.cursor = (self.cursor + 1).min(self.buffer.len()),
            Key::Home => self.cursor = 0,
            Key::End => self.cursor = self.buffer.len(),
            Key::Interrupt => {
                self.set(&[]);
                self.shown = None;
            }
            // Only on an empty line, so a half-typed request is never thrown away.
            Key::ExpandOutput if self.buffer.is_empty() => {
                return Action::Submit("/output".to_string());
            }
            Key::ExpandOutput => {}
            Key::KillStart => {
                self.buffer.drain(..self.cursor);
                self.cursor = 0;
            }
            Key::KillEnd => self.buffer.truncate(self.cursor),
            Key::KillWord => {
                let mut start = self.cursor;
                while start > 0 && self.buffer[start - 1] == ' ' {
                    start -= 1;
                }
                while start > 0 && self.buffer[start - 1] != ' ' {
                    start -= 1;
                }
                self.buffer.drain(start..self.cursor);
                self.cursor = start;
            }
            Key::Up => self.scroll(true),
            Key::Down => self.scroll(false),
            Key::Tab => self.tab(cwd, home),
            Key::Backspace | Key::Delete | Key::Eof => {} // nothing to delete
            // Scrolling the conversation is the frame's job, not the line's: ignore it here so a
            // stray scroll key never disturbs what is being typed (add-fullscreen-viewport).
            Key::ScrollUp
            | Key::ScrollDown
            | Key::PageUp
            | Key::PageDown
            | Key::Click { .. }
            | Key::Drag { .. }
            | Key::Release { .. } => {}
        }
        // Live slash menu: while typing a /command, list the matches under the box (unless Tab
        // already set a hint).
        if self.hint.is_none() {
            self.hint = self.slash_matches();
        }
        Action::Edit
    }

    /// Up: an older history entry; Down: a newer one, and finally the draft again.
    fn scroll(&mut self, older: bool) {
        if self.history.is_empty() {
            return;
        }
        let next = match (self.shown, older) {
            (None, true) => {
                self.draft = self.buffer.clone();
                Some(self.history.len() - 1)
            }
            (None, false) => return,
            (Some(0), true) => Some(0),
            (Some(i), true) => Some(i - 1),
            (Some(i), false) if i + 1 < self.history.len() => Some(i + 1),
            (Some(_), false) => None,
        };
        self.shown = next;
        let text: Vec<char> = match next {
            Some(i) => self.history[i].chars().collect(),
            None => self.draft.clone(),
        };
        self.set(&text);
    }

    /// Complete the `/command` or file/folder name before the cursor.
    fn tab(&mut self, cwd: &Path, home: Option<&str>) {
        let before: String = self.buffer[..self.cursor].iter().collect();
        // A /command as the first word completes from the command list, not the file system.
        let completion = if before.starts_with('/') && !before.contains(' ') {
            complete_slash(&before, &self.slash)
        } else {
            let word_start = before.rfind(' ').map_or(0, |i| i + 1);
            complete(&before[word_start..], cwd, home)
        };
        match completion {
            Completion::Insert(text) => {
                for c in text.chars() {
                    self.buffer.insert(self.cursor, c);
                    self.cursor += 1;
                }
            }
            Completion::Choices(names) => self.hint = Some(names.join("  ")),
            Completion::None => {}
        }
    }

    /// A key while Ctrl-R reverse search is active.
    fn search_key(&mut self, key: Key, cwd: &Path, home: Option<&str>) -> Action {
        match key {
            // Ctrl-R again: step to an older match.
            Key::ReverseSearch => {
                match self.search.as_ref().and_then(|s| s.matched) {
                    Some(i) if i > 0 => self.run_search(i - 1),
                    _ => self.set_search_hint(), // no older match
                }
                Action::Edit
            }
            Key::Char(c) => {
                self.search.as_mut().unwrap().query.push(c);
                self.run_search(usize::MAX);
                Action::Edit
            }
            Key::Backspace => {
                self.search.as_mut().unwrap().query.pop();
                self.run_search(usize::MAX);
                Action::Edit
            }
            // Ctrl-C: cancel, restore what was being typed.
            Key::Interrupt => {
                self.search = None;
                let draft = self.draft.clone();
                self.set(&draft);
                Action::Edit
            }
            // Enter: accept the match onto the line (a second Enter submits it).
            Key::Enter => {
                self.search = None;
                Action::Edit
            }
            // Any other key leaves search, keeping the match, then acts normally.
            other => {
                self.search = None;
                self.key(other, cwd, home)
            }
        }
    }

    /// Find the newest earlier request at index ≤ `upper` that contains the query, show it on the
    /// line, and update the search hint. With an empty query or no match, the draft stays.
    fn run_search(&mut self, upper: usize) {
        let query = self.search.as_ref().unwrap().query.to_lowercase();
        let matched = if query.is_empty() || self.history.is_empty() {
            None
        } else {
            let top = upper.min(self.history.len() - 1);
            (0..=top)
                .rev()
                .find(|&i| self.history[i].to_lowercase().contains(&query))
        };
        self.search.as_mut().unwrap().matched = matched;
        let text: Vec<char> = match matched {
            Some(i) => self.history[i].chars().collect(),
            None => self.draft.clone(),
        };
        self.set(&text);
        self.set_search_hint();
    }

    /// The `(reverse-search) …` prompt shown below the box while searching.
    fn set_search_hint(&mut self) {
        let search = self.search.as_ref().unwrap();
        let state = if search.query.is_empty() {
            "type to search".to_string()
        } else if search.matched.is_some() {
            format!("`{}`", search.query)
        } else {
            format!("`{}` (no match)", search.query)
        };
        self.hint = Some(format!("(reverse-search) {state}"));
    }
}

/// What Tab can do for a word.
#[derive(Debug, PartialEq)]
pub enum Completion {
    /// Text to add after the cursor.
    Insert(String),
    /// Several names fit and share no longer start: show them.
    Choices(Vec<String>),
    None,
}

/// Complete `word` as a path: the names in its folder that start with its last part. One match
/// is completed fully (a folder gets `/`, a file a space); several are completed as far as they
/// agree, and listed when they already agree no further. Hidden names only when asked for (`.`).
pub fn complete(word: &str, cwd: &Path, home: Option<&str>) -> Completion {
    // Leading quote (cd "My Fi…): complete inside it.
    let word = word.trim_start_matches(['"', '\'']);
    let (folder, prefix) = match word.rfind('/') {
        Some(i) => (&word[..=i], &word[i + 1..]),
        None => ("", word),
    };
    let dir = match (folder.strip_prefix('~'), home) {
        (Some(rest), Some(home)) => Path::new(home).join(rest.trim_start_matches('/')),
        _ if folder.is_empty() => cwd.to_path_buf(),
        _ => cwd.join(folder),
    };
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Completion::None;
    };
    let mut names: Vec<(String, bool)> = entries
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            let is_dir = e.path().is_dir();
            Some((name, is_dir))
        })
        .filter(|(name, _)| name.starts_with(prefix))
        .filter(|(name, _)| prefix.starts_with('.') || !name.starts_with('.'))
        .collect();
    names.sort();
    match names.as_slice() {
        [] => Completion::None,
        [(name, is_dir)] => {
            let end = if *is_dir { "/" } else { " " };
            Completion::Insert(format!("{}{end}", &name[prefix.len()..]))
        }
        _ => {
            let first = &names[0].0;
            let common = names.iter().fold(first.len(), |len, (name, _)| {
                first
                    .chars()
                    .zip(name.chars())
                    .take_while(|(a, b)| a == b)
                    .map(|(a, _)| a.len_utf8())
                    .sum::<usize>()
                    .min(len)
            });
            if common > prefix.len() {
                Completion::Insert(first[prefix.len()..common].to_string())
            } else {
                let shown = names
                    .iter()
                    .map(|(n, d)| if *d { format!("{n}/") } else { n.clone() })
                    .collect();
                Completion::Choices(shown)
            }
        }
    }
}

/// Complete a `/command` word from the command list: one match is completed fully (plus a
/// space), several are completed as far as they agree, and listed (each with its `/`) when they
/// already agree no further.
pub fn complete_slash(word: &str, commands: &[String]) -> Completion {
    let prefix = word.strip_prefix('/').unwrap_or(word);
    let matches: Vec<&String> = commands.iter().filter(|c| c.starts_with(prefix)).collect();
    match matches.as_slice() {
        [] => Completion::None,
        [one] => Completion::Insert(format!("{} ", &one[prefix.len()..])),
        many => {
            let first = many[0];
            let common = many.iter().fold(first.len(), |len, name| {
                first
                    .chars()
                    .zip(name.chars())
                    .take_while(|(a, b)| a == b)
                    .map(|(a, _)| a.len_utf8())
                    .sum::<usize>()
                    .min(len)
            });
            if common > prefix.len() {
                Completion::Insert(first[prefix.len()..common].to_string())
            } else {
                Completion::Choices(many.iter().map(|c| format!("/{c}")).collect())
            }
        }
    }
}

/// The part of the line to show in `width` columns, and where the cursor is in it: the line
/// scrolls sideways so the cursor is always visible (no wrapping, so the box stays one row).
pub fn visible(buffer: &[char], cursor: usize, width: usize) -> (String, usize) {
    let width = width.max(1);
    let start = (cursor + 1).saturating_sub(width);
    let end = (start + width).min(buffer.len());
    (buffer[start..end].iter().collect(), cursor - start)
}

/// What a key does in a menu (the permission box): move the highlight, pick an option, or cancel.
#[derive(Debug, PartialEq)]
pub enum MenuStep {
    Move(usize),
    Pick(usize),
    Cancel,
    Ignore,
}

/// A key in a menu of `count` options with `selected` highlighted: ↑/↓ move (wrapping), Enter
/// picks the highlighted one, a digit picks that option, `y` the first, `n` the last, `?` the
/// second ("explain"), Esc and Ctrl-C cancel (= No).
pub fn menu_key(key: &Key, selected: usize, count: usize) -> MenuStep {
    match key {
        // ← → as well as ↑ ↓: a short window shows the options on one line (permission_line).
        Key::Up | Key::Left => MenuStep::Move((selected + count - 1) % count),
        Key::Down | Key::Right | Key::Tab => MenuStep::Move((selected + 1) % count),
        Key::Enter => MenuStep::Pick(selected),
        Key::Char(c) if c.is_ascii_digit() => match c.to_digit(10) {
            Some(n) if (1..=count as u32).contains(&n) => MenuStep::Pick(n as usize - 1),
            _ => MenuStep::Ignore,
        },
        Key::Char('y' | 'Y') => MenuStep::Pick(0),
        Key::Char('?') if count > 2 => MenuStep::Pick(1),
        Key::Char('n' | 'N') => MenuStep::Pick(count - 1),
        Key::Interrupt | Key::Eof => MenuStep::Cancel,
        _ => MenuStep::Ignore,
    }
}

/// Let the user choose one of `count` options at a terminal. `draw(selected)` draws the menu
/// (the caller erases and redraws it in place). Returns the chosen index, or `None` for Esc or
/// Ctrl-C. A lone Esc byte is told apart from the start of an arrow key's sequence by waiting
/// 50 ms for more bytes.
#[cfg(unix)]
pub fn choose(
    count: usize,
    draw: &mut dyn FnMut(usize) -> std::io::Result<()>,
) -> std::io::Result<Option<usize>> {
    let _raw = RawMode::enable()?;
    let mut selected = 0;
    let mut pending: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 64];
    draw(selected)?;
    loop {
        // SAFETY: fd 0 is stdin and `chunk` is a writable buffer of the length we pass.
        let n = unsafe { libc::read(0, chunk.as_mut_ptr().cast(), chunk.len()) };
        if n < 0 && std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted {
            // A signal, e.g. a window resize in the full-screen frame: redraw, keep waiting. (Not
            // a cancel: a resize must never answer the question.)
            draw(selected)?;
            continue;
        }
        if n <= 0 {
            return Ok(None);
        }
        pending.extend_from_slice(&chunk[..n as usize]);
        if pending == [0x1b] && !more_input_within(50) {
            return Ok(None); // Esc
        }
        let (keys, used) = decode(&pending);
        pending.drain(..used);
        for key in keys {
            match menu_key(&key, selected, count) {
                MenuStep::Move(to) => {
                    selected = to;
                    draw(selected)?;
                }
                MenuStep::Pick(i) => return Ok(Some(i)),
                MenuStep::Cancel => return Ok(None),
                MenuStep::Ignore => {}
            }
        }
    }
}

/// Does more input arrive on stdin within `ms` milliseconds?
#[cfg(unix)]
fn more_input_within(ms: i32) -> bool {
    let mut fds = libc::pollfd {
        fd: 0,
        events: libc::POLLIN,
        revents: 0,
    };
    // SAFETY: one valid pollfd for stdin, as poll expects.
    unsafe { libc::poll(&mut fds, 1, ms) > 0 }
}

/// Read one line at a terminal with editing. `draw(editor)` redraws the input row (and the
/// hint) after every key. Returns `None` at end of input (Ctrl-D on an empty line).
#[cfg(unix)]
pub fn read_line(
    history: &[String],
    slash: &[String],
    cwd: &Path,
    home: Option<&str>,
    draw: &mut dyn FnMut(&LineEditor) -> std::io::Result<()>,
) -> std::io::Result<Option<String>> {
    let _raw = RawMode::enable()?; // cooked mode comes back when this is dropped, even on error
    let mut editor = LineEditor::new(history).with_slash(slash);
    let mut pending: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 256];
    draw(&editor)?;
    loop {
        // SAFETY: fd 0 is stdin and `chunk` is a writable buffer of the length we pass.
        let n = unsafe { libc::read(0, chunk.as_mut_ptr().cast(), chunk.len()) };
        if n < 0 {
            let error = std::io::Error::last_os_error();
            if error.kind() == std::io::ErrorKind::Interrupted {
                continue; // a signal (e.g. a window resize) interrupted the read
            }
            return Err(error);
        }
        if n == 0 {
            return Ok(None); // the terminal went away
        }
        pending.extend_from_slice(&chunk[..n as usize]);
        let (keys, used) = decode(&pending);
        pending.drain(..used);
        for key in keys {
            match editor.key(key, cwd, home) {
                Action::Edit => {}
                Action::Submit(line) => return Ok(Some(line)),
                Action::Eof => return Ok(None),
            }
        }
        draw(&editor)?;
    }
}

/// Raw mode for as long as this value lives: keys arrive one by one and are not echoed. Signals
/// (Ctrl-C, Ctrl-Z) are read as keys too. Dropping it restores the terminal exactly as it was.
#[cfg(unix)]
pub(crate) struct RawMode {
    saved: libc::termios,
}

#[cfg(unix)]
impl RawMode {
    pub(crate) fn enable() -> std::io::Result<Self> {
        // SAFETY: `termios` is a plain C struct; tcgetattr fills it in for fd 0 and we only use
        // it after checking that the call succeeded.
        let mut saved: libc::termios = unsafe { std::mem::zeroed() };
        if unsafe { libc::tcgetattr(0, &mut saved) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
        let mut raw = saved;
        // No line buffering, no echo, no signals from keys; Enter arrives as `\r`.
        raw.c_lflag &= !(libc::ICANON | libc::ECHO | libc::ISIG | libc::IEXTEN);
        raw.c_iflag &= !(libc::IXON | libc::ICRNL);
        raw.c_cc[libc::VMIN] = 1; // wait for at least one byte
        raw.c_cc[libc::VTIME] = 0;
        // SAFETY: `raw` is a valid termios copied from the terminal's own settings.
        if unsafe { libc::tcsetattr(0, libc::TCSAFLUSH, &raw) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(RawMode { saved })
    }
}

#[cfg(unix)]
impl Drop for RawMode {
    fn drop(&mut self) {
        // SAFETY: restores the settings read in `enable` for the same terminal.
        unsafe { libc::tcsetattr(0, libc::TCSAFLUSH, &self.saved) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn here() -> std::path::PathBuf {
        std::env::temp_dir()
    }

    /// Type `keys` into a fresh editor with `history`; returns the editor.
    fn typed(history: &[&str], keys: Vec<Key>) -> LineEditor {
        let history: Vec<String> = history.iter().map(|s| s.to_string()).collect();
        let mut e = LineEditor::new(&history);
        for key in keys {
            e.key(key, &here(), None);
        }
        e
    }

    fn chars(text: &str) -> Vec<Key> {
        text.chars().map(Key::Char).collect()
    }

    #[test]
    fn test_decode() {
        let (keys, used) = decode(b"ab\x1b[A\x1b[D\x7f\r\x1b[3~\x01\x05\x1bOH");
        assert_eq!(
            keys,
            [
                Key::Char('a'),
                Key::Char('b'),
                Key::Up,
                Key::Left,
                Key::Backspace,
                Key::Enter,
                Key::Delete,
                Key::Home,
                Key::End,
                Key::Home
            ]
        );
        assert_eq!(used, 19); // every byte used
        // An escape sequence or a UTF-8 character cut in half waits for more bytes.
        assert_eq!(decode(b"x\x1b["), (vec![Key::Char('x')], 1));
        assert_eq!(decode("é".as_bytes()), (vec![Key::Char('é')], 2));
        assert_eq!(decode(&"é".as_bytes()[..1]), (vec![], 0));
        // Ctrl-right (ESC [ 1 ; 5 C) is still "right".
        assert_eq!(decode(b"\x1b[1;5C").0, [Key::Right]);
    }

    #[test]
    fn test_decode_scroll_keys() {
        // PageUp / PageDown (including Shift/Ctrl-PageUp/PageDown).
        assert_eq!(decode(b"\x1b[5~").0, [Key::PageUp]);
        assert_eq!(decode(b"\x1b[6~").0, [Key::PageDown]);
        assert_eq!(decode(b"\x1b[5;2~").0, [Key::PageUp]);
        assert_eq!(decode(b"\x1b[6;5~").0, [Key::PageDown]);
        // Shift/Ctrl-Up / -Down scroll a line at a time (plain Up/Down still recall history).
        assert_eq!(decode(b"\x1b[1;2A").0, [Key::ScrollUp]);
        assert_eq!(decode(b"\x1b[1;2B").0, [Key::ScrollDown]);
        assert_eq!(decode(b"\x1b[1;5A").0, [Key::ScrollUp]);
        assert_eq!(decode(b"\x1b[1;5B").0, [Key::ScrollDown]);
        assert_eq!(decode(b"\x1b[A").0, [Key::Up]);
        // SGR mouse wheel: button 64 is up, 65 is down; a left press is a click (column, row);
        // its release and other buttons are ignored.
        assert_eq!(decode(b"\x1b[<64;10;20M").0, [Key::ScrollUp]);
        assert_eq!(decode(b"\x1b[<65;10;20M").0, [Key::ScrollDown]);
        assert_eq!(
            decode(b"\x1b[<0;10;20M").0,
            [Key::Click { row: 20, col: 10 }]
        );
        assert_eq!(
            decode(b"\x1b[<32;12;21M").0,
            [Key::Drag { row: 21, col: 12 }]
        );
        assert_eq!(
            decode(b"\x1b[<0;10;20m").0,
            [Key::Release { row: 20, col: 10 }]
        );
        assert_eq!(decode(b"\x1b[<2;10;20M").0, []);
        // A wheel report arriving in pieces waits for the final byte.
        assert_eq!(decode(b"\x1b[<64;10"), (vec![], 0));
    }

    #[test]
    fn test_editing() {
        let mut keys = chars("ls -la");
        keys.extend([Key::Left, Key::Left, Key::Left, Key::Backspace]);
        let e = typed(&[], keys);
        assert_eq!((e.text().as_str(), e.cursor), ("ls-la", 2));

        let e = typed(&[], [chars("git log main"), vec![Key::KillWord]].concat());
        assert_eq!(e.text(), "git log ");
        let e = typed(&[], [chars("abc"), vec![Key::Home, Key::KillEnd]].concat());
        assert_eq!(e.text(), "");
        let e = typed(
            &[],
            [chars("abc"), vec![Key::Left, Key::KillStart]].concat(),
        );
        assert_eq!((e.text().as_str(), e.cursor), ("c", 0));
        let e = typed(&[], [chars("abc"), vec![Key::Interrupt]].concat());
        assert_eq!(e.text(), "");
        let mut e = LineEditor::new(&[]);
        assert_eq!(e.key(Key::Eof, &here(), None), Action::Eof);
        assert_eq!(
            typed(&[], chars("hi")).key(Key::Enter, &here(), None),
            Action::Submit("hi".into())
        );
    }

    #[test]
    fn test_history() {
        let history = ["first", "second"];
        let e = typed(&history, [chars("draft"), vec![Key::Up]].concat());
        assert_eq!(e.text(), "second");
        let e = typed(
            &history,
            [chars("draft"), vec![Key::Up, Key::Up, Key::Up]].concat(),
        );
        assert_eq!(e.text(), "first");
        // Down past the newest entry brings the draft back.
        let e = typed(
            &history,
            [chars("draft"), vec![Key::Up, Key::Down]].concat(),
        );
        assert_eq!(e.text(), "draft");
        let e = typed(&[], vec![Key::Up]);
        assert_eq!(e.text(), "");
    }

    #[test]
    fn test_complete() {
        let dir = std::env::temp_dir().join(format!("cyore-complete-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("Documents")).unwrap();
        std::fs::create_dir_all(dir.join("Downloads")).unwrap();
        std::fs::write(dir.join("notes.txt"), "").unwrap();
        std::fs::write(dir.join(".hidden"), "").unwrap();
        assert_eq!(
            complete("no", &dir, None),
            Completion::Insert("tes.txt ".into())
        );
        assert_eq!(
            complete("Docu", &dir, None),
            Completion::Insert("ments/".into())
        );
        assert_eq!(complete("D", &dir, None), Completion::Insert("o".into()));
        assert_eq!(
            complete("Do", &dir, None),
            Completion::Choices(vec!["Documents/".into(), "Downloads/".into()])
        );
        assert_eq!(
            complete(".h", &dir, None),
            Completion::Insert("idden ".into())
        );
        assert_eq!(complete("zzz", &dir, None), Completion::None);
        // Inside a folder, and from home with ~.
        let home = dir.display().to_string();
        assert_eq!(
            complete("~/no", &here(), Some(&home)),
            Completion::Insert("tes.txt ".into())
        );
        // Through the editor: `cd Docu<Tab>` → `cd Documents/`.
        let mut e = LineEditor::new(&[]);
        for k in chars("cd Docu") {
            e.key(k, &dir, None);
        }
        e.key(Key::Tab, &dir, None);
        assert_eq!(e.text(), "cd Documents/");
        e.key(Key::Interrupt, &dir, None);
        for k in chars("ls Do") {
            e.key(k, &dir, None);
        }
        e.key(Key::Tab, &dir, None);
        assert_eq!(e.hint.as_deref(), Some("Documents/  Downloads/"));
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn test_complete_slash() {
        let cmds: Vec<String> = ["help", "history", "status", "shortcuts", "exit"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        // One match completes fully, with a trailing space.
        assert_eq!(
            complete_slash("/st", &cmds),
            Completion::Insert("atus ".into())
        );
        assert_eq!(
            complete_slash("/e", &cmds),
            Completion::Insert("xit ".into())
        );
        assert_eq!(
            complete_slash("/sh", &cmds),
            Completion::Insert("ortcuts ".into())
        );
        // Several match and agree no further → list them (each with its /).
        assert_eq!(
            complete_slash("/s", &cmds),
            Completion::Choices(vec!["/status".into(), "/shortcuts".into()])
        );
        assert_eq!(
            complete_slash("/h", &cmds),
            Completion::Choices(vec!["/help".into(), "/history".into()])
        );
        assert_eq!(complete_slash("/zzz", &cmds), Completion::None);
    }

    #[test]
    fn test_slash_tab_and_live_menu() {
        let cmds: Vec<String> = ["status", "shortcuts"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let mut e = LineEditor::new(&[]).with_slash(&cmds);
        for k in chars("/sta") {
            e.key(k, &here(), None);
        }
        // Live menu shows the single match while typing.
        assert_eq!(e.hint.as_deref(), Some("/status"));
        e.key(Key::Tab, &here(), None);
        assert_eq!(e.text(), "/status ");
    }

    /// The open slash menu takes ↑/↓ (moving its highlight, wrapping round), Enter runs the
    /// highlighted command and Tab fills it in; without the menu ↑ recalls history as before.
    #[test]
    fn test_slash_menu_arrow_keys() {
        let cmds: Vec<String> = ["help", "history", "status"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let history = ["ls -la".to_string()];
        let mut e = LineEditor::new(&history).with_slash(&cmds);
        e.key(Key::Char('/'), &here(), None);
        assert_eq!(e.slash_menu(), Some((cmds.clone(), 0)));
        e.key(Key::Up, &here(), None); // wraps to the last entry
        assert_eq!(e.slash_menu().unwrap().1, 2);
        e.key(Key::Down, &here(), None);
        e.key(Key::Down, &here(), None);
        assert_eq!(e.slash_menu().unwrap().1, 1);
        assert_eq!(
            e.text(),
            "/",
            "moving the highlight does not change the text"
        );
        assert_eq!(
            e.key(Key::Enter, &here(), None),
            Action::Submit("/history".into())
        );
        // Typing narrows the list and the highlight starts again at the top.
        let mut e = LineEditor::new(&history).with_slash(&cmds);
        for k in chars("/h") {
            e.key(k, &here(), None);
        }
        e.key(Key::Down, &here(), None);
        e.key(Key::Tab, &here(), None);
        assert_eq!(e.text(), "/history ");
        assert_eq!(e.slash_menu(), None, "a space closes the menu");
        // No menu: ↑ is history.
        let mut e = LineEditor::new(&history).with_slash(&cmds);
        e.key(Key::Up, &here(), None);
        assert_eq!(e.text(), "ls -la");
    }

    #[test]
    fn test_reverse_search() {
        let history = ["git status", "ls -la", "git log main", "cd src"];
        // Ctrl-R, then type "git": the newest matching request ("git log main") is shown.
        let e = typed(&history, [vec![Key::ReverseSearch], chars("git")].concat());
        assert_eq!(e.text(), "git log main");
        assert!(e.hint.as_deref().unwrap().contains("reverse-search"));
        // Ctrl-R again steps to the older match ("git status").
        let e = typed(
            &history,
            [
                vec![Key::ReverseSearch],
                chars("git"),
                vec![Key::ReverseSearch],
            ]
            .concat(),
        );
        assert_eq!(e.text(), "git status");
        // Enter accepts the match onto the line (search ends; the text stays for editing).
        let mut e = typed(&history, [vec![Key::ReverseSearch], chars("ls")].concat());
        assert_eq!(e.key(Key::Enter, &here(), None), Action::Edit);
        assert_eq!(e.text(), "ls -la");
        // Ctrl-C cancels back to what was typed.
        let mut e = typed(&history, chars("draft"));
        e.key(Key::ReverseSearch, &here(), None);
        e.key(Key::Char('g'), &here(), None);
        e.key(Key::Interrupt, &here(), None);
        assert_eq!(e.text(), "draft");
        // No match: the draft stays and the hint says so.
        let e = typed(&history, [vec![Key::ReverseSearch], chars("zzz")].concat());
        assert!(e.hint.as_deref().unwrap().contains("no match"));
    }

    #[test]
    fn test_menu_keys() {
        assert_eq!(menu_key(&Key::Down, 0, 3), MenuStep::Move(1));
        assert_eq!(menu_key(&Key::Up, 0, 3), MenuStep::Move(2));
        assert_eq!(menu_key(&Key::Right, 0, 3), MenuStep::Move(1));
        assert_eq!(menu_key(&Key::Left, 0, 3), MenuStep::Move(2));
        assert_eq!(menu_key(&Key::Enter, 2, 3), MenuStep::Pick(2));
        assert_eq!(menu_key(&Key::Char('2'), 0, 3), MenuStep::Pick(1));
        assert_eq!(menu_key(&Key::Char('9'), 0, 3), MenuStep::Ignore);
        assert_eq!(menu_key(&Key::Char('y'), 1, 3), MenuStep::Pick(0));
        assert_eq!(menu_key(&Key::Char('n'), 0, 3), MenuStep::Pick(2));
        assert_eq!(menu_key(&Key::Char('?'), 0, 3), MenuStep::Pick(1));
        assert_eq!(menu_key(&Key::Interrupt, 0, 3), MenuStep::Cancel);
        assert_eq!(menu_key(&Key::Char('x'), 0, 3), MenuStep::Ignore);
    }

    #[test]
    fn test_visible_scrolls_to_the_cursor() {
        let line: Vec<char> = "abcdefghij".chars().collect();
        assert_eq!(visible(&line, 3, 20), ("abcdefghij".into(), 3));
        assert_eq!(visible(&line, 10, 5), ("ghij".into(), 4));
        assert_eq!(visible(&line, 0, 5), ("abcde".into(), 0));
    }
}
