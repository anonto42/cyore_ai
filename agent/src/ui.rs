// How Cyore looks in a terminal (add-shell-mode): an agent-style transcript, like the coding
// agents Claude Code and Codex.
//
//   ╭──────────────────────────────╮
//   │ ✻ Cyore v0.7.0               │      welcome box (main.rs, interactive only)
//   ╰──────────────────────────────╯
//   > how much disk space is left        what you typed
//   ● df -h  (disk_space, confidence 1.00)   what Cyore proposes
//     Run this? (y/n, ? explains) y
//     ⎿  Filesystem  Size …                  what the command printed
//     ✓ done                                  how it ended
//
// Everything is plain text plus optional ANSI colour, so the same lines work when output is
// piped (no colour, no cursor movement) and every rule stays unit-testable. Only the input box
// (rules above and below `> `) moves the cursor, and only at a terminal.
//
// Responsive: at a terminal, text is wrapped to the window's width (asked again before every
// request, so resizing works). A wrapped line keeps its indentation, so a list item's second line
// starts under its first word, and command output stays inside the `⎿` column.

/// Marks something Cyore says or proposes.
pub const BULLET: &str = "●";
/// Marks a command's output, under the proposal it belongs to.
pub const RESULT: &str = "⎿";

/// ANSI colours (or nothing when colour is off: `NO_COLOR`, or output is not a terminal), and
/// the width to wrap at (0 = never wrap, e.g. when output is piped).
#[derive(Debug, Clone, Copy)]
pub struct Style {
    pub color: bool,
    pub width: usize,
    /// The ANSI colour code for accents (`●` on a proposal, the selected option, the welcome
    /// star). The theme chooses it; `/theme` changes it at runtime. Cyan (36) by default.
    pub accent: u8,
}

/// The default accent colour (cyan).
pub const DEFAULT_ACCENT: u8 = 36;

impl Style {
    fn paint(&self, code: &str, text: &str) -> String {
        if self.color && !text.is_empty() {
            format!("\x1b[{code}m{text}\x1b[0m")
        } else {
            text.to_string()
        }
    }
    pub fn bold(&self, text: &str) -> String {
        self.paint("1", text)
    }
    pub fn dim(&self, text: &str) -> String {
        self.paint("2", text)
    }
    pub fn accent(&self, text: &str) -> String {
        self.paint(&self.accent.to_string(), text)
    }
    pub fn good(&self, text: &str) -> String {
        self.paint("32", text)
    }
    pub fn bad(&self, text: &str) -> String {
        self.paint("31", text)
    }

    /// `● text`, with later lines indented under the first, like an agent's reply. Wrapped at
    /// word boundaries to the width.
    pub fn say(&self, text: &str) -> String {
        let text = wrap_words(text, self.width.saturating_sub(2));
        indent_block(&format!("{} ", self.bold(BULLET)), "  ", &text)
    }

    /// `✗ text` in red: a refusal or an error.
    pub fn error(&self, text: &str) -> String {
        let text = wrap_words(text, self.width.saturating_sub(2));
        let painted: Vec<String> = text.lines().map(|l| self.bad(l)).collect();
        indent_block(&format!("{} ", self.bad("✗")), "  ", &painted.join("\n"))
    }

    /// Colour a command by part so it is scannable: the program bold, its options (`-x`,
    /// `--long`) dim, its values plain. Quoted values stay one token. Returns the command
    /// unchanged when colour is off, so piped and unit-tested output never gains escape codes.
    pub fn highlight_command(&self, command: &str) -> String {
        if !self.color {
            return command.to_string();
        }
        command_tokens(command)
            .into_iter()
            .enumerate()
            .map(|(i, token)| {
                if i == 0 {
                    self.bold(&token)
                } else if token.starts_with('-') {
                    self.dim(&token)
                } else {
                    token
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// `● command  (why)`: what Cyore wants to run. When that does not fit, the command wraps
    /// under itself and the reason goes on its own line, so the command is never cut.
    pub fn proposal(&self, command: &str, why: &str) -> String {
        let why = format!("({why})");
        let one_line = 2 + command.chars().count() + 2 + why.chars().count();
        if self.width == 0 || one_line <= self.width {
            return format!(
                "{} {}  {}",
                self.accent(BULLET),
                self.highlight_command(command),
                self.dim(&why)
            );
        }
        let lines = wrap_chars(command, self.width.saturating_sub(2));
        let mut out = String::new();
        for (i, line) in lines.iter().enumerate() {
            let lead = if i == 0 {
                format!("{} ", self.accent(BULLET))
            } else {
                "  ".to_string()
            };
            out.push_str(&format!("{lead}{}\n", self.bold(line)));
        }
        let why = wrap_words(&why, self.width.saturating_sub(2));
        let why: Vec<String> = why.lines().map(|l| format!("  {}", self.dim(l))).collect();
        out.push_str(&why.join("\n"));
        out
    }

    /// An action as a named tool call, like Claude Code shows them (claude-code-style-ui):
    ///
    /// ```text
    /// ● Shell(df -h)
    ///   Shows how full each disk is · disk_space, confidence 1.00
    /// ```
    ///
    /// A call too long for the line wraps under itself; the details are word-wrapped and dim.
    pub fn tool_call(&self, label: &str, args: &str, details: &str) -> String {
        let call = format!("{label}({args})");
        let lines = wrap_chars(&call, self.width.saturating_sub(2));
        // On one line at a colour terminal, highlight the command inside the parentheses.
        if self.color && lines.len() == 1 {
            let mut out = format!(
                "{} {}({})",
                self.accent(BULLET),
                self.bold(label),
                self.highlight_command(args)
            );
            if !details.is_empty() {
                let details = wrap_words(details, self.width.saturating_sub(2));
                for line in details.lines() {
                    out.push_str(&format!("\n  {}", self.dim(line)));
                }
            }
            return out;
        }
        let mut out = String::new();
        for (i, line) in lines.iter().enumerate() {
            let lead = if i == 0 {
                format!("{} ", self.accent(BULLET))
            } else {
                "  ".to_string()
            };
            out.push_str(&format!("{lead}{}", self.bold(line)));
            if i + 1 < lines.len() {
                out.push('\n');
            }
        }
        if !details.is_empty() {
            let details = wrap_words(details, self.width.saturating_sub(2));
            for line in details.lines() {
                out.push_str(&format!("\n  {}", self.dim(line)));
            }
        }
        out
    }

    /// The permission box (claude-code-style-ui): a rounded box with a title, the body lines
    /// (the command, then what it does), a question and the options, the `selected` one marked
    /// `❯` in the accent colour. `width` is the whole box, borders included.
    pub fn permission_box(
        &self,
        width: usize,
        title: &str,
        body: &[String],
        question: &str,
        options: &[&str],
        selected: usize,
    ) -> Vec<String> {
        let inner = width.saturating_sub(4).max(10);
        let row = |text: &str, painted: String| -> String {
            let pad = inner.saturating_sub(text.chars().count());
            format!(
                "{} {painted}{} {}",
                self.dim("│"),
                " ".repeat(pad),
                self.dim("│")
            )
        };
        let mut lines = vec![self.dim(&format!("╭{}╮", "─".repeat(inner + 2)))];
        lines.push(row(title, self.bold(title)));
        lines.push(row("", String::new()));
        for line in body {
            for piece in wrap_chars(&format!("  {line}"), inner) {
                lines.push(row(&piece, piece.clone()));
            }
        }
        lines.push(row("", String::new()));
        lines.push(row(question, question.to_string()));
        for (i, option) in options.iter().enumerate() {
            let text = format!(
                "{} {}. {option}",
                if i == selected { "❯" } else { " " },
                i + 1
            );
            let painted = if i == selected {
                self.accent(&text)
            } else {
                text.clone()
            };
            lines.push(row(&text, painted));
        }
        lines.push(self.dim(&format!("╰{}╯", "─".repeat(inner + 2))));
        lines
    }

    /// The permission question on one line, for a window too short for the box: `Run <command>?`
    /// then the options, the `selected` one marked `❯` in the accent colour. The frame cuts it to
    /// the screen width, so the options come before the command could push them off.
    pub fn permission_line(&self, command: &str, options: &[&str], selected: usize) -> String {
        let choices: Vec<String> = options
            .iter()
            .enumerate()
            .map(|(i, option)| {
                if i == selected {
                    self.accent(&format!("\u{276f} {}. {option}", i + 1))
                } else {
                    format!("  {}. {option}", i + 1)
                }
            })
            .collect();
        format!(
            "{} {}",
            choices.join(" "),
            self.dim(&format!("· run {command}?"))
        )
    }

    /// A command's output: `  ⎿  ` before the first line, five spaces before the others. Long
    /// lines are cut into pieces that fit, so they stay inside the column.
    pub fn output(&self, text: &str) -> String {
        let first = format!("  {}  ", self.dim(RESULT));
        let text: Vec<String> = text
            .trim_end_matches('\n')
            .lines()
            .flat_map(|line| wrap_chars(line, self.width.saturating_sub(5)))
            .collect();
        indent_block(&first, "     ", &text.join("\n"))
    }

    /// Like `output`, but it does not re-wrap: `text` is already wrapped (and may hold colour),
    /// so the `⎿` column is added without cutting escape codes. Used for rendered Markdown.
    pub fn output_raw(&self, text: &str) -> String {
        let first = format!("  {}  ", self.dim(RESULT));
        indent_block(&first, "     ", text)
    }

    /// One line of output as it arrives while a command runs: the first gets `  ⎿  `, later ones
    /// five spaces, so streamed output lines up exactly like `output`.
    pub fn output_line(&self, line: &str, first: bool) -> String {
        let pieces = wrap_chars(line, self.width.saturating_sub(5));
        pieces
            .iter()
            .enumerate()
            .map(|(i, piece)| {
                if first && i == 0 {
                    format!("  {}  {piece}", self.dim(RESULT))
                } else if piece.is_empty() {
                    String::new()
                } else {
                    format!("     {piece}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// `  ✓ done` or `  ✗ failed: …`: how a command ended.
    pub fn status(&self, ok: bool, text: &str) -> String {
        if ok {
            format!("  {} {}", self.good("✓"), self.dim(text))
        } else {
            format!("  {} {}", self.bad("✗"), self.bad(text))
        }
    }

    /// The welcome box: a title line, then the other lines, inside a rounded border `width` columns wide.
    pub fn banner(&self, title: &str, lines: &[String], width: usize) -> String {
        // As wide as the terminal, like the input box under it (longer lines are cut).
        let inner = width.saturating_sub(4).max(10);
        let fit = |text: &str| -> String {
            let text: String = text.chars().take(inner).collect();
            let pad = inner - text.chars().count();
            format!("{text}{}", " ".repeat(pad))
        };
        let border = |s: &str| self.dim(s);
        let mut out = format!("{}\n", border(&format!("╭{}╮", "─".repeat(inner + 2))));
        let title = fit(&format!("✻ {title}"));
        // Colour the star and name after padding, so escape codes do not count as width.
        let title = title.replacen('✻', &self.accent("✻"), 1);
        out.push_str(&format!("{} {title} {}\n", border("│"), border("│")));
        for line in lines {
            out.push_str(&format!(
                "{} {} {}\n",
                border("│"),
                self.dim(&fit(&format!("  {line}"))),
                border("│")
            ));
        }
        out.push_str(&border(&format!("╰{}╯", "─".repeat(inner + 2))));
        out.push('\n');
        out
    }

    /// The full-screen welcome (claude-style-viewport): no border, a three-row logo (a little
    /// terminal window with a `>_` prompt) on the left, and beside it the bold name with
    /// `version`, then the `info` lines dim. `hint` follows after a blank line. Starts and ends
    /// with a blank line so it sits apart from the top edge and the first request.
    pub fn header(&self, version: &str, info: &[String], hint: &str) -> String {
        const LOGO: [&str; 3] = [
            "\u{2597}\u{2584}\u{2584}\u{2584}\u{2596}",
            "\u{2590}>_ \u{258c}",
            "\u{259d}\u{2580}\u{2580}\u{2580}\u{2598}",
        ];
        let mut text = vec![format!("{} {}", self.bold("Cyore"), self.dim(version))];
        text.extend(info.iter().map(|line| self.dim(line)));
        let mut out = String::from("\n");
        for (i, line) in text.iter().enumerate() {
            // Rows past the logo line up with the text column (logo 5 wide + 3 spaces).
            let logo = LOGO
                .get(i)
                .map_or_else(|| " ".repeat(5), |row| self.accent(row));
            out.push_str(&format!("{logo}   {line}\n"));
        }
        // A short header still shows the whole logo.
        for row in LOGO.iter().skip(text.len()) {
            out.push_str(&format!("{}\n", self.accent(row)));
        }
        out.push_str(&format!("\n{}\n", self.dim(hint)));
        out
    }

    /// A dim horizontal line across the terminal.
    pub fn rule(&self, width: usize) -> String {
        self.dim(&"─".repeat(width))
    }

    /// Render light Markdown (a research report) at a colour terminal: `#`/`##`/`###` headings
    /// bold, `- `/`* ` bullets as `• `, and inline `**bold**` and `` `code` ``. Each source line
    /// is word-wrapped to `inner` columns, so it lines up inside the `⎿` output column, and words
    /// are painted one by one so colour never breaks across a wrap. Returns the text with its
    /// markers unchanged when colour is off, so piped output stays raw and testable.
    pub fn markdown(&self, text: &str, inner: usize) -> String {
        if !self.color {
            return text.to_string();
        }
        let width = if inner == 0 { usize::MAX } else { inner };
        let mut out: Vec<String> = Vec::new();
        for line in text.trim_end_matches('\n').split('\n') {
            let trimmed = line.trim_start();
            if trimmed.is_empty() {
                out.push(String::new());
            } else if let Some(level) = heading_level(trimmed) {
                // A heading: bold the whole line (its words carry the Bold mark).
                let words = mark_words(trimmed[level..].trim_start(), Mark::Bold);
                out.extend(self.wrap_marked(&words, width, "", ""));
            } else if let Some(rest) = trimmed
                .strip_prefix("- ")
                .or_else(|| trimmed.strip_prefix("* "))
            {
                out.extend(self.wrap_marked(&inline_words(rest), width, "• ", "  "));
            } else {
                out.extend(self.wrap_marked(&inline_words(trimmed), width, "", ""));
            }
        }
        out.join("\n")
    }

    /// Greedily word-wrap marked words to `width`, painting each word by its mark. The first line
    /// gets `lead`, later lines `hang`, so a bullet's continuation lines up under its text.
    fn wrap_marked(
        &self,
        words: &[(Mark, String)],
        width: usize,
        lead: &str,
        hang: &str,
    ) -> Vec<String> {
        let paint = |mark: Mark, word: &str| match mark {
            Mark::Plain => word.to_string(),
            Mark::Bold => self.bold(word),
            Mark::Code => self.accent(word),
        };
        let mut lines = Vec::new();
        let mut current = lead.to_string();
        let mut col = lead.chars().count();
        for (mark, word) in words {
            let wlen = word.chars().count();
            if col > hang.len() && col + 1 + wlen > width {
                lines.push(current);
                current = hang.to_string();
                col = hang.chars().count();
            }
            if col > lead.len().min(hang.len()) && !current.is_empty() && !current.ends_with(' ') {
                current.push(' ');
                col += 1;
            }
            current.push_str(&paint(*mark, word));
            col += wlen;
        }
        if !current.is_empty() || lines.is_empty() {
            lines.push(current);
        }
        lines
    }
}

/// How a word is painted when rendering Markdown.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Mark {
    Plain,
    Bold,
    Code,
}

/// The heading level of a line (`##` → 2), or `None` if it is not a heading.
fn heading_level(line: &str) -> Option<usize> {
    let hashes = line.chars().take_while(|&c| c == '#').count();
    ((1..=6).contains(&hashes) && line[hashes..].starts_with(' ')).then_some(hashes)
}

/// Every word of `text` with one mark.
fn mark_words(text: &str, mark: Mark) -> Vec<(Mark, String)> {
    text.split_whitespace()
        .map(|w| (mark, w.to_string()))
        .collect()
}

/// Split `text` into marked words, reading inline `**bold**` and `` `code` ``.
fn inline_words(text: &str) -> Vec<(Mark, String)> {
    let mut words = Vec::new();
    for (mark, span) in inline_spans(text) {
        for word in span.split_whitespace() {
            words.push((mark, word.to_string()));
        }
    }
    words
}

/// Split `text` into spans by `**bold**` and `` `code` `` markers (markers removed).
fn inline_spans(text: &str) -> Vec<(Mark, String)> {
    let mut spans = Vec::new();
    let mut rest = text;
    let mut plain = String::new();
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix("**")
            && let Some(end) = after.find("**")
        {
            if !plain.is_empty() {
                spans.push((Mark::Plain, std::mem::take(&mut plain)));
            }
            spans.push((Mark::Bold, after[..end].to_string()));
            rest = &after[end + 2..];
            continue;
        }
        if let Some(after) = rest.strip_prefix('`')
            && let Some(end) = after.find('`')
        {
            if !plain.is_empty() {
                spans.push((Mark::Plain, std::mem::take(&mut plain)));
            }
            spans.push((Mark::Code, after[..end].to_string()));
            rest = &after[end + 1..];
            continue;
        }
        let mut chars = rest.chars();
        if let Some(c) = chars.next() {
            plain.push(c);
            rest = chars.as_str();
        }
    }
    if !plain.is_empty() {
        spans.push((Mark::Plain, plain));
    }
    spans
}

/// Split a command into tokens on spaces, keeping a quoted value (`"Project X"`) as one token,
/// so highlighting colours it as a single value rather than two words.
fn command_tokens(command: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    for c in command.chars() {
        match quote {
            Some(q) => {
                current.push(c);
                if c == q {
                    quote = None;
                }
            }
            None if c == '"' || c == '\'' => {
                current.push(c);
                quote = Some(c);
            }
            None if c == ' ' => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
            }
            None => current.push(c),
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

/// Put `first` before the first line of `text` and `rest` before every other line.
fn indent_block(first: &str, rest: &str, text: &str) -> String {
    text.trim_end_matches('\n')
        .lines()
        .enumerate()
        .map(|(i, line)| {
            if i == 0 {
                format!("{first}{line}")
            } else if line.is_empty() {
                String::new()
            } else {
                format!("{rest}{line}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Word-wrap `text` to `width` columns (0 = leave it alone). Each line keeps its leading spaces,
/// and a list item (`- …`) continues under its first word. A word longer than the line is cut.
pub fn wrap_words(text: &str, width: usize) -> String {
    if width == 0 {
        return text.to_string();
    }
    let mut out: Vec<String> = Vec::new();
    for line in text.trim_end_matches('\n').split('\n') {
        let lead = line.len() - line.trim_start().len();
        let marker = if line.trim_start().starts_with("- ") {
            2
        } else {
            0
        };
        let hang = " ".repeat((lead + marker).min(width / 2));
        if line.chars().count() <= width {
            out.push(line.to_string());
            continue;
        }
        let mut current = line[..lead].to_string();
        for word in line.split_whitespace() {
            let used = current.chars().count();
            let fresh = current.trim().is_empty();
            if !fresh && used + 1 + word.chars().count() > width {
                out.push(current);
                current = hang.clone();
            }
            if !current.trim().is_empty() {
                current.push(' ');
            }
            // A word that cannot fit on any line is cut into pieces.
            let room = width.saturating_sub(current.chars().count()).max(1);
            let mut pieces = wrap_chars(word, room).into_iter();
            current.push_str(&pieces.next().unwrap_or_default());
            for piece in pieces {
                out.push(current);
                current = format!("{hang}{piece}");
            }
        }
        out.push(current);
    }
    out.join("\n")
}

/// Cut one line into pieces of at most `width` characters (0 = one piece). An empty line stays
/// one empty piece, so blank lines in command output are kept.
pub fn wrap_chars(line: &str, width: usize) -> Vec<String> {
    let chars: Vec<char> = line.chars().collect();
    if width == 0 || chars.len() <= width {
        return vec![line.to_string()];
    }
    chars.chunks(width).map(|c| c.iter().collect()).collect()
}

/// The terminal's width in columns: asked from the terminal itself on Unix, otherwise from
/// `$COLUMNS`, otherwise 80. At least 20 so the boxes always have room; no upper limit, so the
/// boxes and rules span even a very wide window.
pub fn terminal_width() -> usize {
    os_width()
        .or_else(|| std::env::var("COLUMNS").ok()?.parse().ok())
        .unwrap_or(80)
        .max(20)
}

/// The terminal's height in rows (for the full-screen viewport, add-fullscreen-viewport): asked
/// from the terminal on Unix, otherwise `$LINES`, otherwise 24. The real height, however small: the
/// frame fits itself to it (screen.rs drops rows from the top, keeping the input).
pub fn terminal_height() -> usize {
    os_size()
        .map(|(_, rows)| rows)
        .or_else(|| std::env::var("LINES").ok()?.parse().ok())
        .unwrap_or(24)
        .max(1)
}

#[cfg(unix)]
fn os_width() -> Option<usize> {
    os_size().map(|(cols, _)| cols)
}

/// The terminal's (columns, rows) from the driver, both non-zero, or `None`.
#[cfg(unix)]
fn os_size() -> Option<(usize, usize)> {
    // TIOCGWINSZ asks the terminal driver for the window size. `ws` is a plain struct that the
    // call fills in; it is only read when the call reports success.
    let mut ws = libc::winsize {
        ws_row: 0,
        ws_col: 0,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    // SAFETY: STDOUT_FILENO is a valid descriptor number for the whole process, and `ws` is a
    // properly sized, writable winsize, which is exactly what TIOCGWINSZ expects.
    let ok = unsafe { libc::ioctl(libc::STDOUT_FILENO, libc::TIOCGWINSZ, &mut ws) } == 0;
    (ok && ws.ws_col > 0 && ws.ws_row > 0).then_some((ws.ws_col as usize, ws.ws_row as usize))
}

#[cfg(not(unix))]
fn os_width() -> Option<usize> {
    None
}

#[cfg(not(unix))]
fn os_size() -> Option<(usize, usize)> {
    None
}

/// How many terminal rows `> ` plus `text` takes when it wraps at `width` columns.
pub fn input_rows(text: &str, width: usize) -> usize {
    (2 + text.chars().count()).div_ceil(width.max(1)).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAIN: Style = Style {
        color: false,
        width: 0,
        accent: DEFAULT_ACCENT,
    };
    const NARROW: Style = Style {
        color: false,
        width: 20,
        accent: DEFAULT_ACCENT,
    };

    #[test]
    fn test_say_indents_later_lines() {
        assert_eq!(PLAIN.say("one\ntwo\n"), "● one\n  two");
        assert_eq!(PLAIN.error("no"), "✗ no");
    }

    #[test]
    fn test_output_and_status() {
        assert_eq!(PLAIN.output("a\nb\n"), "  ⎿  a\n     b");
        assert_eq!(PLAIN.status(true, "done"), "  ✓ done");
        assert_eq!(PLAIN.status(false, "failed"), "  ✗ failed");
        assert_eq!(
            PLAIN.proposal("df -h", "disk_space, confidence 1.00"),
            "● df -h  (disk_space, confidence 1.00)"
        );
    }

    #[test]
    fn test_banner_fits_its_lines() {
        let b = PLAIN.banner("Cyore", &["cwd: ~/x".to_string()], 80);
        let lines: Vec<&str> = b.lines().collect();
        assert_eq!(lines.len(), 4);
        assert!(lines[1].starts_with("│ ✻ Cyore"));
        // Every line has the same width, so the right border lines up.
        let widths: Vec<usize> = lines.iter().map(|l| l.chars().count()).collect();
        assert!(widths.iter().all(|&w| w == widths[0]), "{b}");
    }

    #[test]
    fn test_header_has_logo_and_info() {
        let h = PLAIN.header("v1.2.3", &["transformer".into(), "~/x".into()], "/help");
        let lines: Vec<&str> = h.lines().collect();
        assert_eq!(lines[0], "", "a blank line above");
        assert!(lines[1].ends_with("   Cyore v1.2.3"), "{h:?}");
        assert!(lines[2].contains(">_") && lines[2].ends_with("   transformer"));
        assert!(lines[3].ends_with("   ~/x"));
        assert_eq!(lines[5], "/help");
        // No border.
        assert!(!h.contains('│') && !h.contains('╭'));
        // A fourth info line lines up under the others.
        let h = PLAIN.header("v1", &["a".into(), "b".into(), "dry run".into()], "x");
        assert!(h.lines().any(|l| l == "        dry run"), "{h:?}");
    }

    #[test]
    fn test_colour_only_when_asked() {
        assert!(!PLAIN.proposal("ls", "x").contains('\x1b'));
        let colour = Style {
            color: true,
            width: 0,
            accent: DEFAULT_ACCENT,
        };
        assert!(colour.proposal("ls", "x").contains('\x1b'));
    }

    #[test]
    fn test_wrapping_keeps_indentation() {
        // Words move to the next line, under the first word of a list item.
        assert_eq!(
            wrap_words("  - one two three four five", 14),
            "  - one two\n    three four\n    five"
        );
        // A word longer than the line is cut.
        assert_eq!(wrap_words("abcdefghij", 4), "abcd\nefgh\nij");
        assert_eq!(wrap_words("short", 0), "short");
        // `say` wraps inside its bullet; every line fits.
        let said = NARROW.say("the quick brown fox jumps over the lazy dog");
        assert!(said.lines().all(|l| l.chars().count() <= 20), "{said}");
        assert!(said.starts_with("● the quick brown"), "{said}");
        // Output is cut inside the ⎿ column.
        let out = NARROW.output(&"x".repeat(30));
        assert_eq!(
            out,
            format!("  ⎿  {}\n     {}", "x".repeat(15), "x".repeat(15))
        );
        // A long command wraps and its reason goes on its own line.
        let p = NARROW.proposal("lightpanda fetch --obey-robots", "web page");
        assert!(p.lines().all(|l| l.chars().count() <= 20), "{p}");
        assert!(p.ends_with("  (web page)"), "{p}");
        // Blank lines in output are kept.
        assert_eq!(PLAIN.output("a\n\nb"), "  ⎿  a\n\n     b");
    }

    #[test]
    fn test_output_line_matches_output() {
        // Streaming line by line looks the same as showing the whole output at once.
        let whole = PLAIN.output("a\n\nb");
        let streamed = [
            PLAIN.output_line("a", true),
            PLAIN.output_line("", false),
            PLAIN.output_line("b", false),
        ]
        .join("\n");
        assert_eq!(streamed, whole);
    }

    #[test]
    fn test_permission_box() {
        let lines = PLAIN.permission_box(
            30,
            "Shell command",
            &["df -h".to_string()],
            "Do you want to run it?",
            &["Yes", "Explain it first", "No"],
            0,
        );
        assert_eq!(lines[0], format!("╭{}╮", "─".repeat(28)));
        assert!(lines.iter().any(|l| l.contains("│ ❯ 1. Yes")), "{lines:?}");
        assert!(lines.iter().any(|l| l.contains("│   3. No")), "{lines:?}");
        // Every line has the same width, so the right border lines up.
        assert!(lines.iter().all(|l| l.chars().count() == 30), "{lines:?}");
    }

    #[test]
    fn test_permission_line() {
        let line = PLAIN.permission_line("df -h", &["Yes", "Explain it first", "No"], 2);
        assert_eq!(line, "  1. Yes   2. Explain it first ❯ 3. No · run df -h?");
    }

    #[test]
    fn test_tool_call() {
        assert_eq!(
            PLAIN.tool_call("Shell", "df -h", "Shows how full each disk is"),
            "● Shell(df -h)\n  Shows how full each disk is"
        );
        assert_eq!(PLAIN.tool_call("Shell", "pwd", ""), "● Shell(pwd)");
        let long = NARROW.tool_call(
            "Web",
            "https://en.wikipedia.org/x",
            "search Wikipedia for rust",
        );
        assert!(long.lines().all(|l| l.chars().count() <= 20), "{long}");
    }

    #[test]
    fn test_command_tokens_keep_quotes() {
        assert_eq!(
            command_tokens("du -sh \"Project X\""),
            ["du", "-sh", "\"Project X\""]
        );
        assert_eq!(command_tokens("ls -la src"), ["ls", "-la", "src"]);
    }

    #[test]
    fn test_highlight_command() {
        // Plain: unchanged, no escape codes.
        assert_eq!(PLAIN.highlight_command("ls -la src"), "ls -la src");
        let colour = Style {
            color: true,
            width: 0,
            accent: DEFAULT_ACCENT,
        };
        let h = colour.highlight_command("ls -la src");
        // The program is bold, the option is dim; both carry escape codes, the value does not.
        assert!(h.contains("\x1b[1mls\x1b[0m"), "{h}");
        assert!(h.contains("\x1b[2m-la\x1b[0m"), "{h}");
        assert!(h.ends_with("src"), "{h}");
        // A quoted value stays one token (not split in half).
        let q = colour.highlight_command("du -sh \"Project X\"");
        assert!(q.ends_with("\"Project X\""), "{q}");
    }

    #[test]
    fn test_proposal_and_tool_call_stay_plain_without_colour() {
        // The exact plain forms (the contract other tests and pipes rely on) are unchanged.
        assert_eq!(
            PLAIN.proposal("ls -la src", "list_files"),
            "● ls -la src  (list_files)"
        );
        assert_eq!(
            PLAIN.tool_call("Shell", "ls -la src", "lists"),
            "● Shell(ls -la src)\n  lists"
        );
    }

    #[test]
    fn test_markdown_plain_is_unchanged() {
        // Colour off: the raw Markdown is returned untouched (pipes stay raw).
        let src = "# Rust\n\n- **fast** and `safe`\n";
        assert_eq!(PLAIN.markdown(src, 40), src);
    }

    #[test]
    fn test_markdown_renders_with_colour() {
        let style = Style {
            color: true,
            width: 0,
            accent: DEFAULT_ACCENT,
        };
        let out = style.markdown("## Overview\n- a **bold** word and `code`", 0);
        // The heading keeps its words but drops the `##`, and is bold.
        assert!(out.contains("Overview"), "{out}");
        assert!(!out.contains("##"), "{out}");
        // The bullet becomes `• `, and the markers are gone.
        assert!(out.contains("• "), "{out}");
        assert!(!out.contains("**") && !out.contains('`'), "{out}");
        // The emphasised words carry colour codes.
        assert!(out.contains("\x1b[1mbold\x1b[0m"), "{out}");
        assert!(
            out.contains(&format!("\x1b[{DEFAULT_ACCENT}mcode\x1b[0m")),
            "{out}"
        );
    }

    #[test]
    fn test_markdown_wraps_without_breaking_colour() {
        let style = Style {
            color: true,
            width: 20,
            accent: DEFAULT_ACCENT,
        };
        let out = style.markdown("one two **three four** five six seven eight", 20);
        // Every line fits once the colour codes are stripped.
        for line in out.lines() {
            let visible = strip_ansi(line);
            assert!(
                visible.chars().count() <= 20,
                "{line:?} ({})",
                visible.chars().count()
            );
        }
        // No escape code is split across a line break.
        assert!(
            !out.contains("\x1b[1m\n") && !out.lines().any(|l| l.ends_with('\x1b')),
            "{out}"
        );
    }

    fn strip_ansi(s: &str) -> String {
        let mut out = String::new();
        let mut chars = s.chars();
        while let Some(c) = chars.next() {
            if c == '\x1b' {
                for c in chars.by_ref() {
                    if c == 'm' {
                        break;
                    }
                }
            } else {
                out.push(c);
            }
        }
        out
    }

    #[test]
    fn test_input_rows() {
        assert_eq!(input_rows("", 80), 1);
        assert_eq!(input_rows(&"x".repeat(78), 80), 1);
        assert_eq!(input_rows(&"x".repeat(79), 80), 2);
    }
}
