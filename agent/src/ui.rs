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
}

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
        self.paint("36", text)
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

    /// `● command  (why)`: what Cyore wants to run. When that does not fit, the command wraps
    /// under itself and the reason goes on its own line, so the command is never cut.
    pub fn proposal(&self, command: &str, why: &str) -> String {
        let why = format!("({why})");
        let one_line = 2 + command.chars().count() + 2 + why.chars().count();
        if self.width == 0 || one_line <= self.width {
            return format!(
                "{} {}  {}",
                self.accent(BULLET),
                self.bold(command),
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

    /// The welcome box: a title line, then the other lines, inside a rounded border sized to fit.
    pub fn banner(&self, title: &str, lines: &[String], max_width: usize) -> String {
        let inner = std::iter::once(title.chars().count() + 2)
            .chain(lines.iter().map(|l| l.chars().count() + 2))
            .max()
            .unwrap_or(0)
            .min(max_width.saturating_sub(4).max(10));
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

    /// A dim horizontal line across the terminal.
    pub fn rule(&self, width: usize) -> String {
        self.dim(&"─".repeat(width))
    }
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
/// `$COLUMNS`, otherwise 80. Kept between 20 and 200 so the rules always look sensible.
pub fn terminal_width() -> usize {
    os_width()
        .or_else(|| std::env::var("COLUMNS").ok()?.parse().ok())
        .unwrap_or(80)
        .clamp(20, 200)
}

#[cfg(unix)]
fn os_width() -> Option<usize> {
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
    (ok && ws.ws_col > 0).then_some(ws.ws_col as usize)
}

#[cfg(not(unix))]
fn os_width() -> Option<usize> {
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
    };
    const NARROW: Style = Style {
        color: false,
        width: 20,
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
    fn test_colour_only_when_asked() {
        assert!(!PLAIN.proposal("ls", "x").contains('\x1b'));
        let colour = Style {
            color: true,
            width: 0,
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
    fn test_input_rows() {
        assert_eq!(input_rows("", 80), 1);
        assert_eq!(input_rows(&"x".repeat(78), 80), 1);
        assert_eq!(input_rows(&"x".repeat(79), 80), 2);
    }
}
