// Learning a tool from its own manual (add-self-learning): `learn tmux` reads `man -P cat tmux`
// and finds the tool's subcommands, so Cyore can offer them as learned forms instead of asking
// the owner to teach each one by hand.
//
// This module only reads text: it never runs anything. The agent runs `man` (shown, needs y),
// hands the text here, shows what was found, and saves the forms only after a second y. Every
// form is then a fixed command (`tmux list-sessions`) that runs only after its own y.
//
// Manual pages rendered as plain text put each entry at the same indent (7 spaces) with its
// description indented further below it. Two entry shapes are recognised:
//   - a subcommand with its options:   `list-sessions [-F format] [-f filter]`   (tmux, …)
//   - a separate page per subcommand:  `git-add(1)`                              (git, docker …)
// Prose lines at that indent are not entries: their first word is followed by more prose.

/// One subcommand found in a manual.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    /// The subcommand, as typed after the tool: `list-sessions`.
    pub sub: String,
    /// Its short name, if the manual gives one: `ls`.
    pub alias: Option<String>,
    /// The first sentence of its description.
    pub summary: String,
}

/// What a manual offers: the subcommands to learn, and the ones left out on purpose.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Learned {
    pub forms: Vec<Found>,
    /// Subcommands not offered because they end, delete or change things, or run other code
    /// (`RISKY`). The owner can still teach them by hand.
    pub skipped: Vec<String>,
}

/// At most this many forms are offered from one manual, so a huge manual stays reviewable.
pub const MAX_FORMS: usize = 80;

/// Words that make a subcommand risky to offer: it ends or deletes something (kill, delete …),
/// changes the system (install, update …), or runs other code or input (run, shell, source,
/// send …). Matched against the parts of the name between hyphens.
const RISKY: &[&str] = &[
    "kill",
    "delete",
    "del",
    "remove",
    "rm",
    "destroy",
    "purge",
    "wipe",
    "erase",
    "format",
    "shutdown",
    "reboot",
    "halt",
    "poweroff",
    "reset",
    "run",
    "exec",
    "shell",
    "source",
    "pipe",
    "send",
    "respawn",
    "eval",
    "load",
    "import",
    "install",
    "uninstall",
    "upgrade",
    "update",
    "push",
    "prune",
    "clean",
    "clear",
    "drop",
    "lock",
    "unlink",
    "set",
    "bind",
    "unbind",
    "rename",
    "move",
    "mv",
    "swap",
    "break",
    "join",
    "resize",
    "suspend",
    "detach",
    "stop",
    "restart",
    "disable",
    "enable",
    "mask",
    "edit",
    "write",
    "commit",
    "revert",
    "rebase",
    "merge",
];

/// The indent of entries in a manual rendered by `man` for a terminal.
const ENTRY_INDENT: usize = 7;

/// Read `manual` (the text of `man -P cat <tool>`) and find `tool`'s subcommands.
pub fn learn_from(tool: &str, manual: &str) -> Learned {
    // `man` breaks long words with a hyphen (U+2010) at the end of a line; the soft hyphen too.
    let text = manual.replace(['\u{00ad}'], "");
    let lines: Vec<&str> = text.lines().collect();
    let mut learned = Learned::default();
    let mut seen = std::collections::BTreeSet::new();
    for (i, line) in lines.iter().enumerate() {
        let Some(sub) = entry(tool, line) else {
            continue;
        };
        // An entry is followed by its description, indented further.
        let rest: Vec<&str> = lines[i + 1..]
            .iter()
            .copied()
            .take_while(|l| l.trim().is_empty() || indent(l) > ENTRY_INDENT)
            .collect();
        let alias = rest.iter().find_map(|l| alias_of(l));
        // A bare name with neither flags nor an alias is a key, layout or option name inside a
        // command's description (tmux's copy-mode `copy-line`, the layout `even-horizontal`),
        // unless it is a page of its own (`git-add(1)`).
        let page = line.trim_end().ends_with(')');
        if !page && !has_flags(line) && alias.is_none() {
            continue;
        }
        let summary = summary_of(&rest, depth(line));
        if summary.is_empty() || !seen.insert(sub.clone()) {
            continue;
        }
        if is_risky(&sub) {
            learned.skipped.push(sub);
        } else if learned.forms.len() < MAX_FORMS {
            learned.forms.push(Found {
                sub,
                alias,
                summary,
            });
        }
    }
    learned
}

/// The phrase a learned form is asked with: the tool and the subcommand's words,
/// `tmux list sessions`.
pub fn phrase(tool: &str, found: &Found) -> String {
    format!("{tool} {}", found.sub.replace('-', " "))
}

/// The command a learned form runs: `tmux list-sessions`.
pub fn command(tool: &str, found: &Found) -> String {
    format!("{tool} {}", found.sub)
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// The subcommand an entry line names, if `line` is an entry.
fn entry(tool: &str, line: &str) -> Option<String> {
    if indent(line) != ENTRY_INDENT {
        return None;
    }
    let body = line.trim();
    let (first, rest) = body.split_once(char::is_whitespace).unwrap_or((body, ""));
    let rest = rest.trim_start();
    // `git-add(1)`: a page of its own, named after the tool.
    if let Some(name) = first
        .strip_suffix(')')
        .and_then(|f| f.rsplit_once('('))
        .map(|(name, _)| name)
    {
        let sub = name.strip_prefix(tool)?.strip_prefix('-')?;
        return (rest.is_empty() && is_name(sub)).then(|| sub.to_string());
    }
    // `list-sessions [-F format]`, `start-server`: a name, then nothing or its flags. A word
    // followed by `[on | off]` is an option's value, and one followed by prose is a sentence.
    let flags_follow = rest.starts_with("[-") || rest.starts_with('-');
    let ok = is_name(first) && first != tool && (flags_follow || rest.is_empty());
    ok.then(|| first.to_string())
}

/// Whether an entry line has flags after its name (`[-F format]`, `-a`).
fn has_flags(line: &str) -> bool {
    let rest = line
        .trim()
        .split_once(char::is_whitespace)
        .map_or("", |(_, r)| r);
    let rest = rest.trim_start();
    rest.starts_with("[-") || rest.starts_with('-')
}

/// How many `[` are still open at the end of `line` (options that continue on the next line).
fn depth(line: &str) -> i32 {
    line.chars().fold(0, |d, c| match c {
        '[' => d + 1,
        ']' => d - 1,
        _ => d,
    })
}

/// A subcommand name: lowercase letters and digits, words joined by single hyphens.
fn is_name(word: &str) -> bool {
    !word.is_empty()
        && word.len() <= 32
        && word.starts_with(|c: char| c.is_ascii_lowercase())
        && word.split('-').all(|part| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        })
}

/// `(alias: ls)` → `ls`.
fn alias_of(line: &str) -> Option<String> {
    let alias = line
        .trim()
        .strip_prefix("(alias:")?
        .strip_suffix(')')?
        .trim();
    is_name(alias).then(|| alias.to_string())
}

/// The first sentence of an entry's description (its first lines that are not the alias or a
/// continuation of the options), at most 140 characters. `open` is the number of `[` the entry
/// line left open: its options continue until they close.
fn summary_of(rest: &[&str], open: i32) -> String {
    let mut words: Vec<String> = Vec::new();
    let mut open = open.max(0);
    for line in rest {
        let line = line.trim();
        if line.is_empty() {
            if words.is_empty() {
                continue;
            }
            break;
        }
        // Options that continue on the next line, or the alias line.
        if words.is_empty() && (open > 0 || line.starts_with('[') || line.starts_with("(alias:")) {
            open = (open + depth(line)).max(0);
            continue;
        }
        // A word broken across lines by `man` ends with a hyphen (U+2010).
        for word in line.split_whitespace() {
            match words.last_mut() {
                Some(last) if last.ends_with('\u{2010}') => {
                    last.pop();
                    last.push_str(word);
                }
                _ => words.push(word.to_string()),
            }
        }
        if line.contains(". ") || line.ends_with('.') {
            break;
        }
    }
    let text = words.join(" ");
    let sentence = match text.find(". ") {
        Some(end) => &text[..=end],
        None => text.as_str(),
    };
    let mut summary: String = sentence.chars().take(140).collect();
    if sentence.chars().count() > 140 {
        summary.push('…');
    }
    summary
}

fn is_risky(sub: &str) -> bool {
    sub.split('-').any(|part| RISKY.contains(&part))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A manual in tmux's layout (shortened, own words).
    const TMUX_LIKE: &str = "\
NAME
       tmux — terminal multiplexer

SYNOPSIS
       tmux [-2CDlNuVv] [-c shell-command] [command [flags]]

DESCRIPTION
       tmux is a terminal multiplexer: it lets several terminals be made and
       controlled from one screen.

       new session, see the new-session command (prose, not an entry).

CLIENTS AND SESSIONS
       kill-server [-a]
               Kill the server and destroy all sessions.

       list-sessions [-F format] [-f filter]
                     (alias: ls)
               List all sessions managed by the server.  -F gives the for‐
               mat of each line.

       new-session [-AdDEPX] [-c start-directory] [-e environment]
               [-F format] [-n window-name] [-s session-name]
                     (alias: new)
               Create a new session with name session-name.

       attach-session [-dErx] [-c working-directory] [-t
               target-session]
                     (alias: attach)
               If run from outside tmux, attach to target-session.

       copy-line
               Copy the entire line (a key in copy mode, not a command).

       mouse [on | off]
               If on, tmux captures the mouse.

       has-session [-t target-session]
                     (alias: has)
               Report an error and exit with 1 if the specified session does
               not exist.

       run-shell [-bC] [shell-command]
                     (alias: run)
               Execute shell-command in the background.

       list-sessions [-F format]
               A second mention is ignored.
";

    #[test]
    fn test_tmux_layout() {
        let learned = learn_from("tmux", TMUX_LIKE);
        let subs: Vec<&str> = learned.forms.iter().map(|f| f.sub.as_str()).collect();
        assert_eq!(
            subs,
            [
                "list-sessions",
                "new-session",
                "attach-session",
                "has-session"
            ]
        );
        assert_eq!(learned.skipped, ["kill-server", "run-shell"]);
        let ls = &learned.forms[0];
        assert_eq!(ls.alias.as_deref(), Some("ls"));
        assert_eq!(ls.summary, "List all sessions managed by the server.");
        // The options continue on the next line; the summary skips them.
        assert_eq!(
            learned.forms[1].summary,
            "Create a new session with name session-name."
        );
        // Options that wrap onto the next line are not the summary.
        assert_eq!(
            learned.forms[2].summary,
            "If run from outside tmux, attach to target-session."
        );
        // A sentence over two lines is joined.
        assert_eq!(
            learned.forms[3].summary,
            "Report an error and exit with 1 if the specified session does not exist."
        );
        assert_eq!(phrase("tmux", ls), "tmux list sessions");
        assert_eq!(command("tmux", ls), "tmux list-sessions");
    }

    #[test]
    fn test_page_per_subcommand_layout() {
        let manual = "\
GIT COMMANDS
   Main porcelain commands
       git-add(1)
           Add file contents to the index.

       git-status(1)
           Show the working tree status.

       git-rm(1)
           Remove files from the working tree and from the index.

       other-tool(1)
           Not a git subcommand.
";
        let learned = learn_from("git", manual);
        let subs: Vec<&str> = learned.forms.iter().map(|f| f.sub.as_str()).collect();
        assert_eq!(subs, ["add", "status"]);
        assert_eq!(learned.skipped, ["rm"]);
        assert_eq!(learned.forms[1].summary, "Show the working tree status.");
    }

    #[test]
    fn test_prose_and_options_are_not_entries() {
        for line in [
            "       new session, see the new-session command",
            "       -a     All files are listed.",
            "       Tmux [-F format]",
            "       tmux [-2CDlNuVv]",
            "   list-sessions [-F format]",
            "       list_sessions [-F format]",
            "       mouse [on | off]",
            "       command [flags]",
        ] {
            assert_eq!(entry("tmux", line), None, "{line:?}");
        }
        assert_eq!(
            entry("tmux", "       attach [-t target]").as_deref(),
            Some("attach")
        );
        // A bare word is only a candidate: without flags or an alias it is not offered.
        let bare = "       the\n               word in a sentence.\n";
        assert_eq!(learn_from("tmux", bare), Learned::default());
    }

    #[test]
    fn test_risky_names() {
        for sub in [
            "kill-session",
            "delete-buffer",
            "run-shell",
            "send-keys",
            "rm",
        ] {
            assert!(is_risky(sub), "{sub}");
        }
        for sub in [
            "list-sessions",
            "new-window",
            "show-options",
            "status",
            "display-message",
        ] {
            assert!(!is_risky(sub), "{sub}");
        }
    }

    #[test]
    fn test_no_entries() {
        assert_eq!(
            learn_from("ls", "NAME\n       ls - list directory contents\n"),
            Learned::default()
        );
    }
}
