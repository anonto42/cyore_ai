// The full-screen viewport (add-fullscreen-viewport): on an interactive terminal Cyore runs on the
// alternate screen as a bordered frame — a scrollable content region holding the conversation with
// the input box pinned at the bottom. The conversation is kept here as an in-memory line buffer and
// only a window of it is drawn, so the real terminal is never scrolled; PageUp/PageDown, Ctrl-Up/
// Ctrl-Down and the mouse wheel move that window, and new output snaps it back to the newest line.
//
// Cyore is a tiny offline binary, so there is no TUI framework: the frame is hand-written ANSI over
// `std` and the `libc` already used for terminal size and raw mode (Stage 3). All the delicate
// output rendering (ui.rs) is reused unchanged — the agent's lines are captured as produced and this
// module only wraps, pads and frames them. When output is not a terminal, this module is not used
// at all and output stays plain streamed lines (so pipes, scripts and tests are unaffected).
//
// The look follows a terminal coding agent's start screen (claude-style-viewport): no outer border.
// The conversation fills the top of the screen with a one-column margin; at the bottom sit the
// chrome rows — a hint row (update indicator, "more below" hint), a rule, the input (`❯ …`, one or
// more rows: a long request wraps), a second rule, and under it either the status line (`? for
// shortcuts` left, folder and branch right) or a menu (the matching /commands, Tab's choices, the
// Ctrl-R search). A *panel* (the permission menu) replaces the rules, input and status line while
// it is shown, as an agent's permission prompt takes the input's place.

/// Rows of chrome under the content in the usual case: hint, rule, input row, rule, status line.
pub const CHROME_ROWS: usize = 5;

/// The horizontal rule drawn above and below the input row.
const H: char = '─';

/// The visible width of `s` in columns, ignoring ANSI escape sequences (`\x1b[…m`), which take no
/// space on screen. Non-ASCII is counted one column per `char` (good enough for the box and Cyore's
/// Latin output; the existing wrapping makes the same assumption).
pub fn visible_width(s: &str) -> usize {
    let mut width = 0;
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            // Skip an escape sequence: `\x1b[` … final byte in `@`..`~` (covers `m`, `K`, etc.).
            if chars.peek() == Some(&'[') {
                chars.next();
                while let Some(&n) = chars.peek() {
                    chars.next();
                    if ('@'..='~').contains(&n) {
                        break;
                    }
                }
            }
            continue;
        }
        width += 1;
    }
    width
}

/// `s` without its ANSI escape sequences: the text as it reads on screen (for copying).
pub fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for n in chars.by_ref() {
                    if ('@'..='~').contains(&n) {
                        break;
                    }
                }
            }
            continue;
        }
        out.push(c);
    }
    out
}

/// A mouse selection over the conversation, in screen cells (0-based row and column): where the
/// button went down and where the pointer is now (fix-tui-navigation).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Selection {
    anchor: (usize, usize),
    head: (usize, usize),
    dragged: bool,
}

impl Selection {
    /// Start and end in reading order.
    fn ordered(&self) -> ((usize, usize), (usize, usize)) {
        if self.head < self.anchor {
            (self.head, self.anchor)
        } else {
            (self.anchor, self.head)
        }
    }

    /// The selected columns of `row` (start, end exclusive), if the row is part of it. Rows in
    /// the middle are selected whole.
    fn columns(&self, row: usize, len: usize) -> Option<(usize, usize)> {
        let ((r1, c1), (r2, c2)) = self.ordered();
        if row < r1 || row > r2 {
            return None;
        }
        let from = if row == r1 { c1.min(len) } else { 0 };
        let to = if row == r2 { (c2 + 1).min(len) } else { len };
        Some((from, to.max(from)))
    }
}

/// Re-wrap a conversation line that no longer fits in `width` visible columns. The agent's output
/// is already word-wrapped to the width it had when it was printed, so most lines pass through
/// whole; a line only reaches the loop below when the window got narrower afterwards (a tablet
/// rotated, an on-screen keyboard opened). Then it breaks at the last space that fits, never
/// inside a word (fix-tablet-session: cutting at the exact column showed "close" / "d;"), and
/// each later row starts under the line's text: its leading spaces plus a leading `●`, `•`, `-`,
/// `✗`, `✓` or `⎿` marker. Only a word longer than a whole row is cut. ANSI escape sequences are
/// carried through and take no room.
pub fn wrap_visible(s: &str, width: usize) -> Vec<String> {
    if width == 0 || visible_width(s) <= width {
        return vec![s.to_string()];
    }
    // Each visible char with the escape sequences written just before it, so a break between
    // two chars never splits a sequence; `pending` ends with whatever follows the last char.
    let mut cells: Vec<(String, char)> = Vec::new();
    let mut pending = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' && chars.peek() == Some(&'[') {
            pending.push(c);
            pending.push('[');
            chars.next();
            while let Some(&n) = chars.peek() {
                pending.push(n);
                chars.next();
                if ('@'..='~').contains(&n) {
                    break;
                }
            }
            continue;
        }
        cells.push((std::mem::take(&mut pending), c));
    }
    let text: String = cells.iter().map(|(_, c)| *c).collect();
    let lead = text.chars().take_while(|&c| c == ' ').count();
    let hang = hang_width(&text, lead).min(width / 2);
    let mut out = Vec::new();
    let mut start = 0;
    while start < cells.len() {
        let indent = if out.is_empty() { 0 } else { hang };
        let room = width.saturating_sub(indent).max(1);
        let end = if cells.len() - start <= room {
            cells.len()
        } else {
            // The last space that leaves the row within `room`; not one of the leading spaces,
            // which would leave a row of nothing but indent.
            let earliest = if out.is_empty() { lead + 1 } else { start + 1 };
            (earliest..=start + room)
                .rev()
                .find(|&i| cells[i].1 == ' ')
                .unwrap_or(start + room)
        };
        let mut row = " ".repeat(indent);
        for (escapes, c) in &cells[start..end] {
            row.push_str(escapes);
            row.push(*c);
        }
        // The spaces at the break are dropped, but not the colour changes written with them.
        let mut next = end;
        while next < cells.len() && cells[next].1 == ' ' {
            row.push_str(&cells[next].0);
            next += 1;
        }
        out.push(row);
        start = next;
    }
    match out.last_mut() {
        Some(last) => last.push_str(&pending),
        None => out.push(pending),
    }
    out
}

/// How far a line's later rows are indented: its leading spaces (`lead`), and a list or reply
/// marker after them with the spaces that follow it ("● ", "⎿  "), so the text lines up.
fn hang_width(text: &str, lead: usize) -> usize {
    let rest: String = text.chars().skip(lead).collect();
    let marker = ['●', '•', '-', '✗', '✓', '⎿']
        .iter()
        .find(|m| rest.starts_with(**m) && rest[m.len_utf8()..].starts_with(' '));
    match marker {
        Some(m) => {
            let spaces = rest[m.len_utf8()..]
                .chars()
                .take_while(|&c| c == ' ')
                .count();
            lead + 1 + spaces
        }
        None => lead,
    }
}

/// Cut `s` into pieces of exactly `width` visible columns (the last may be shorter), carrying
/// ANSI escape sequences through. For rows that must end at the screen edge (`Screen::fit`),
/// where only the first piece is kept. A single very wide `char` past an empty line is still
/// emitted so nothing is lost.
fn cut_visible(s: &str, width: usize) -> Vec<String> {
    if width == 0 || visible_width(s) <= width {
        return vec![s.to_string()];
    }
    let mut out = Vec::new();
    let mut current = String::new();
    let mut col = 0;
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' && chars.peek() == Some(&'[') {
            current.push(c);
            current.push('[');
            chars.next();
            while let Some(&n) = chars.peek() {
                current.push(n);
                chars.next();
                if ('@'..='~').contains(&n) {
                    break;
                }
            }
            continue;
        }
        if col == width {
            out.push(std::mem::take(&mut current));
            col = 0;
        }
        current.push(c);
        col += 1;
    }
    if !current.is_empty() || out.is_empty() {
        out.push(current);
    }
    out
}

/// The in-memory conversation and the window currently shown.
pub struct Screen {
    /// Every finished line the agent has produced, in order (may contain ANSI colour).
    lines: Vec<String>,
    /// Text written since the last newline: a prompt such as `Run this? (y/n) ` is shown here
    /// before the answer arrives, then finished into `lines` by the next newline (or `flush_partial`).
    partial: String,
    /// How many visual rows the view is scrolled up from the newest line; 0 follows the tail.
    scroll: usize,
    width: usize,
    height: usize,
    /// Whether to paint the chrome (dim rules and status line). Off for plain tests.
    color: bool,
    /// The status line's left and right parts, plain text (the agent sets them before each prompt:
    /// the folder can change with `cd`). Painted dim and laid out to the width at render time.
    status: (String, String),
    /// The input rows, already rendered (`❯ ` on the first, an indent on the rest).
    input: Vec<String>,
    /// Rows shown under the bottom rule instead of the status line (a menu), when not empty.
    below: Vec<String>,
    /// Rows shown instead of the whole input area (the permission menu), when not empty.
    panel: Vec<String>,
    /// The text being selected with the mouse, if any (drawn in reverse video).
    selection: Option<Selection>,
    /// A short notice for the row above the input, e.g. "Copied 42 characters".
    notice: Option<String>,
    /// The model's answer while it is being written (live.rs): drawn after the conversation and
    /// replaced as it grows, then cleared when the finished answer is added as ordinary lines.
    live: Vec<String>,
}

impl Screen {
    pub fn new(width: usize, height: usize) -> Self {
        Screen {
            lines: Vec::new(),
            partial: String::new(),
            scroll: 0,
            width,
            height,
            color: false,
            status: (String::new(), String::new()),
            input: vec![String::new()],
            below: Vec::new(),
            panel: Vec::new(),
            selection: None,
            notice: None,
            live: Vec::new(),
        }
    }

    /// Show `text` (already formatted, may be several lines) as the answer being written,
    /// replacing what was shown before; an empty text removes it.
    pub fn set_live(&mut self, text: &str) {
        // Like new output, the answer being written brings the view back to the newest line.
        self.selection = None;
        self.scroll = 0;
        self.live = if text.is_empty() {
            Vec::new()
        } else {
            text.lines().map(str::to_string).collect()
        };
    }

    /// The mouse went down at this screen cell: start a selection there, if it is on the
    /// conversation (not on the hint row, rules, input or status line).
    pub fn start_selection(&mut self, row: usize, col: usize) {
        self.notice = None;
        self.selection = self
            .hint_row_index()
            .filter(|&hint| row < hint)
            .map(|_| Selection {
                anchor: (row, col),
                head: (row, col),
                dragged: false,
            });
    }

    /// The mouse moved with the button down: the selection now ends here (kept on the
    /// conversation rows).
    pub fn extend_selection(&mut self, row: usize, col: usize) {
        let last = self.hint_row_index().unwrap_or(0).saturating_sub(1);
        if let Some(sel) = &mut self.selection {
            sel.head = (row.min(last), col);
            sel.dragged = true;
        }
    }

    /// The button went up: the selected text (lines joined with newlines, trailing spaces and
    /// the left margin dropped), or `None` for a plain click (which clears the selection). The
    /// highlight stays until the next key, click or output.
    pub fn finish_selection(&mut self) -> Option<String> {
        let sel = self.selection.filter(|s| s.dragged);
        let Some(sel) = sel else {
            self.selection = None;
            return None;
        };
        let rows = self.rows_plain();
        let ((r1, _), (r2, _)) = sel.ordered();
        let mut lines = Vec::new();
        for (row, text) in rows.iter().enumerate().take(r2 + 1).skip(r1) {
            let chars: Vec<char> = text.chars().collect();
            let (from, to) = sel.columns(row, chars.len()).unwrap_or((0, 0));
            // Column 0 is the conversation's one-column margin, not text.
            let from = from.max(1).min(to.max(1));
            let piece: String = chars[from.min(chars.len())..to.max(from).min(chars.len())]
                .iter()
                .collect();
            lines.push(piece.trim_end().to_string());
        }
        let text = lines.join("\n");
        (!text.trim().is_empty()).then_some(text)
    }

    /// Drop the selection highlight (and the notice): a key was pressed.
    pub fn clear_selection(&mut self) {
        self.selection = None;
        self.notice = None;
    }

    /// Show `text` on the row above the input until the next key, click or output.
    pub fn set_notice(&mut self, text: &str) {
        self.notice = Some(text.to_string());
    }

    /// Every screen row as it reads (no colours), for copying a selection.
    fn rows_plain(&self) -> Vec<String> {
        self.clone_layout()
            .rows(None)
            .iter()
            .map(|r| strip_ansi(r))
            .collect()
    }

    /// A copy of everything that decides the layout (lines, scroll, size, input, menus).
    fn clone_layout(&self) -> Screen {
        Screen {
            lines: self.lines.clone(),
            partial: self.partial.clone(),
            scroll: self.scroll,
            width: self.width,
            height: self.height,
            color: false,
            status: self.status.clone(),
            input: self.input.clone(),
            below: self.below.clone(),
            panel: self.panel.clone(),
            selection: None,
            notice: None,
            live: self.live.clone(),
        }
    }

    /// The input rows to draw between the rules (at least one row is always drawn).
    pub fn set_input(&mut self, rows: Vec<String>) {
        self.input = rows;
        self.clamp_scroll();
    }

    /// A menu to show under the input instead of the status line; empty brings the status back.
    pub fn set_below(&mut self, rows: Vec<String>) {
        self.below = rows;
        self.clamp_scroll();
    }

    /// A panel to show instead of the whole input area; empty brings the input back.
    pub fn set_panel(&mut self, rows: Vec<String>) {
        self.panel = rows;
        self.clamp_scroll();
    }

    /// Whether a panel is shown (the cursor is hidden then: there is no input to type into).
    pub fn has_panel(&self) -> bool {
        !self.panel.is_empty()
    }

    /// Paint the chrome dim (a colour terminal).
    pub fn set_color(&mut self, color: bool) {
        self.color = color;
    }

    /// Whether the chrome is painted (so menus drawn with it can match).
    pub fn color(&self) -> bool {
        self.color
    }

    /// The status line under the input: `left` hint and `right` location, plain text.
    pub fn set_status(&mut self, left: &str, right: &str) {
        self.status = (left.to_string(), right.to_string());
    }

    /// The text width of a content row: one column of margin on each side.
    pub fn inner_width(width: usize) -> usize {
        width.saturating_sub(2).max(1)
    }

    /// The hint row (1-based) while no request is being typed — one input row and the status line,
    /// as while a command runs — for the pinned spinner (activity.rs), which draws there from its
    /// own thread without access to the screen.
    /// `None` when the screen is so short that the hint row is not drawn at all.
    pub fn idle_hint_row(height: usize) -> Option<usize> {
        let idle = Screen::new(1, height);
        (idle.content_height() + 1)
            .checked_sub(idle.overflow())
            .filter(|row| *row > 0)
    }

    /// The bottom area (everything under the hint row), cut to fit: it may take every row but the
    /// hint row and one row of conversation. A panel keeps its *last* rows (the permission menu's
    /// options are at its end); otherwise rows go from the end (the menu, then the status line),
    /// keeping at least the rule and the input, so the input row never moves.
    fn bottom(&self) -> Vec<String> {
        let room = self.height.saturating_sub(2);
        if !self.panel.is_empty() {
            let skip = self.panel.len().saturating_sub(room.max(1));
            return self.panel[skip..].to_vec();
        }
        let rule = self.paint("2", &H.to_string().repeat(self.width));
        let mut rows = vec![rule.clone()];
        if self.input.is_empty() {
            rows.push(String::new());
        }
        rows.extend(self.input.iter().cloned());
        let keep = rows.len();
        rows.push(rule);
        if self.below.is_empty() {
            rows.push(self.status_row());
        } else {
            rows.extend(self.below.iter().cloned());
        }
        rows.truncate(room.max(keep));
        rows
    }

    /// How many content rows fit above the chrome (the hint row, then the bottom area).
    pub fn content_height(&self) -> usize {
        self.height.saturating_sub(1 + self.bottom().len()).max(1)
    }

    /// On a very short screen (a few rows) even one content row, the hint row and the input don't
    /// all fit: this many rows are dropped from the top, so the input is the last thing to go.
    fn overflow(&self) -> usize {
        (self.content_height() + 1 + self.bottom().len()).saturating_sub(self.height)
    }

    /// Append freshly produced output (which may contain several `\n`-separated lines, and may end
    /// mid-line). Each newline finishes a line; anything after the last newline waits in `partial`
    /// so a flushed prompt shows before its answer. Appending always returns the view to the newest
    /// line.
    pub fn push(&mut self, text: &str) {
        // The conversation moves: a selection would now cover other text.
        self.selection = None;
        self.notice = None;
        self.partial.push_str(text);
        while let Some(i) = self.partial.find('\n') {
            let line: String = self.partial.drain(..=i).collect();
            self.lines.push(line.trim_end_matches('\n').to_string());
        }
        self.scroll = 0;
    }

    /// Finish the current partial line as its own line, if any (so a `write!` prompt is not merged
    /// with what is written next). Used before reading an answer.
    pub fn flush_partial(&mut self) {
        if !self.partial.is_empty() {
            let line = std::mem::take(&mut self.partial);
            self.lines.push(line);
            self.scroll = 0;
        }
    }

    /// Forget the whole conversation (`/clear`).
    pub fn clear(&mut self) {
        self.lines.clear();
        self.partial.clear();
        self.scroll = 0;
    }

    pub fn set_size(&mut self, width: usize, height: usize) {
        self.width = width;
        self.height = height;
        self.clamp_scroll();
    }

    pub fn width(&self) -> usize {
        self.width
    }

    /// How many rows PageUp/PageDown move: one content region, keeping one row of overlap.
    pub fn page_rows(&self) -> usize {
        self.content_height().saturating_sub(1).max(1)
    }

    /// Every content line wrapped to the inner width (what is actually drawable, in order).
    fn visual_rows(&self) -> Vec<String> {
        let inner = Self::inner_width(self.width);
        let mut rows: Vec<String> = self
            .lines
            .iter()
            .flat_map(|l| wrap_visible(l, inner))
            .collect();
        // A prompt written without a trailing newline is shown as the last line until it finishes.
        if !self.partial.is_empty() {
            rows.extend(wrap_visible(&self.partial, inner));
        }
        // The answer being written comes last, so the view (at the newest line) follows it.
        rows.extend(self.live.iter().flat_map(|l| wrap_visible(l, inner)));
        rows
    }

    fn max_scroll(&self) -> usize {
        let total = self.visual_rows().len();
        total.saturating_sub(self.content_height())
    }

    fn clamp_scroll(&mut self) {
        self.scroll = self.scroll.min(self.max_scroll());
    }

    /// Scroll up (toward older lines) by `n` rows; returns whether the view moved.
    pub fn scroll_up(&mut self, n: usize) -> bool {
        self.selection = None;
        let before = self.scroll;
        self.scroll = (self.scroll + n).min(self.max_scroll());
        self.scroll != before
    }

    /// Scroll down (toward newer lines) by `n` rows; returns whether the view moved.
    pub fn scroll_down(&mut self, n: usize) -> bool {
        self.selection = None;
        let before = self.scroll;
        self.scroll = self.scroll.saturating_sub(n);
        self.scroll != before
    }

    /// Jump back to the newest line (a click on the "PgDn for newer" notice).
    pub fn scroll_to_newest(&mut self) {
        self.selection = None;
        self.scroll = 0;
    }

    /// Which screen row (0-based) holds the hint row, if it is on screen: it follows the content
    /// rows, less any rows pushed off the top when the bottom part is tall.
    pub fn hint_row_index(&self) -> Option<usize> {
        self.content_height().checked_sub(self.overflow())
    }

    /// True when the view is not at the newest line (so a "more below" hint is worth showing).
    pub fn scrolled_back(&self) -> bool {
        self.scroll > 0
    }

    /// Paint `text` with the ANSI code `code` when colour is on.
    fn paint(&self, code: &str, text: &str) -> String {
        if self.color && !text.is_empty() {
            format!("\x1b[{code}m{text}\x1b[0m")
        } else {
            text.to_string()
        }
    }

    /// Every screen row, top to bottom, as plain row text (no cursor movement): the content window,
    /// then the hint row, then either the panel or the rule, the input rows, a rule and the status
    /// line (or the menu under the input). `indicator` is the update notice, if any. Kept apart from
    /// `frame` so tests can check the layout row by row.
    pub fn rows(&self, indicator: Option<&str>) -> Vec<String> {
        let content_h = self.content_height();
        let visual = self.visual_rows();
        // The window of content rows currently visible.
        let end = visual.len().saturating_sub(self.scroll);
        let start = end.saturating_sub(content_h);
        let window = &visual[start..end];

        let mut rows = Vec::with_capacity(self.height);
        // Content rows with a one-column left margin; blanks fill a short conversation so the input
        // stays pinned to the bottom of the screen.
        for i in 0..content_h {
            rows.push(match window.get(i) {
                Some(line) => format!(" {line}"),
                None => String::new(),
            });
        }
        rows.push(self.hint_row(indicator));
        rows.extend(self.bottom());
        let over = self.overflow().min(rows.len());
        rows.drain(..over);
        // The selected cells in reverse video (the row loses its colours while selected).
        if let Some(sel) = &self.selection {
            let hint = self.hint_row_index().unwrap_or(0);
            for (i, row) in rows.iter_mut().enumerate().take(hint) {
                let plain: Vec<char> = strip_ansi(row).chars().collect();
                if let Some((from, to)) = sel.columns(i, plain.len()) {
                    let part = |a: usize, b: usize| plain[a..b].iter().collect::<String>();
                    *row = format!(
                        "{}\x1b[7m{}\x1b[27m{}",
                        part(0, from),
                        part(from, to),
                        part(to, plain.len())
                    );
                }
            }
        }
        rows
    }

    /// Build the whole frame as one string that redraws the screen: each row is placed with an
    /// absolute cursor move and cleared before it is written (`\x1b[K`), so leftovers from a
    /// previous frame vanish without a full-screen wipe (less flicker), and a row that fills the
    /// last column never makes the terminal scroll. The caller positions the cursor afterwards.
    pub fn frame(&self, indicator: Option<&str>) -> String {
        let mut out = String::new();
        for (i, row) in self.rows(indicator).iter().enumerate() {
            out.push_str(&format!("\x1b[{};1H\x1b[K{}", i + 1, self.fit(row)));
        }
        out
    }

    /// `row` cut to the screen width, so a row never wraps onto the next one (which would push the
    /// layout down). A cut row ends with a colour reset, in case the cut fell inside a coloured run.
    fn fit(&self, row: &str) -> String {
        if visible_width(row) <= self.width {
            return row.to_string();
        }
        let mut cut = cut_visible(row, self.width).swap_remove(0);
        if self.color {
            cut.push_str("\x1b[0m");
        }
        cut
    }

    /// The row just above the input: right-aligned notices — "more below" while scrolled back, and
    /// the update indicator (e.g. `v0.11.0 ⬆ /update`) once the background check finds a release.
    fn hint_row(&self, indicator: Option<&str>) -> String {
        let mut parts: Vec<String> = Vec::new();
        let mut width = 0;
        if let Some(notice) = &self.notice {
            width += visible_width(notice);
            parts.push(self.paint("1", notice));
        }
        if self.scrolled_back() {
            if !parts.is_empty() {
                width += 3;
            }
            let more = "\u{2193} newer: PgDn/click";
            width += visible_width(more);
            parts.push(self.paint("2", more));
        }
        if let Some(ind) = indicator {
            let text = format!("{ind} /update");
            width += visible_width(&text) + if parts.is_empty() { 0 } else { 3 };
            parts.push(self.paint("1", &text));
        }
        if parts.is_empty() || width + 1 > self.width {
            return String::new();
        }
        let joined = parts.join(&self.paint("2", " \u{b7} "));
        format!("{}{joined}", " ".repeat(self.width - width - 1))
    }

    /// The status line: the hint on the left, where you are on the right, both dim. When they do
    /// not both fit, the hint goes first; a location wider than the screen is cut from its start.
    fn status_row(&self) -> String {
        let (left, right) = (&self.status.0, &self.status.1);
        let (lw, rw) = (left.chars().count(), right.chars().count());
        // Two columns of margin on the left (under the input text), one on the right.
        let room = self.width.saturating_sub(3);
        if lw + 2 + rw <= room {
            let gap = room - lw - rw;
            format!(
                "  {}{}{}",
                self.paint("2", left),
                " ".repeat(gap),
                self.paint("2", right)
            )
        } else {
            let cut: String = right.chars().skip(rw.saturating_sub(room)).collect();
            format!("  {}", self.paint("2", &cut))
        }
    }

    /// The screen row (1-based) of the first input row: content, hint row and the first rule,
    /// then here.
    pub fn input_row(&self) -> usize {
        (self.content_height() + 3)
            .saturating_sub(self.overflow())
            .max(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_visible_width_ignores_ansi() {
        assert_eq!(visible_width("hello"), 5);
        assert_eq!(visible_width("\x1b[1mhello\x1b[0m"), 5);
        assert_eq!(visible_width("\x1b[36m●\x1b[0m ok"), 4);
        assert_eq!(visible_width(""), 0);
    }

    #[test]
    fn test_wrap_visible_keeps_ansi_and_width() {
        let got = wrap_visible("\x1b[1mabcdef\x1b[0m", 3);
        assert_eq!(got.len(), 2);
        assert!(got.iter().all(|p| visible_width(p) <= 3), "{got:?}");
        // The whole text (minus the wrap) survives.
        let joined: String = got.join("");
        assert!(joined.contains("abc") && joined.contains("def"));
        // A short line passes through whole.
        assert_eq!(wrap_visible("hi", 10), vec!["hi"]);
    }

    #[test]
    fn test_narrowed_line_wraps_at_words_under_its_indent() {
        // A help line wrapped for a wider window, shown after the window got narrower: words
        // stay whole (the tablet showed "close" / "d;") and the rest lines up under the text.
        let line = "  it connects → open (closed again at once, nothing is sent); the device refuses → closed;";
        let got = wrap_visible(line, 40);
        assert!(got.iter().all(|r| visible_width(r) <= 40), "{got:?}");
        assert_eq!(
            got,
            [
                "  it connects → open (closed again at",
                "  once, nothing is sent); the device",
                "  refuses → closed;",
            ]
        );
        // Under a reply's marker, and through colour codes.
        let got = wrap_visible("\x1b[1m●\x1b[0m one two three four", 11);
        assert_eq!(got.len(), 3, "{got:?}");
        assert_eq!(strip_ansi(&got[0]), "● one two");
        assert_eq!(strip_ansi(&got[1]), "  three");
        assert_eq!(strip_ansi(&got[2]), "  four");
        assert!(got[0].starts_with("\x1b[1m●\x1b[0m"));
        // A word longer than a row is still cut, and nothing is lost.
        let got = wrap_visible("abcdefghij", 4);
        assert_eq!(got.concat(), "abcdefghij");
        assert!(got.iter().all(|r| visible_width(r) <= 4), "{got:?}");
    }

    #[test]
    fn test_frame_layout_pins_input_between_rules() {
        let mut s = Screen::new(30, 10);
        s.set_status("? for shortcuts", "~/x");
        s.push("one\ntwo\nthree\n");
        s.set_input(vec!["❯ go".to_string()]);
        let rows = s.rows(None);
        // Content + chrome = height, and the input sits where the cursor is parked.
        assert_eq!(rows.len(), 10, "{rows:?}");
        assert_eq!(s.input_row(), 8);
        // Content starts at the top with a one-column margin; no border around it.
        assert_eq!(rows[0], " one");
        assert_eq!(rows[2], " three");
        assert_eq!(rows[3], "");
        // Hint row (empty), rule, input, rule, status line.
        let rule = "─".repeat(30);
        assert_eq!(rows[5], "");
        assert_eq!(rows[6], rule);
        assert_eq!(rows[7], "❯ go");
        assert_eq!(rows[8], rule);
        assert!(rows[9].starts_with("  ? for shortcuts"), "{:?}", rows[9]);
        assert!(rows[9].ends_with("~/x"));
        assert_eq!(visible_width(&rows[9]), 29, "one column spare on the right");
        // The drawn frame places every row with an absolute cursor move.
        let frame = s.frame(None);
        assert!(frame.starts_with("\x1b[1;1H\x1b[K one"));
        assert!(frame.contains("\x1b[8;1H\x1b[K❯ go"));
        assert!(!frame.contains('\n'));
    }

    #[test]
    fn test_multirow_input_menu_and_panel_reshape_the_bottom() {
        let mut s = Screen::new(30, 12);
        s.set_status("? for shortcuts", "~/x");
        // Two input rows: the content shrinks by one, the cursor row moves up by one.
        s.set_input(vec!["❯ a long".to_string(), "  request".to_string()]);
        let rows = s.rows(None);
        assert_eq!(rows.len(), 12);
        // 6 content rows, the hint row, a rule, then the input (1-based row 9).
        assert_eq!(s.input_row(), 9);
        assert_eq!(rows[8], "❯ a long");
        assert_eq!(rows[9], "  request");
        assert!(rows[11].contains("shortcuts"));
        // A menu replaces the status line.
        s.set_below(vec!["  /help".to_string(), "  /history".to_string()]);
        let rows = s.rows(None);
        assert_eq!(rows.len(), 12);
        assert_eq!(rows[10], "  /help");
        assert_eq!(rows[11], "  /history");
        assert!(!rows.iter().any(|r| r.contains("shortcuts")));
        // A panel replaces rules, input and menu.
        s.set_panel(vec![
            "╭─╮".to_string(),
            "│❯│".to_string(),
            "╰─╯".to_string(),
        ]);
        let rows = s.rows(None);
        assert_eq!(rows.len(), 12);
        assert_eq!(rows[9..], ["╭─╮", "│❯│", "╰─╯"]);
        assert!(!rows.iter().any(|r| r.contains("❯ a long")));
        assert!(s.has_panel());
        s.set_panel(Vec::new());
        assert!(!s.has_panel());
    }

    #[test]
    fn test_idle_hint_row_matches_layout() {
        let mut s = Screen::new(40, 20);
        s.set_input(vec!["❯ ".to_string()]);
        s.set_status("? for shortcuts", "~/x");
        s.set_size(40, 20);
        // The row `rows` puts the hint on is the one the pinned spinner draws on.
        assert_eq!(Screen::idle_hint_row(20), Some(s.content_height() + 1));
        assert_eq!(Screen::idle_hint_row(20), Some(16));
        // Short screens: the hint row moves up with the dropped rows, then is gone.
        assert_eq!(Screen::idle_hint_row(4), Some(2)); // conversation, hint, rule, input
        assert_eq!(Screen::idle_hint_row(3), Some(1)); // the conversation row is dropped
        assert_eq!(Screen::idle_hint_row(2), None);
    }

    #[test]
    fn test_small_screen_never_overflows() {
        // A 10-row menu on a 9-row screen: cut so the frame is exactly the screen's height.
        let mut s = Screen::new(30, 9);
        s.set_input(vec!["❯ /".to_string()]);
        s.set_below((0..10).map(|i| format!("  /cmd{i}")).collect());
        let rows = s.rows(None);
        assert_eq!(rows.len(), 9, "{rows:?}");
        assert_eq!(s.content_height(), 1);
        assert_eq!(rows[s.input_row() - 1], "❯ /");
        assert!(rows.contains(&"  /cmd0".to_string()));
        // A tall panel keeps its last rows (the options).
        s.set_panel((0..12).map(|i| format!("p{i}")).collect());
        let rows = s.rows(None);
        assert_eq!(rows.len(), 9);
        assert_eq!(rows.last().unwrap(), "p11");
        // Rows wider than the screen are cut, never wrapped.
        let mut s = Screen::new(10, 8);
        s.set_panel(vec!["x".repeat(25)]);
        let frame = s.frame(None);
        assert!(!frame.contains(&"x".repeat(11)));
        assert!(frame.contains(&"x".repeat(10)));
    }

    #[test]
    fn test_tiny_screens_keep_the_input() {
        for height in 1..=6 {
            let mut s = Screen::new(20, height);
            s.set_input(vec!["❯ hi".to_string()]);
            s.push("old\nnew\n");
            let rows = s.rows(None);
            assert_eq!(rows.len(), height, "height {height}: {rows:?}");
            // The cursor row is the input row, whatever was dropped.
            assert_eq!(rows[s.input_row() - 1], "❯ hi", "height {height}: {rows:?}");
        }
        // Five rows: conversation, hint, rule, input, rule (the status line goes first).
        let mut s = Screen::new(20, 5);
        s.set_input(vec!["❯ hi".to_string()]);
        s.push("new\n");
        assert_eq!(s.rows(None)[0], " new");
        // A panel on a 3-row screen still shows its last row.
        s.set_size(20, 3);
        s.set_panel(vec!["a".into(), "b".into(), "3. No".into()]);
        let rows = s.rows(None);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows.last().unwrap(), "3. No");
    }

    #[test]
    fn test_status_row_drops_hint_when_narrow() {
        let mut s = Screen::new(20, 8);
        s.set_status("? for shortcuts", "~/a/long/folder/name");
        let status = s.rows(None).pop().unwrap();
        assert!(!status.contains("shortcuts"));
        assert!(visible_width(&status) <= 20);
        assert!(status.ends_with("name"));
    }

    #[test]
    fn test_push_and_tail_follow() {
        let mut s = Screen::new(40, 8); // content_height = 3
        for i in 0..10 {
            s.push(&format!("line {i}\n"));
        }
        // Following the tail: newest line is visible.
        assert!(s.frame(None).contains("line 9"));
        assert!(!s.frame(None).contains("line 0"));
    }

    #[test]
    fn test_scroll_up_down_and_clamp() {
        let mut s = Screen::new(40, 8); // content_height = 3
        for i in 0..10 {
            s.push(&format!("line {i}\n"));
        }
        assert!(s.scroll_up(3));
        assert!(s.scrolled_back());
        assert!(s.frame(None).contains("line 4")); // scrolled into older lines
        // Cannot scroll past the top.
        assert!(s.scroll_up(1000));
        assert!(!s.scroll_up(1), "clamped at the top");
        // Back down returns to the tail.
        assert!(s.scroll_down(1000));
        assert!(!s.scrolled_back());
        // New output snaps back to the tail.
        s.scroll_up(5);
        s.push("newest\n");
        assert!(!s.scrolled_back());
        assert!(s.frame(None).contains("newest"));
    }

    /// Dragging over the conversation selects text: the copy reads as the screen does (no
    /// colours, no margin, no trailing spaces), a plain click copies nothing, and new output
    /// drops the selection.
    #[test]
    fn test_mouse_selection_copies_text() {
        let mut s = Screen::new(40, 10);
        s.push("\x1b[1mfirst line\x1b[0m\nsecond line\nthird\n");
        let rows = s.rows(None);
        let row_of = |needle: &str| rows.iter().position(|r| r.contains(needle)).unwrap();
        let (first, third) = (row_of("first"), row_of("third"));
        // From "line" on the first row (column 7: margin + "first ") to "th" on the third.
        s.start_selection(first, 7);
        s.extend_selection(third, 2);
        assert!(s.rows(None)[first].contains("\x1b[7mline"), "highlighted");
        assert_eq!(
            s.finish_selection().as_deref(),
            Some("line\nsecond line\nth")
        );
        // Dragging backwards selects the same way.
        s.start_selection(third, 2);
        s.extend_selection(first, 7);
        assert_eq!(
            s.finish_selection().as_deref(),
            Some("line\nsecond line\nth")
        );
        // A click without a drag copies nothing and clears the highlight.
        s.start_selection(first, 3);
        assert_eq!(s.finish_selection(), None);
        assert!(!s.rows(None)[first].contains("\x1b[7m"));
        // Not on the conversation (the input row): no selection.
        let input = s.input_row() - 1;
        s.start_selection(input, 3);
        s.extend_selection(input, 9);
        assert_eq!(s.finish_selection(), None);
        // New output drops a selection; the notice shows until then.
        s.start_selection(first, 1);
        s.extend_selection(first, 5);
        assert_eq!(s.finish_selection().as_deref(), Some("first"));
        s.set_notice("Copied 5 characters");
        assert!(s.rows(None)[s.hint_row_index().unwrap()].contains("Copied 5 characters"));
        s.push("more\n");
        assert!(
            !s.rows(None)
                .iter()
                .any(|r| r.contains("\x1b[7m") || r.contains("Copied"))
        );
    }

    /// The answer being written shows under the conversation, each update replacing the last,
    /// and goes away when cleared (the finished answer is then pushed as ordinary lines).
    #[test]
    fn test_live_answer_replaces_itself() {
        let mut s = Screen::new(40, 10);
        s.push("earlier\n");
        s.set_live("\u{25cf} grep");
        s.set_live("\u{25cf} grep finds\n  text");
        let rows = s.rows(None).join("\n");
        assert!(
            rows.contains("grep finds") && rows.contains("  text"),
            "{rows}"
        );
        assert_eq!(
            rows.matches("grep").count(),
            1,
            "replaced, not appended: {rows}"
        );
        s.set_live("");
        assert!(!s.rows(None).join("\n").contains("grep"));
        assert!(s.rows(None).join("\n").contains("earlier"));
        // Scrolled back to read: the answer being written brings the view down again.
        for i in 0..20 {
            s.push(&format!("line {i}\n"));
        }
        s.scroll_up(5);
        s.set_live("\u{25cf} grep finds text");
        assert!(!s.scrolled_back());
    }

    #[test]
    fn test_hint_row_shows_indicator_and_scroll_hint() {
        let mut s = Screen::new(40, 8); // content_height = 3
        let hint = |s: &Screen, ind| s.rows(ind)[s.content_height()].clone();
        // Nothing to say: an empty row.
        assert_eq!(hint(&s, None), "");
        // The update indicator sits at the right, one column spare.
        let row = hint(&s, Some("v1.2.3 ⬆"));
        assert!(row.ends_with("v1.2.3 ⬆ /update"), "{row:?}");
        assert_eq!(visible_width(&row), 39);
        // Scrolled back: the "newer below" hint joins it.
        for i in 0..10 {
            s.push(&format!("line {i}\n"));
        }
        s.scroll_up(2);
        let row = hint(&s, Some("v1.2.3 ⬆"));
        assert!(
            row.contains("newer: PgDn/click") && row.contains("/update"),
            "{row:?}"
        );
        // The row a click must land on to jump back is the one showing the notice.
        let at = s.hint_row_index().unwrap();
        assert!(s.rows(None)[at].contains("newer: PgDn/click"));
        s.scroll_to_newest();
        assert!(!s.scrolled_back());
        // No room → nothing rather than a broken row.
        let narrow = Screen::new(10, 8);
        assert_eq!(hint(&narrow, Some("v1.2.3 ⬆")), "");
    }

    #[test]
    fn test_partial_prompt_then_flush() {
        let mut s = Screen::new(40, 10);
        s.push("answer 1\n");
        // A prompt without a newline shows as the last line.
        s.push("Run this? (y/n) ");
        assert!(s.frame(None).contains("Run this? (y/n)"));
        // It is one line, not merged with the next write once finished.
        s.flush_partial();
        s.push("Skipped.\n");
        let rows = s.visual_rows();
        assert!(rows.iter().any(|r| r.contains("Run this? (y/n)")));
        assert!(rows.iter().any(|r| r == "Skipped."));
        assert!(!rows.iter().any(|r| r.contains("Run this? (y/n) Skipped.")));
    }

    #[test]
    fn test_clear_empties_the_conversation() {
        let mut s = Screen::new(40, 10);
        s.push("something\n");
        s.push("partial ");
        s.clear();
        assert_eq!(s.visual_rows().len(), 0);
        assert!(!s.frame(None).contains("something"));
    }

    #[test]
    fn test_resize_reflows_and_clamps() {
        let mut s = Screen::new(40, 8);
        for i in 0..10 {
            s.push(&format!("line {i}\n"));
        }
        s.scroll_up(100);
        s.set_size(40, 20); // taller window shows more → scroll clamps down
        // content_height grew to 16 > 10 lines, so nothing to scroll.
        assert!(!s.scrolled_back());
    }
}
