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
//
// Most programs have options, not subcommands (add-option-learning): `-i, --ignore-case`,
// `--compact-output / -c:`. An option that takes no value becomes a form, with the values the
// program needs from its SYNOPSIS (`grep [OPTION...] PATTERNS [FILE...]` → `{pattern} {file}`):
// `grep ignore case {pattern} in {file}` → `grep -i {pattern} {file}`. A program whose SYNOPSIS
// takes another command (`tmux … [command]`, `nice … COMMAND`) gets no such forms: it would run
// other programs. `--version` and `--help` need no values and are always offered.

/// One subcommand (or option) found in a manual.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    /// The subcommand, as typed after the tool: `list-sessions`; for an option, the option
    /// (`-i`).
    pub sub: String,
    /// The phrase's words after the tool: `list sessions`, `ignore case {pattern} in {file}`.
    pub words: String,
    /// What the command has after the tool: `list-sessions`, `-i {pattern} {file}`.
    pub args: String,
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
/// (120: a subcommand with a target or a name has a second form; tmux's manual gives 91.)
pub const MAX_FORMS: usize = 120;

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
            let synopsis = synopsis_lines(line, &rest);
            let description = rest.join(" ");
            let values = value_options(&synopsis);
            // Cyore runs a program without a terminal: a subcommand that would attach to the
            // terminal "unless -d is given" is learned with -d (add-tool-flow: plain
            // `tmux new-session` fails with "not a terminal").
            let detach = detach_flag(&description)
                .filter(|f| synopsis.contains(&format!("{f}]")) || synopsis.contains(f.as_str()));
            // Cyore shows what a command prints: a subcommand whose output goes elsewhere
            // "unless -p is given" ("If -p is given, the output goes to stdout") gets the flag.
            let to_stdout = stdout_flag(&description);
            let args = [Some(sub.clone()), detach.clone(), to_stdout]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" ");
            let words = sub.replace('-', " ");
            // A target (`[-t target-session]`): "tmux list windows work" → `-t work`; a name
            // the description gives it ("Create a new session with name session-name"):
            // "tmux new session named work" → `-s work`.
            let target = values
                .iter()
                .find(|(_, name)| name.starts_with("target-"))
                .map(|(flag, _)| flag.clone());
            let named = values
                .iter()
                .find(|(_, name)| summary.contains(&format!("with name {name}")))
                .map(|(flag, _)| flag.clone());
            learned.forms.push(Found {
                words: words.clone(),
                args: args.clone(),
                sub: sub.clone(),
                alias,
                summary: summary.clone(),
            });
            for (extra_words, extra_args) in [
                named.map(|f| {
                    (
                        format!("{words} named {{text}}"),
                        format!("{args} {f} {{text}}"),
                    )
                }),
                target.map(|f| (format!("{words} {{text}}"), format!("{args} {f} {{text}}"))),
            ]
            .into_iter()
            .flatten()
            {
                if learned.forms.len() < MAX_FORMS {
                    learned.forms.push(Found {
                        words: extra_words,
                        args: extra_args,
                        sub: sub.clone(),
                        alias: None,
                        summary: summary.clone(),
                    });
                }
            }
        }
    }
    learn_options(tool, &lines, &mut learned);
    learned
}

/// The phrase a learned form is asked with: the tool and the subcommand's words,
/// `tmux list sessions`, `grep ignore case {pattern} in {file}`.
pub fn phrase(tool: &str, found: &Found) -> String {
    format!("{tool} {}", found.words)
}

/// The command a learned form runs: `tmux list-sessions`, `grep -i {pattern} {file}`.
pub fn command(tool: &str, found: &Found) -> String {
    format!("{tool} {}", found.args)
}

/// What a program's SYNOPSIS says it takes besides options.
#[derive(Debug, Clone, PartialEq)]
enum Takes {
    /// These values, by the names Cyore's dataset and `teach` use (`file`, `pattern` …).
    Values(Vec<&'static str>),
    /// Another command to run (`tmux … [command]`, `nice … COMMAND`): no option forms.
    Command,
    /// Something Cyore has no name for, or no SYNOPSIS: only `--version` / `--help`.
    Unknown,
}

/// The name Cyore gives a value a SYNOPSIS names (`FILE`, `PATTERNS`, `filter`), or `Err(true)`
/// for a command to run, `Err(false)` for a value it has no name for.
fn value_name(word: &str) -> Result<&'static str, bool> {
    let word = word
        .trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '-')
        .to_ascii_lowercase();
    let singular = word
        .strip_suffix('s')
        .filter(|w| w.len() > 2)
        .unwrap_or(&word);
    let is = |names: &[&str]| names.contains(&word.as_str()) || names.contains(&singular);
    // Code to run, anywhere in the name (`script-if-no-other-script`, `progfile`, `COMMAND`):
    // sed, awk, nice, timeout … get no option forms. A subcommand is not code to run.
    let code = [
        "command", "cmd", "script", "program", "prog", "code", "eval",
    ];
    if (code.iter().any(|c| word.contains(c)) && !word.contains("subcommand"))
        || is(&["utility", "arg", "argument", "args"])
    {
        return Err(true);
    }
    if is(&["file", "filename", "path", "input", "infile", "source"]) {
        Ok("file")
    } else if is(&["dir", "directory", "folder"]) {
        Ok("dir")
    } else if is(&["pattern", "regex", "regexp"]) {
        Ok("pattern")
    } else if is(&["filter", "query", "string", "text", "word"]) {
        Ok("text")
    } else if is(&["host", "hostname", "destination", "target"]) {
        Ok("host")
    } else if is(&["pid", "process"]) {
        Ok("process")
    } else {
        Err(false)
    }
}

/// Read the SYNOPSIS: the first form of the program whose values all have names. A program
/// that takes a command in any form gets `Command`.
fn synopsis_of(tool: &str, lines: &[&str]) -> Takes {
    let Some(start) = lines.iter().position(|l| l.trim() == "SYNOPSIS") else {
        return Takes::Unknown;
    };
    // Each form starts with the program's name; a long one continues on the next lines, until
    // a blank line. A sentence that starts with the name ("jq can transform JSON …") is not a
    // form: a form has at most 3 plain words outside brackets.
    let mut forms: Vec<String> = Vec::new();
    let mut open = false;
    for line in lines[start + 1..]
        .iter()
        .take_while(|l| l.trim().is_empty() || l.starts_with(' '))
    {
        let text = line.trim().replace(['\u{2010}', '\u{2212}'], "-");
        if text.is_empty() {
            open = false;
        } else if text.split_whitespace().next() == Some(tool) {
            forms.push(text);
            open = true;
        } else if open && let Some(last) = forms.last_mut() {
            last.push(' ');
            last.push_str(&text);
        }
    }
    let plain_words = |form: &str| {
        let mut depth = 0i32;
        let mut plain = 0;
        for word in form.split_whitespace().skip(1) {
            let ordinary = depth == 0
                && !word.starts_with(['[', '-', '<', '{', '\''])
                && word.chars().any(|c| c.is_ascii_lowercase());
            plain += usize::from(ordinary);
            depth = (depth + word.matches('[').count() as i32 - word.matches(']').count() as i32)
                .max(0);
        }
        plain
    };
    forms.retain(|form| plain_words(form) <= 3);
    let mut best = Takes::Unknown;
    for form in &forms {
        // Top-level groups: `[-c shell-command]`, `[FILE...]`, `PATTERNS`.
        let mut groups: Vec<String> = Vec::new();
        let mut depth = 0i32;
        for word in form.split_whitespace().skip(1) {
            if depth > 0 {
                let last = groups.last_mut().expect("open group");
                last.push(' ');
                last.push_str(word);
            } else {
                groups.push(word.to_string());
            }
            depth += word.matches('[').count() as i32 - word.matches(']').count() as i32;
            depth = depth.max(0);
        }
        let mut values: Vec<&'static str> = Vec::new();
        let mut usable = true;
        // An optional value without a name (`[options / URLs]`): flags alone would not do
        // what the program is for.
        let mut unnamed = false;
        for group in groups {
            let optional = group.starts_with('[');
            let inner = group.trim_start_matches('[');
            let mut first = inner.split_whitespace().next().unwrap_or("");
            // `[options / URLs]`: options, or a value.
            if first.to_ascii_lowercase().contains("option") {
                first = inner
                    .split_whitespace()
                    .skip_while(|w| *w != "/" && *w != "|")
                    .nth(1)
                    .unwrap_or("");
            }
            if first.starts_with('-') || first.is_empty() {
                continue;
            }
            match value_name(first) {
                Ok(name) => {
                    if !values.contains(&name) {
                        values.push(name);
                    }
                }
                Err(true) => return Takes::Command,
                Err(false) if optional => unnamed = true,
                Err(false) => usable = false,
            }
        }
        if usable && values.is_empty() && unnamed {
            usable = false;
        }
        if usable && best == Takes::Unknown {
            best = Takes::Values(values);
        }
    }
    best
}

/// Words in an option's name that make it risky to offer: it deletes, changes files in place,
/// overwrites, forces, changes the system, or runs other code. (Not `RISKY`, which is about
/// subcommands: tmux's `join-pane` is risky, jq's `--join-output` is not.)
const RISKY_OPTION: &[&str] = &[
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
    "exec",
    "execute",
    "shell",
    "eval",
    "install",
    "uninstall",
    "upgrade",
    "update",
    "push",
    "prune",
    "clean",
    "unlink",
    "write",
    "edit",
    "force",
    "overwrite",
    "place",
    "command",
    "script",
    "follow",
    "load",
    "source",
];

/// Phrases in an option's description that make it risky to offer.
const RISKY_SUMMARY: &[&str] = &[
    "delete",
    "remove",
    "overwrite",
    "execute",
    "in place",
    "in-place",
    "kill",
    "modify",
    "shell",
    "write to",
    "writes to",
    "written to",
];

/// An option entry: `-i, --ignore-case`, `--null-input / -n:`, `-e PATTERNS, --regexp=PATTERNS`,
/// `--help Output a usage message and exit.` → (short, long, takes a value, the description's
/// start on the same line).
fn option_entry(line: &str) -> Option<(Option<String>, Option<String>, bool, String)> {
    if indent(line) != ENTRY_INDENT {
        return None;
    }
    let text = line.trim().replace(['\u{2010}', '\u{2212}'], "-");
    if !text.starts_with('-') {
        return None;
    }
    // jq's style ends the names with `:`; every word before it is part of them.
    let all_names = text.ends_with(':');
    let words: Vec<&str> = text.split_whitespace().collect();
    let (mut short, mut long, mut value) = (None, None, false);
    let mut i = 0;
    let mut after_comma = true; // the first word is a name
    while i < words.len() {
        let word = words[i];
        let bare = word.trim_end_matches([',', ':']);
        // A name: the first word, one after `,` or `/`, or one right after another name
        // (`-a --ascii`, gzip's style without commas).
        let looks_like_name = word.starts_with('-') && word.len() > 1 && !word.starts_with("-[");
        if looks_like_name && (after_comma || all_names || i == 0 || !value) {
            if bare.contains('=') || bare.contains('[') {
                value = true;
            }
            let name = bare.split(['=', '[']).next().unwrap_or("");
            let letters = name.trim_start_matches('-');
            if name.len() == 2
                && name.starts_with('-')
                && letters.chars().all(|c| c.is_ascii_alphanumeric())
            {
                short = Some(name.to_string());
            } else if name.starts_with("--")
                && !letters.is_empty()
                && letters
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            {
                long = Some(name.to_string());
            }
            after_comma = word.ends_with(',');
        } else if word == "/" {
            after_comma = true;
        } else if all_names {
            value = true;
            after_comma = word.ends_with(',');
        } else {
            // After a name: an argument (`FILE`, `file`, `<n>`, `[=WHEN]`), or the description,
            // which starts with a capital and goes on in lowercase (`Output a usage …`).
            let description = word.chars().next().is_some_and(|c| c.is_ascii_uppercase())
                && word.chars().skip(1).any(|c| c.is_ascii_lowercase());
            if description {
                break;
            }
            value = true;
            after_comma = word.ends_with(',');
        }
        i += 1;
    }
    if short.is_none() && long.is_none() {
        return None;
    }
    let rest = if all_names {
        String::new()
    } else {
        words[i..].join(" ")
    };
    Some((short, long, value, rest))
}

/// Find the options that take no value and offer each as a form (see the top of the file).
fn learn_options(tool: &str, lines: &[&str], learned: &mut Learned) {
    let mut entries = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let Some((short, long, value, same_line)) = option_entry(line) else {
            continue;
        };
        let mut rest: Vec<&str> = vec![same_line.as_str()];
        rest.extend(
            lines[i + 1..]
                .iter()
                .copied()
                .take_while(|l| l.trim().is_empty() || indent(l) > ENTRY_INDENT),
        );
        entries.push((short, long, value, summary_of(&rest, 0)));
    }
    offer_options(&synopsis_of(tool, lines), entries, learned);
}

/// One option: (short name, long name, takes a value, its description's first sentence).
type OptionEntry = (Option<String>, Option<String>, bool, String);

/// Offer each option as a form (see the top of the file), with the values `takes` names.
fn offer_options(takes: &Takes, entries: Vec<OptionEntry>, learned: &mut Learned) {
    let mut seen: std::collections::BTreeSet<String> =
        learned.forms.iter().map(|f| f.args.clone()).collect();
    for (short, long, value, summary) in entries {
        if value {
            continue; // a value could be a file to write or a program to run
        }
        let flag = short.clone().or_else(|| long.clone()).expect("a name");
        if summary.is_empty() {
            continue;
        }
        let long_name = long
            .as_deref()
            .map(|l| l.trim_start_matches('-').to_string());
        // `--version`, `--help`, or a short `-V` that reports the version: no values needed.
        let lower = summary.to_ascii_lowercase();
        let alone = match long_name.as_deref() {
            Some("version") => Some("version"),
            Some("help") => Some("help"),
            // It must say it prints the version ("Output version information", "Report the
            // tmux version"), not use one (curl's `-0`: "use HTTP version 1.0").
            None if lower.contains("version")
                && lower
                    .split_whitespace()
                    .next()
                    .is_some_and(|w| REPORTS.contains(&w)) =>
            {
                Some("version")
            }
            _ => None,
        };
        let name_words = match &long_name {
            Some(name) => name.replace('-', " "),
            None => described_words(&summary),
        };
        let (words, args) = match (alone, takes) {
            (Some(alone), _) => (alone.to_string(), flag.clone()),
            (None, Takes::Values(values)) => {
                let risky_name = long_name
                    .as_deref()
                    .is_some_and(|n| n.split('-').any(|p| RISKY_OPTION.contains(&p)));
                if risky_name || RISKY_SUMMARY.iter().any(|w| lower.contains(w)) {
                    learned.skipped.push(long.clone().unwrap_or(flag.clone()));
                    continue;
                }
                if name_words.is_empty() {
                    continue;
                }
                let placeholders: Vec<String> = values.iter().map(|v| format!("{{{v}}}")).collect();
                let mut said = placeholders.clone();
                // "… {pattern} in {file}": the last place is read as where.
                if said.len() > 1 && matches!(values.last(), Some(&"file") | Some(&"dir")) {
                    said.insert(said.len() - 1, "in".to_string());
                }
                let join = |first: &str, rest: &[String]| {
                    std::iter::once(first.to_string())
                        .chain(rest.iter().cloned())
                        .collect::<Vec<_>>()
                        .join(" ")
                };
                (join(&name_words, &said), join(&flag, &placeholders))
            }
            (None, _) => continue,
        };
        if !seen.insert(args.clone()) {
            continue;
        }
        if learned.forms.len() >= MAX_FORMS {
            break;
        }
        learned.forms.push(Found {
            sub: flag,
            words,
            args,
            alias: None,
            summary,
        });
    }
}

/// How a description of a version option starts.
const REPORTS: &[&str] = &[
    "print", "prints", "display", "displays", "show", "shows", "output", "outputs", "report",
    "reports",
];

/// Learn a program from its `--help` text (add-help-learning), for a program with no manual
/// or nothing to learn in it: every program made with Rust's `clap`, and most others.
///
/// clap prints:                          GNU programs print:
///     Usage: mytool [OPTIONS] <FILE>        Usage: ls [OPTION]... [FILE]...
///     Commands:                               -a, --all     do not ignore entries …
///       count  Count the lines              --help     display this help and exit
///     Options:
///       -c, --count      Count lines
///       -n, --name <NAME>  Who to greet
///
/// The usage line is read like a manual's SYNOPSIS, entries like a manual's, by the same rules
/// (what is never offered, the values' names).
pub fn learn_from_help(tool: &str, help: &str) -> Learned {
    let text = help.replace(['\u{00ad}'], "");
    let lines: Vec<&str> = text.lines().collect();
    let mut learned = Learned::default();
    // Subcommands, in a `Commands:` section: `  name  description`.
    let mut in_commands = false;
    for line in &lines {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            in_commands = false;
            continue;
        }
        if indent(line) == 0 {
            let heading = trimmed.trim_end_matches(':').to_ascii_lowercase();
            in_commands = matches!(
                heading.as_str(),
                "commands" | "subcommands" | "available commands"
            );
            continue;
        }
        if !in_commands {
            continue;
        }
        let (name, description) = split_description(trimmed);
        let name = name.split([',', ' ']).next().unwrap_or("");
        if !is_name(name) || name == "help" || name == tool || description.is_empty() {
            continue;
        }
        if is_risky(name) {
            learned.skipped.push(name.to_string());
        } else if learned.forms.len() < MAX_FORMS && !learned.forms.iter().any(|f| f.sub == name) {
            learned.forms.push(Found {
                sub: name.to_string(),
                words: name.replace('-', " "),
                args: name.to_string(),
                alias: None,
                summary: summary_of(&[description], 0),
            });
        }
    }
    // The usage line, read as a SYNOPSIS (its first word may be a path: it is the program).
    let usage = lines.iter().find_map(|l| {
        let t = l.trim();
        let lower = t.to_ascii_lowercase();
        lower
            .starts_with("usage:")
            .then(|| t[6..].trim().to_string())
    });
    let takes = match usage {
        Some(usage) => {
            let rest = usage.split_once(char::is_whitespace).map_or("", |(_, r)| r);
            let synopsis = format!("SYNOPSIS\n       {tool} {rest}\n\n");
            let synopsis_lines: Vec<&str> = synopsis.lines().collect();
            synopsis_of(tool, &synopsis_lines)
        }
        None => Takes::Unknown,
    };
    // Options: `  -c, --count      Count lines`, the description after two spaces or on the
    // next, deeper line.
    let mut entries = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        if !trimmed.starts_with('-') || indent(line) == 0 || indent(line) > 10 {
            continue;
        }
        let (head, description) = split_description(trimmed);
        let Some((short, long, value, _)) = option_entry(&format!("       {head}")) else {
            continue;
        };
        let description = if description.is_empty() {
            lines
                .get(i + 1)
                .filter(|next| indent(next) > indent(line) && !next.trim().is_empty())
                .map_or("", |next| next.trim())
        } else {
            description
        };
        entries.push((short, long, value, summary_of(&[description], 0)));
    }
    offer_options(&takes, entries, &mut learned);
    learned
}

/// `-c, --count      Count lines` → (`-c, --count`, `Count lines`): the description starts
/// after two or more spaces.
fn split_description(line: &str) -> (&str, &str) {
    match line.find("  ") {
        Some(at) => (line[..at].trim(), line[at..].trim()),
        None => (line.trim(), ""),
    }
}

/// A description's first words as a phrase, for an option with only a short name: "Show the
/// tree view." → `show the tree view` (at most 5 plain words, up to a condition, without a
/// dangling small word: "Follows symbolic links if they …" → `follows symbolic links`).
fn described_words(summary: &str) -> String {
    let mut words: Vec<String> = summary
        .split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| !c.is_ascii_alphanumeric())
                .to_ascii_lowercase()
        })
        .take_while(|w| !w.is_empty() && w.chars().all(|c| c.is_ascii_alphanumeric()))
        .take_while(|w| !["if", "when", "that", "which", "unless", "instead"].contains(&w.as_str()))
        .take(5)
        .collect();
    while words.last().is_some_and(|w| {
        [
            "the", "a", "an", "to", "of", "on", "in", "for", "and", "or", "with", "they", "it",
            "are", "is",
        ]
        .contains(&w.as_str())
    }) {
        words.pop();
    }
    words.join(" ")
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

/// A subcommand's whole synopsis: its entry line and the lines that continue it (an open
/// bracket, or a line starting with one), before its alias and description.
fn synopsis_lines(line: &str, rest: &[&str]) -> String {
    let mut text = line.trim().to_string();
    for l in rest {
        let t = l.trim();
        if t.is_empty() || t.starts_with("(alias") {
            break;
        }
        if depth(&text) > 0 || t.starts_with('[') {
            text.push(' ');
            text.push_str(t);
        } else {
            break;
        }
    }
    text
}

/// The options that take a value in a synopsis: `[-t target-session]` → ("-t",
/// "target-session"), in order.
fn value_options(synopsis: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for part in synopsis.split('[').skip(1) {
        let inside = part.split(']').next().unwrap_or("");
        let words: Vec<&str> = inside.split_whitespace().collect();
        if let [flag, name] = words.as_slice()
            && flag.len() == 2
            && flag.starts_with('-')
            && flag[1..].chars().all(|c| c.is_ascii_alphabetic())
            && name.chars().all(|c| c.is_ascii_lowercase() || c == '-')
        {
            found.push((flag.to_string(), name.to_string()));
        }
    }
    found
}

/// The flag a description says keeps a program off the terminal: "is attached to the current
/// terminal unless -d is given" → `-d`.
fn detach_flag(description: &str) -> Option<String> {
    let text = description.split_whitespace().collect::<Vec<_>>().join(" ");
    let at = text.find("attached to the current terminal unless ")?;
    let flag = text[at..]
        .split_whitespace()
        .nth(6)?
        .trim_end_matches([',', '.']);
    (flag.len() == 2 && flag.starts_with('-')).then(|| flag.to_string())
}

/// The flag a description says sends the output to stdout: "If -p is given, the output goes
/// to stdout" → `-p`.
fn stdout_flag(description: &str) -> Option<String> {
    let text = description.split_whitespace().collect::<Vec<_>>().join(" ");
    let at = text.find(" is given, the output goes to stdout")?;
    let flag = text[..at].rsplit(' ').next()?;
    (flag.len() == 2 && flag.starts_with('-')).then(|| flag.to_string())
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
        // A subcommand with a target has a second form with it (`has-session -t {text}`).
        let mut subs: Vec<&str> = learned.forms.iter().map(|f| f.sub.as_str()).collect();
        subs.dedup();
        assert!(
            learned
                .forms
                .iter()
                .any(|f| f.args == "has-session -t {text}" && f.words == "has session {text}")
        );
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
        let first = |sub: &str| learned.forms.iter().find(|f| f.sub == sub).unwrap();
        assert_eq!(
            first("new-session").summary,
            "Create a new session with name session-name."
        );
        // Options that wrap onto the next line are not the summary.
        assert_eq!(
            first("attach-session").summary,
            "If run from outside tmux, attach to target-session."
        );
        // A sentence over two lines is joined.
        assert_eq!(
            first("has-session").summary,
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

    /// jq's layout: names end with `:`, the description below.
    const JQ_LIKE: &str = "\
SYNOPSIS
       jq [options...] filter [files...]

       jq can transform JSON in various ways, by selecting, iterating, reducing
       and otherwise mangling JSON documents. For instance, running the command
       jq ´map(.price) | add´ will take an array of JSON objects.

INVOKING JQ
       --raw-output / -r:

              With this option, if the filter result is a string then it will
              be written directly to standard output.

       --arg name value:

              This option passes a value to the jq program as a predefined
              variable.

       --in-place / -i:

              Change the file in place (made up, to test the risky words).

       --version / -V:

              Output the jq version and exit with zero.
";

    #[test]
    fn test_options_with_values() {
        let learned = learn_from("jq", JQ_LIKE);
        let forms: Vec<(String, String)> = learned
            .forms
            .iter()
            .map(|f| (phrase("jq", f), command("jq", f)))
            .collect();
        assert_eq!(
            forms,
            [
                (
                    "jq raw output {text} in {file}".to_string(),
                    "jq -r {text} {file}".to_string()
                ),
                ("jq version".to_string(), "jq -V".to_string()),
            ]
        );
        // `--arg name value` takes values: never offered. `--in-place` changes files.
        assert_eq!(learned.skipped, ["--in-place"]);
        assert_eq!(
            learned.forms[0].summary,
            "With this option, if the filter result is a string then it will be written directly to standard output."
        );
    }

    #[test]
    fn test_option_entries() {
        let entry = |line: &str| option_entry(line).map(|(s, l, v, _)| (s, l, v));
        let some = |s: Option<&str>, l: Option<&str>, v: bool| {
            Some((s.map(str::to_string), l.map(str::to_string), v))
        };
        assert_eq!(
            entry("       -i, --ignore-case"),
            some(Some("-i"), Some("--ignore-case"), false)
        );
        assert_eq!(
            entry("       -a --ascii"),
            some(Some("-a"), Some("--ascii"), false)
        );
        assert_eq!(
            entry("       --null-input / -n:"),
            some(Some("-n"), Some("--null-input"), false)
        );
        assert_eq!(
            entry("       -e PATTERNS, --regexp=PATTERNS"),
            some(Some("-e"), Some("--regexp"), true)
        );
        assert_eq!(entry("       -f file"), some(Some("-f"), None, true));
        assert_eq!(
            entry("       --context[=NUM]"),
            some(None, Some("--context"), true)
        );
        assert_eq!(
            option_entry("       --help Output a usage message and exit.").map(|e| e.3),
            Some("Output a usage message and exit.".to_string())
        );
        // Not option entries: deeper or shallower lines, prose.
        assert_eq!(entry("              -i is the short form"), None);
        assert_eq!(entry("       The -i option"), None);
    }

    #[test]
    fn test_synopsis() {
        let takes = |tool: &str, synopsis: &str| {
            let text = format!("SYNOPSIS\n       {synopsis}\n\nDESCRIPTION\n");
            let lines: Vec<&str> = text.lines().collect();
            synopsis_of(tool, &lines)
        };
        assert_eq!(
            takes("grep", "grep [OPTION...] PATTERNS [FILE...]"),
            Takes::Values(vec!["pattern", "file"])
        );
        assert_eq!(
            takes("tree", "tree [-acd] [-L level] [--] [directory ...]"),
            Takes::Values(vec!["dir"])
        );
        assert_eq!(takes("htop", "htop [-dCFhpustvH]"), Takes::Values(vec![]));
        // Code to run: sed's script, nice's command, awk's program, tmux's command.
        for (tool, synopsis) in [
            ("sed", "sed [-n] [script-if-no-other-script] [file...]"),
            ("nice", "nice [OPTION] [COMMAND [ARG]...]"),
            ("awk", "awk [options] -f progfile [--] file ..."),
            (
                "tmux",
                "tmux [-2CDlNuVv] [-c shell-command] [command [flags]]",
            ),
        ] {
            assert_eq!(takes(tool, synopsis), Takes::Command, "{synopsis}");
        }
        // A value without a name: only version and help.
        assert_eq!(takes("curl", "curl [options / URLs]"), Takes::Unknown);
        assert_eq!(takes("gzip", "gzip [ -acd ] [ name ...  ]"), Takes::Unknown);
        assert_eq!(takes("zoxide", "zoxide <SUBCOMMAND>"), Takes::Unknown);
        // A sentence that starts with the name is not a form.
        assert_eq!(
            takes("jq", "jq can transform JSON in various ways, by selecting"),
            Takes::Unknown
        );
    }

    #[test]
    fn test_only_version_and_help_without_values() {
        let manual = "\
SYNOPSIS
       curl [options / URLs]

OPTIONS
       -0, --http1.0
              (HTTP) Tells curl to use HTTP version 1.0 instead of its own.

       --compressed
              (HTTP) Request a compressed response.

       -V, --version
              Displays information about curl and the libcurl version it uses.
";
        let learned = learn_from("curl", manual);
        let commands: Vec<String> = learned.forms.iter().map(|f| command("curl", f)).collect();
        assert_eq!(commands, ["curl -V"]);
    }

    #[test]
    fn test_clap_help() {
        let help = "\
A tool that counts things

Usage: /home/me/.cargo/bin/counter [OPTIONS] <FILE>

Commands:
  words   Count the words in a file
  delete  Delete the counts file
  help    Print this message or the help of the given subcommand(s)

Arguments:
  <FILE>  The file to read

Options:
  -l, --lines            Count lines instead of characters
  -n, --name <NAME>      A name for the report
      --skip-blank
          Leave out blank lines
  -h, --help             Print help
  -V, --version          Print version
";
        let learned = learn_from_help("counter", help);
        let forms: Vec<(String, String)> = learned
            .forms
            .iter()
            .map(|f| (phrase("counter", f), command("counter", f)))
            .collect();
        assert_eq!(
            forms,
            [
                ("counter words".to_string(), "counter words".to_string()),
                (
                    "counter lines {file}".to_string(),
                    "counter -l {file}".to_string()
                ),
                (
                    "counter skip blank {file}".to_string(),
                    "counter --skip-blank {file}".to_string()
                ),
                ("counter help".to_string(), "counter -h".to_string()),
                ("counter version".to_string(), "counter -V".to_string()),
            ]
        );
        // `delete` is never offered; `--name <NAME>` takes a value.
        assert_eq!(learned.skipped, ["delete"]);
        assert_eq!(
            learned.forms[1].summary,
            "Count lines instead of characters"
        );
    }

    #[test]
    fn test_gnu_help() {
        let help = "\
Usage: lister [OPTION]... [FILE]...
List information about the FILEs.

  -a, --all                  do not ignore entries starting with .
      --color[=WHEN]         color the output WHEN
  -f, --force                remove without asking
      --version  output version information and exit
";
        let learned = learn_from_help("lister", help);
        let commands: Vec<String> = learned.forms.iter().map(|f| command("lister", f)).collect();
        assert_eq!(commands, ["lister -a {file}", "lister --version"]);
        assert_eq!(learned.skipped, ["--force"]);
    }

    #[test]
    fn test_subcommands_with_targets_names_and_no_terminal() {
        let manual = "\
COMMANDS
       new-session [-AdDEPX] [-c start-directory] [-e environment]  [-f  flags]
               [-F  format]  [-n window-name] [-s session-name] [-t group-name]
               [-x width] [-y height] [shell-command]
                     (alias: new)
               Create a new session with name session-name.

               The new session is attached to the current terminal unless -d is
               given.

       list-windows [-a] [-F format] [-f filter] [-t target-session]
                     (alias: lsw)
               List windows on the server.

       capture-pane [-aAepPqCJN] [-b buffer-name] [-E end-line] [-S start-line]
               [-t target-pane]
                     (alias: capturep)
               Capture the contents of a pane.  If -p is given, the output goes
               to stdout, otherwise to the buffer.
";
        let learned = learn_from("tmux", manual);
        let forms: Vec<(String, String)> = learned
            .forms
            .iter()
            .map(|f| (phrase("tmux", f), command("tmux", f)))
            .collect();
        let has = |p: &str, c: &str| forms.iter().any(|(fp, fc)| fp == p && fc == c);
        assert!(has("tmux new session", "tmux new-session -d"), "{forms:?}");
        assert!(
            has(
                "tmux new session named {text}",
                "tmux new-session -d -s {text}"
            ),
            "{forms:?}"
        );
        assert!(has("tmux list windows", "tmux list-windows"), "{forms:?}");
        assert!(
            has("tmux list windows {text}", "tmux list-windows -t {text}"),
            "{forms:?}"
        );
        assert!(
            has("tmux capture pane {text}", "tmux capture-pane -p -t {text}"),
            "{forms:?}"
        );
        // A group name is not a target: no `-t` form for new-session.
        assert!(
            !forms.iter().any(|(_, c)| c.contains("new-session -d -t")),
            "{forms:?}"
        );
    }
}
