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
// The chrome is four rows: the top border (with the `cyore` title), a separator, the input row and
// the bottom border. Everything between the top border and the separator is the content region.

/// Rows of chrome around the content: top border, separator, input row, bottom border.
pub const CHROME_ROWS: usize = 4;

/// The frame's box-drawing pieces (rounded, matching the welcome box).
const TL: char = '╭';
const TR: char = '╮';
const BL: char = '╰';
const BR: char = '╯';
const H: char = '─';
const V: char = '│';
const ML: char = '├';
const MR: char = '┤';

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

/// Split `s` into pieces no wider than `width` visible columns, carrying ANSI escape sequences
/// through (they are copied but do not count toward the width). A single very wide `char` past an
/// empty line is still emitted so nothing is lost. Used only as a safety net: the agent's output is
/// already word-wrapped to the inner width, so most lines pass through whole.
pub fn wrap_visible(s: &str, width: usize) -> Vec<String> {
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

/// Pad `s` with spaces to exactly `width` visible columns (truncating is the caller's job via
/// `wrap_visible`). ANSI codes are preserved.
fn pad_to(s: &str, width: usize) -> String {
    let w = visible_width(s);
    if w >= width {
        s.to_string()
    } else {
        format!("{s}{}", " ".repeat(width - w))
    }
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
}

impl Screen {
    pub fn new(width: usize, height: usize) -> Self {
        Screen {
            lines: Vec::new(),
            partial: String::new(),
            scroll: 0,
            width,
            height,
        }
    }

    /// The text width inside the borders (`│ ` + text + ` │`).
    pub fn inner_width(width: usize) -> usize {
        width.saturating_sub(4).max(1)
    }

    /// How many content rows fit between the top border and the separator.
    pub fn content_height(height: usize) -> usize {
        height.saturating_sub(CHROME_ROWS).max(1)
    }

    /// Append freshly produced output (which may contain several `\n`-separated lines, and may end
    /// mid-line). Each newline finishes a line; anything after the last newline waits in `partial`
    /// so a flushed prompt shows before its answer. Appending always returns the view to the newest
    /// line.
    pub fn push(&mut self, text: &str) {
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
        Self::content_height(self.height).saturating_sub(1).max(1)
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
        rows
    }

    fn max_scroll(&self) -> usize {
        let total = self.visual_rows().len();
        total.saturating_sub(Self::content_height(self.height))
    }

    fn clamp_scroll(&mut self) {
        self.scroll = self.scroll.min(self.max_scroll());
    }

    /// Scroll up (toward older lines) by `n` rows; returns whether the view moved.
    pub fn scroll_up(&mut self, n: usize) -> bool {
        let before = self.scroll;
        self.scroll = (self.scroll + n).min(self.max_scroll());
        self.scroll != before
    }

    /// Scroll down (toward newer lines) by `n` rows; returns whether the view moved.
    pub fn scroll_down(&mut self, n: usize) -> bool {
        let before = self.scroll;
        self.scroll = self.scroll.saturating_sub(n);
        self.scroll != before
    }

    /// True when the view is not at the newest line (so a "more below" hint is worth showing).
    pub fn scrolled_back(&self) -> bool {
        self.scroll > 0
    }

    /// Build the whole frame as one string that redraws the screen from the home position: the top
    /// border with the title, the content window, the separator, the input row (with the optional
    /// update `indicator` at its right), and the bottom border. `input` is the already-rendered
    /// input text (e.g. `› show me the files`); the caller positions the cursor afterwards. Each row
    /// ends with `\x1b[K` (erase to end of line) so leftovers from a taller previous frame are
    /// cleared without a full-screen wipe (less flicker).
    pub fn frame(&self, input: &str, indicator: Option<&str>) -> String {
        let inner = Self::inner_width(self.width);
        let content_h = Self::content_height(self.height);
        let rows = self.visual_rows();
        // The window of content rows currently visible.
        let end = rows.len().saturating_sub(self.scroll);
        let start = end.saturating_sub(content_h);
        let window = &rows[start..end];

        let mut out = String::from("\x1b[H"); // cursor home
        // Top border: ╭─ cyore ─────╮
        let title = " cyore ";
        // The region between the two corners is `inner + 2` wide; it holds one leading `─`, the
        // title, then dashes.
        let dashes = (inner + 1).saturating_sub(visible_width(title));
        out.push_str(&format!(
            "{TL}{H}{title}{}{TR}\x1b[K\n",
            H.to_string().repeat(dashes)
        ));
        // Content rows, padded; blanks fill a short conversation so the box keeps its height.
        for i in 0..content_h {
            let line = window.get(i).map(String::as_str).unwrap_or("");
            out.push_str(&format!("{V} {} {V}\x1b[K\n", pad_to(line, inner)));
        }
        // Separator.
        out.push_str(&format!(
            "{ML}{}{MR}\x1b[K\n",
            H.to_string().repeat(inner + 2)
        ));
        // Input row: `│ › … [indicator] │`. The indicator sits at the right, inside the border.
        out.push_str(&format!(
            "{V} {} {V}\x1b[K\n",
            self.input_cell(input, indicator, inner)
        ));
        // Bottom border.
        out.push_str(&format!(
            "{BL}{}{BR}\x1b[K",
            H.to_string().repeat(inner + 2)
        ));
        out
    }

    /// The text between the input row's borders: the input on the left, the indicator (if any) at
    /// the right, padded to the inner width. If they would collide, the indicator is dropped.
    fn input_cell(&self, input: &str, indicator: Option<&str>, inner: usize) -> String {
        match indicator {
            Some(ind) if visible_width(input) + 1 + visible_width(ind) <= inner => {
                let gap = inner - visible_width(input) - visible_width(ind);
                format!("{input}{}{ind}", " ".repeat(gap))
            }
            _ => pad_to(input, inner),
        }
    }

    /// The screen column (1-based) where the cursor sits after `frame` is written, given the input
    /// text's visible width. The input row is `│ ` (2 cols) then the text.
    pub fn input_cursor_col(input_visible: usize) -> usize {
        3 + input_visible
    }

    /// The screen row (1-based) of the input line: top border + content + separator, then here.
    pub fn input_row(height: usize) -> usize {
        1 + Self::content_height(height) + 1 + 1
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
    fn test_frame_layout_is_rectangular() {
        let mut s = Screen::new(30, 10);
        s.push("one\ntwo\nthree\n");
        let frame = s.frame("› go", None);
        let lines: Vec<&str> = frame.trim_start_matches("\x1b[H").split('\n').collect();
        // Chrome + content rows = height.
        assert_eq!(lines.len(), 10, "{frame:?}");
        // Top and bottom borders.
        assert!(lines[0].starts_with("╭─ cyore ─"));
        assert!(lines.last().unwrap().starts_with("╰"));
        // Every visible row (ANSI stripped, minus the erase code) is the same width.
        let widths: Vec<usize> = lines
            .iter()
            .map(|l| visible_width(&l.replace("\x1b[K", "")))
            .collect();
        assert!(widths.iter().all(|&w| w == 30), "{widths:?}");
    }

    #[test]
    fn test_push_and_tail_follow() {
        let mut s = Screen::new(40, 8); // content_height = 4
        for i in 0..10 {
            s.push(&format!("line {i}\n"));
        }
        // Following the tail: newest line is visible.
        assert!(s.frame("", None).contains("line 9"));
        assert!(!s.frame("", None).contains("line 0"));
    }

    #[test]
    fn test_scroll_up_down_and_clamp() {
        let mut s = Screen::new(40, 8); // content_height = 4
        for i in 0..10 {
            s.push(&format!("line {i}\n"));
        }
        assert!(s.scroll_up(3));
        assert!(s.scrolled_back());
        assert!(s.frame("", None).contains("line 3")); // scrolled into older lines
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
        assert!(s.frame("", None).contains("newest"));
    }

    #[test]
    fn test_indicator_placed_right_or_dropped() {
        let s = Screen::new(40, 8);
        let inner = Screen::inner_width(40); // 36
        let cell = s.input_cell("› hi", Some("v1.2.3 ⬆"), inner);
        assert_eq!(visible_width(&cell), inner);
        assert!(cell.starts_with("› hi"));
        assert!(cell.ends_with("v1.2.3 ⬆"));
        // No room → indicator dropped, input still padded to width.
        let long = "›".to_string() + &"x".repeat(40);
        let cell = s.input_cell(&long, Some("v1 ⬆"), inner);
        assert!(!cell.contains("v1 ⬆"));
    }

    #[test]
    fn test_partial_prompt_then_flush() {
        let mut s = Screen::new(40, 10);
        s.push("answer 1\n");
        // A prompt without a newline shows as the last line.
        s.push("Run this? (y/n) ");
        assert!(s.frame("", None).contains("Run this? (y/n)"));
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
        assert!(!s.frame("", None).contains("something"));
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
