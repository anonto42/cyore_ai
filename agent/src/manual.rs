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
    /// The options left out as risky, by every name (`-O` and `--remote-name`): a form saved
    /// under either name is no longer offered (see `SkillStore::left_out`).
    pub left_flags: Vec<String>,
    /// What the tool is and every option described, runnable or not (cards.rs).
    pub card: crate::cards::Card,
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
    // systemd's `loginctl terminate-session`, `flush-devices`, `activate`, `unlock-session`.
    "terminate",
    "flush",
    "activate",
    "unlock",
    // docker's `swarm ca`: "Display and rotate the root CA".
    "rotate",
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
    // Inside a COMMANDS section (systemd's `hostnamectl`, `loginctl`), a bare name is a
    // command: `status`, `list-sessions [ID...]` (improve-learned-tool-use).
    let mut in_commands = false;
    for (i, line) in lines.iter().enumerate() {
        if indent(line) == 0 && !line.trim().is_empty() {
            in_commands = line.split_whitespace().any(|w| w == "COMMANDS");
        }
        let command = in_commands && command_entry(tool, line).is_some();
        let Some(sub) = entry(tool, line).or_else(|| command.then(|| command_entry(tool, line))?)
        else {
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
        if !page && !has_flags(line) && alias.is_none() && !command {
            continue;
        }
        let summary = summary_of(&rest, depth(line));
        if summary.is_empty() || !seen.insert(sub.clone()) {
            continue;
        }
        if is_risky(&sub) || runs_something(&summary) || about_secrets(&sub) {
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
    plain_forms(tool, &lines, &mut learned);
    mode_forms(tool, &lines, &mut learned);
    // Options with a value, from the list checked by hand (reviewed.rs).
    let reviewed: Vec<Found> = crate::reviewed::forms_of(tool, &learned.card.flags)
        .filter(|r| !learned.forms.iter().any(|f| f.args == r.args))
        .map(|r| Found {
            sub: String::new(),
            words: r.words.to_string(),
            args: r.args.to_string(),
            alias: None,
            summary: r.summary.to_string(),
        })
        .collect();
    learned.forms.extend(reviewed);
    learned.card.name = tool.to_string();
    let name = section(&lines, "NAME");
    learned.card.purpose = match name.split_once(" - ") {
        Some((_, purpose)) => purpose.trim().to_string(),
        None => name,
    };
    learned.card.about = first_sentences(&section(&lines, "DESCRIPTION"));
    learned
}

/// The first paragraph of a section, as one line, with the words `man` broke joined again.
fn section(lines: &[&str], heading: &str) -> String {
    let Some(at) = lines.iter().position(|l| l.trim() == heading) else {
        return String::new();
    };
    let mut text = String::new();
    for line in lines[at + 1..]
        .iter()
        .skip_while(|l| l.trim().is_empty())
        .take_while(|l| !l.trim().is_empty() && l.starts_with(' '))
    {
        for word in line.split_whitespace() {
            if text.ends_with('\u{2010}') {
                text.pop();
            } else if !text.is_empty() {
                text.push(' ');
            }
            text.push_str(word);
        }
    }
    text.replace(['\u{2010}', '\u{2013}', '\u{2014}', '\u{2212}'], "-")
}

/// The first two sentences, at most 300 characters.
fn first_sentences(text: &str) -> String {
    let end = text
        .match_indices(". ")
        .nth(1)
        .map_or(text.len(), |(i, _)| i + 1);
    let mut short: String = text[..end].chars().take(300).collect();
    if short.len() < end {
        short.push('…');
    }
    short
}

/// A mode's own SYNOPSIS line (tar's `tar -t [-f ARCHIVE] [OPTIONS] [MEMBER...]`) as one
/// command, when the mode only reads: its option's description starts with a safe verb ("List
/// the contents of an archive"). Its file is the line's option with a value (`-f ARCHIVE`): in a
/// mode that only reads, that is the file read. Modes that write (`-c`, `-x`) stay out, as their
/// lines do everywhere else (improve-manual-reading: tar learned only `--help` and `--version`).
fn mode_forms(tool: &str, lines: &[&str], learned: &mut Learned) {
    const SMALL: &[&str] = &["a", "an", "the", "of", "to", "in", "on", "for", "its", "it"];
    for form in synopsis_texts(tool, lines).unwrap_or_default() {
        let words: Vec<&str> = form.split_whitespace().skip(1).collect();
        let Some(&mode) = words.first() else {
            continue;
        };
        let letter = mode.strip_prefix('-').unwrap_or("");
        if letter.len() != 1 || !letter.chars().all(|c| c.is_ascii_alphanumeric()) {
            continue;
        }
        let Some(summary) = option_summary(lines, mode) else {
            continue;
        };
        let said: Vec<String> = summary
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(str::to_ascii_lowercase)
            .collect();
        let reads = reads_only(&summary);
        // Every value besides the option's must be optional (`[MEMBER...]`).
        let required = words[1..].iter().any(|w| {
            !w.starts_with(['[', '-']) && !w.ends_with(']') && w.chars().any(char::is_alphabetic)
        });
        if !reads || required {
            continue;
        }
        let flag = words.windows(2).find_map(|pair| {
            let flag = pair[0].trim_start_matches('[');
            let value = pair[1].trim_end_matches(']');
            let is_flag = flag.len() == 2 && flag.starts_with('-') && flag != mode;
            let is_value = !value.is_empty() && value.chars().all(|c| c.is_ascii_uppercase());
            (is_flag && is_value).then_some(flag)
        });
        let Some(flag) = flag else {
            continue;
        };
        let phrase: Vec<&str> = said
            .iter()
            .map(String::as_str)
            .filter(|w| *w != tool && !SMALL.contains(w))
            .take(4)
            .collect();
        let args = format!("{mode} {flag} {{file}}");
        if learned.forms.iter().any(|f| f.args == args) || learned.forms.len() >= MAX_FORMS {
            continue;
        }
        learned.forms.push(Found {
            sub: mode.to_string(),
            words: format!("{} {{file}}", phrase.join(" ")),
            args,
            alias: None,
            summary: summary.clone(),
        });
    }
}

/// The description of the option `short` (`-t`), as `learn_options` reads it.
fn option_summary(lines: &[&str], short: &str) -> Option<String> {
    lines.iter().enumerate().find_map(|(i, line)| {
        let (found, _, _, same_line) = option_entry(line)?;
        if found.as_deref() != Some(short) {
            return None;
        }
        let mut rest: Vec<&str> = vec![same_line.as_str()];
        rest.extend(
            lines[i + 1..]
                .iter()
                .copied()
                .take_while(|l| l.trim().is_empty() || indent(l) > ENTRY_INDENT),
        );
        Some(summary_of(&rest, 0)).filter(|s| !s.is_empty())
    })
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
    // `FILE1`, `FILE2`: a numbered name is the name (the caller numbers the second one).
    let word = word
        .trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '-')
        .to_ascii_lowercase()
        .trim_end_matches(|c: char| c.is_ascii_digit())
        .to_string();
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
    // `ARG` alone is not code: a program that runs one names it (`timeout DURATION COMMAND
    // [ARG]...`), and shuf's `-e [ARG]...` are lines to shuffle.
    if (code.iter().any(|c| word.contains(c)) && !word.contains("subcommand")) || is(&["utility"]) {
        return Err(true);
    }
    // objdump's `objfile`. Only these: "…file" is as often a file to write or apply (zip's
    // `zipfile`, patch's `originalfile`) or patterns (rg's `PATTERNFILE`).
    if is(&[
        "file",
        "filename",
        "path",
        "input",
        "infile",
        "source",
        "objfile",
        "inputfile",
    ]) {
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
    } else if is(&["url", "uri"]) {
        // One web address; the safety check accepts only http(s) (add-value-learning).
        Ok("url")
    } else if is(&[
        "num",
        "number",
        "n",
        "count",
        "integer",
        "int",
        "first",
        "last",
        "increment",
        // fold's and fmt's `WIDTH` (not `COLUMNS`: column and htop name columns with it).
        "width",
    ]) {
        // A number; the safety check accepts only digits (add-value-learning).
        Ok("count")
    } else {
        Err(false)
    }
}

/// The SYNOPSIS's forms of the program, each joined into one line (`None` without a SYNOPSIS).
fn synopsis_texts(tool: &str, lines: &[&str]) -> Option<Vec<String>> {
    // Each form starts with the program's name; a long one continues on the next lines, until
    // a blank line. A sentence that starts with the name ("jq can transform JSON …") is not a
    // form: a form has at most 3 plain words outside brackets.
    let start = lines.iter().position(|l| l.trim() == "SYNOPSIS")?;
    // Debian installs fd as `fdfind` and bat as `batcat`; their manuals keep the short name.
    let own = documented_name(lines).filter(|n| tool.starts_with(n.as_str()));
    let named = |w: Option<&str>| w == Some(tool) || (w.is_some() && w == own.as_deref());
    let mut forms: Vec<String> = Vec::new();
    let mut open = false;
    let mut form_indent = 0;
    for line in lines[start + 1..]
        .iter()
        .take_while(|l| l.trim().is_empty() || l.starts_with(' '))
    {
        let text = line.trim().replace(['\u{2010}', '\u{2212}'], "-");
        if text.is_empty() {
            open = false;
        } else if named(text.split_whitespace().next()) {
            forms.push(text);
            open = true;
            form_indent = indent(line);
        } else if indent(line) <= form_indent
            && text.split_whitespace().next().is_some_and(|w| {
                w.chars().any(|c| c.is_ascii_lowercase())
                    && w.chars()
                        .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
            })
        {
            // Another program's form (`traceroute6 [options]` under traceroute's). tree's own
            // continues at the same indent, with `[…]` and `file[=]file]`.
            open = false;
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
    Some(forms)
}

/// Read the SYNOPSIS: the first form of the program whose values all have names. A program
/// that takes a command in any form gets `Command`.
fn synopsis_of(tool: &str, lines: &[&str]) -> Takes {
    synopsis_forms(tool, lines).0
}

/// `synopsis_of`, and the values of every form whose values all have names (`seq LAST`,
/// `seq FIRST LAST`): the program's own forms (`plain_forms`).
fn synopsis_forms(tool: &str, lines: &[&str]) -> (Takes, Vec<Vec<&'static str>>) {
    let mut all: Vec<Vec<&'static str>> = Vec::new();
    let Some(mut forms) = synopsis_texts(tool, lines) else {
        return (Takes::Unknown, all);
    };
    let mut best = Takes::Unknown;
    // A form that starts with a required option is that mode's: tar's `tar -c [-f ARCHIVE]
    // [FILE...]` gives files to `-c`, not to every option (add-value-learning: tar learned
    // `tar -x {file}` from it); shuf's `shuf -e [ARG]...` are lines, not files.
    forms.retain(|form| {
        !form
            .split_whitespace()
            .nth(1)
            .is_some_and(|w| w.starts_with('-') && w.len() > 1)
    });
    for form in &forms {
        // The same after `[OPTIONS]`: rg's `rg [OPTIONS] -e PATTERN... [PATH...]` gave
        // `rg {file}`, which searches *for* the file's name. Still read below: awk's
        // `awk [options] -f progfile` says that it runs code.
        let mode = form
            .split_whitespace()
            .skip(1)
            .find(|w| !w.to_ascii_lowercase().starts_with("[option"))
            .is_some_and(|w| w.starts_with('-') && w.len() > 1);
        // Top-level groups: `[-c shell-command]`, `[FILE...]`, `PATTERNS`.
        let mut groups: Vec<String> = Vec::new();
        let mut depth = 0i32;
        let words: Vec<&str> = form.split_whitespace().skip(1).collect();
        for (i, &word) in words.iter().enumerate() {
            // The last word with no bracket is outside every group even when the manual's
            // brackets do not balance: objdump's `[--visualize-jumps[=color|…]` never closes,
            // and its `objfile...` was taken as part of it (no form had the file).
            let last_bare = i + 1 == words.len() && !word.contains(['[', ']']);
            if depth > 0 && !last_bare {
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
        let mut repeated = false;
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
                // Numbers are numbered: `seq FIRST LAST` → `{count} {count2}`.
                Ok("count") => {
                    let n = values.iter().filter(|v| v.starts_with("count")).count();
                    match n {
                        0 => values.push("count"),
                        1 => values.push("count2"),
                        2 => values.push("count3"),
                        _ => usable = false,
                    }
                }
                // `comm FILE1 FILE2`: the second file is `file2`.
                Ok("file") if values.contains(&"file") && !values.contains(&"file2") => {
                    values.push("file2");
                }
                Ok(name) => {
                    if !values.contains(&name) {
                        values.push(name);
                    }
                    // `[FILE]...`: one file or several (paste's "merge a.txt and b.txt").
                    if name == "file" && group.ends_with("...") {
                        repeated = true;
                    }
                    // `diff [OPTION]... FILES`: a required plural with no `...` is two files
                    // (improve-learned-tool-use: `diff -q {file}` could never work).
                    if name == "file" && !optional && first == "FILES" {
                        values.push("file2");
                    }
                }
                Err(true) => return (Takes::Command, Vec::new()),
                Err(false) if optional => unnamed = true,
                Err(false) => usable = false,
            }
        }
        // … unless the program only prints: journalctl's `[MATCHES...]`, lsof's `[names]`.
        if usable && values.is_empty() && unnamed && !prints_only(lines) {
            usable = false;
        }
        usable &= !mode;
        if usable && !values.is_empty() && !all.contains(&values) {
            all.push(values.clone());
        }
        if usable && repeated && values == ["file"] {
            let two = vec!["file", "file2"];
            if !all.contains(&two) {
                all.push(two);
            }
        }
        if usable && best == Takes::Unknown {
            best = Takes::Values(values);
        }
    }
    (best, all)
}

/// The other manual pages a program's manual points to for its commands (add-command-pages):
/// group pages listed as entries (gh's `gh-pr(1)`, `gh-issue(1)`), and whether the manual names
/// pages to look up by name ("see man docker-run"), which the manual index lists
/// (`man -s 1 -k ^docker-`).
pub fn command_pages(tool: &str, manual: &str) -> (Vec<String>, bool) {
    let prefix = format!("{tool}-");
    let mut groups = Vec::new();
    for line in manual.lines() {
        if indent(line) != ENTRY_INDENT {
            continue;
        }
        let Some(name) = line.trim().strip_suffix("(1)") else {
            continue;
        };
        if name.strip_prefix(&prefix).is_some_and(is_name) && !groups.contains(&name.to_string()) {
            groups.push(name.to_string());
        }
    }
    let by_name = manual.contains(&format!("man {prefix}"));
    (groups, by_name)
}

/// Commands from other manual pages (add-command-pages): `pages` are (page, description)
/// pairs, from the manual index (`docker-ps (1) - List containers`) or a group page (gh's
/// `gh-pr-list(1)` entry, "List pull requests in a repository"); `known` is every page name
/// seen, to tell groups from commands with a hyphen (`gh-repo-set-default` is `gh repo
/// set-default`: `gh-repo` is a page, `gh-repo-set` is not). Only commands whose description
/// starts with a reading verb are offered ("List containers", "Show status", "View an
/// issue"); those that create, change, delete, run, log in … are left out: a word list could
/// never name them all.
pub fn learn_from_pages(tool: &str, pages: &[(String, String)], known: &[String]) -> Learned {
    let mut learned = Learned::default();
    let prefix = format!("{tool}-");
    for (page, description) in pages {
        let Some(rest) = page.strip_prefix(&prefix) else {
            continue;
        };
        let parts: Vec<&str> = rest.split('-').collect();
        if parts.iter().any(|p| !is_name(p)) {
            continue;
        }
        // A hyphen is a space where what comes before it is a page of its own (a group).
        let mut words: Vec<String> = Vec::new();
        let mut start = 0;
        for k in 1..parts.len() {
            if known.contains(&format!("{prefix}{}", parts[..k].join("-"))) {
                words.push(parts[start..k].join("-"));
                start = k;
            }
        }
        words.push(parts[start..].join("-"));
        let args = words.join(" ");
        if learned.forms.iter().any(|f| f.args == args) {
            continue;
        }
        let first = description
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        // "View or set the default repository", "Display and rotate the root CA": every verb
        // must read.
        let lower = description.to_ascii_lowercase();
        let verbs: Vec<&str> = lower
            .split_whitespace()
            .map(|w| w.trim_matches(|c: char| !c.is_ascii_alphabetic()))
            .collect();
        let also = matches!(verbs.get(1), Some(&"and") | Some(&"or"))
            && !verbs.get(2).is_some_and(|v| READS.contains(v));
        if about_secrets(&args)
            || also
            || words.iter().any(|w| is_risky(w))
            || !READS.contains(&first.as_str())
        {
            learned.skipped.push(args);
            continue;
        }
        if learned.forms.len() >= MAX_FORMS {
            break;
        }
        learned.forms.push(Found {
            sub: args.clone(),
            words: args.replace('-', " "),
            args,
            alias: None,
            summary: summary_of(&[description.as_str()], 0),
        });
    }
    learned
}

/// A command about secrets (gh's `auth token`, `secret`, `ssh-key`): left out, since what Cyore
/// runs is shown, kept in its history and may reach its model.
fn about_secrets(command: &str) -> bool {
    command
        .split([' ', '-'])
        .any(|w| ["token", "secret", "password", "credential", "key"].contains(&w))
}

/// How the description of a command that only reads starts (add-command-pages).
const READS: &[&str] = &[
    "list", "lists", "show", "shows", "view", "views", "display", "displays", "print", "prints",
    "inspect", "search", "return", "returns", "fetch", "get", "status",
];

/// The (page, description) pairs of the manual index's lines (`man -s 1 -k ^docker-`):
/// `docker-ps (1)          - List containers`.
pub fn index_pages(index: &str) -> Vec<(String, String)> {
    index
        .lines()
        .filter_map(|line| {
            let (name, rest) = line.split_once(" (")?;
            let (_, description) = rest.split_once(" - ")?;
            Some((name.trim().to_string(), description.trim().to_string()))
        })
        .collect()
}

/// The (page, description) pairs a group page lists (gh's `gh-pr` page: `gh-pr-list(1)`, then
/// "List pull requests in a repository" on the next line).
pub fn group_pages(tool: &str, page: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = page.lines().collect();
    let prefix = format!("{tool}-");
    let mut found = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if indent(line) != ENTRY_INDENT {
            continue;
        }
        let Some(name) = line.trim().strip_suffix("(1)") else {
            continue;
        };
        if !name.starts_with(&prefix) {
            continue;
        }
        let description = lines[i + 1..]
            .iter()
            .find(|l| !l.trim().is_empty())
            .filter(|l| indent(l) > ENTRY_INDENT)
            .map_or("", |l| l.trim());
        found.push((name.to_string(), description.to_string()));
    }
    found
}

/// Words in a NAME line that say a program only reads and prints (add-value-learning): its own
/// form (`base64 {file}`) is offered only then.
const SAFE_ACTIONS: &[&str] = &[
    "print",
    "prints",
    "display",
    "displays",
    "show",
    "shows",
    "list",
    "lists",
    "output",
    "outputs",
    "report",
    "reports",
    "search",
    "searches",
    "find",
    "finds",
    "count",
    "counts",
    "compare",
    "compares",
    "generate",
    "generates",
    "transfer",
    "concatenate",
    "calculate",
    "lookup",
    "query",
];

/// Whether a description says its command only reads: it starts with a safe verb ("List the
/// contents of an archive", "Displays the exact directory path") and names nothing that changes
/// things (`RISKY_ACTIONS`). Used for a mode's line (`mode_forms`) and for a document's examples
/// (library.rs, add-document-reading).
pub fn reads_only(summary: &str) -> bool {
    let said: Vec<String> = summary
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    said.first()
        .is_some_and(|w| SAFE_ACTIONS.contains(&w.as_str()))
        && !said.iter().any(|w| RISKY_ACTIONS.contains(&w.as_str()))
}

/// Words in a NAME line that say a program changes things: no own form, whatever else it says
/// ("Compress or decompress .xz files", "write to standard output and files").
const RISKY_ACTIONS: &[&str] = &[
    "compress",
    "decompress",
    "uncompress",
    "remove",
    "removes",
    "delete",
    "deletes",
    "write",
    "writes",
    "modify",
    "modifies",
    "change",
    "changes",
    "create",
    "creates",
    "copy",
    "copies",
    "move",
    "moves",
    "rename",
    "install",
    "kill",
    "shrink",
    "extend",
    "split",
    "overwrite",
    "truncate",
    "link",
    "set",
    "sets",
    "update",
    "updates",
    "send",
    "sends",
    "upload",
    "edit",
    "edits",
    "encrypt",
    "sign",
    "run",
    "runs",
    "execute",
    "executes",
    "mount",
    "format",
    "wipe",
    "shred",
    "download",
    "downloader",
    "translate",
];

/// The program's own forms (add-value-learning): what it does with its values and no option,
/// for each SYNOPSIS form whose values all have names (`base64 {file}`, `curl {url}`,
/// `seq {count} {count2}`), phrased with the NAME line's words ("base64 encode decode data
/// {file}"). Only for a program whose NAME line says it prints or shows (`SAFE_ACTIONS`) and
/// nothing that changes things (`RISKY_ACTIONS`): xz's own form would compress and delete.
/// Whether a program only prints what it finds (add-value-learning): its NAME line says it
/// prints, shows or lists, or else its description's first sentence does ("Print the prime
/// factors …", factor; "Write a random permutation … to standard output", shuf); neither says
/// it compresses, deletes, writes (other than to standard output) or changes anything.
fn prints_only(lines: &[&str]) -> bool {
    let words = name_words(lines);
    // jq's manual never says that it only prints ("Command-line JSON processor"), but it has no
    // option or filter that writes a file or runs a program.
    if words == ["command", "line", "json", "processor"] {
        return true;
    }
    let risky = |words: &[String]| words.iter().any(|w| RISKY_ACTIONS.contains(&w.as_str()));
    if risky(&words) {
        return false;
    }
    if words.iter().any(|w| SAFE_ACTIONS.contains(&w.as_str())) {
        return true;
    }
    let Some(start) = lines.iter().position(|l| l.trim() == "DESCRIPTION") else {
        return false;
    };
    let mut sentence = String::new();
    for line in lines[start + 1..].iter().map(|l| l.trim()) {
        if line.is_empty() && !sentence.is_empty() {
            break;
        }
        sentence.push(' ');
        sentence.push_str(line);
        if line.contains(". ") || line.ends_with('.') {
            break;
        }
    }
    let first = sentence
        .trim()
        .split(". ")
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    let mut said: Vec<String> = first
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect();
    // "Write … to standard output" only prints, and so does "copies the specified files to
    // standard output" (rev).
    let to_stdout = first.contains("to standard output");
    if to_stdout {
        said.retain(|w| !matches!(w.as_str(), "write" | "writes" | "copy" | "copies"));
    }
    // "Print the prime factors …"; or anything that goes to standard output ("The rev utility
    // copies the specified files to standard output").
    let verb = said.first().map(String::as_str).unwrap_or("");
    !risky(&said) && (SAFE_ACTIONS.contains(&verb) || to_stdout)
}

fn plain_forms(tool: &str, lines: &[&str], learned: &mut Learned) {
    let words = name_words(lines);
    if !prints_only(lines) {
        return;
    }
    const SMALL: &[&str] = &[
        "a", "an", "the", "and", "or", "of", "to", "from", "in", "on", "for", "with", "by", "its",
        "it", "standard",
    ];
    let phrase: Vec<&str> = words
        .iter()
        .map(String::as_str)
        .filter(|w| *w != tool && !SMALL.contains(w))
        .take(4)
        .collect();
    if phrase.is_empty() {
        return;
    }
    let summary = words.join(" ");
    for values in synopsis_forms(tool, lines).1 {
        if values.len() > 3 || learned.forms.len() >= MAX_FORMS {
            continue;
        }
        let placeholders: Vec<String> = values.iter().map(|v| format!("{{{v}}}")).collect();
        let mut place_words = placeholders.clone();
        if values.last() == Some(&"file2") {
            // "paste merge lines of files a.txt and b.txt".
            place_words.insert(place_words.len() - 1, "and".to_string());
        } else if place_words.len() > 1 && matches!(values.last(), Some(&"file") | Some(&"dir")) {
            place_words.insert(place_words.len() - 1, "in".to_string());
        }
        let args = placeholders.join(" ");
        if learned.forms.iter().any(|f| f.args == args) {
            continue;
        }
        learned.forms.push(Found {
            sub: String::new(),
            words: format!("{} {}", phrase.join(" "), place_words.join(" ")),
            args,
            alias: None,
            summary: summary.clone(),
        });
    }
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
    // Compressing or decompressing replaces the file with another (`xz -z notes.txt` leaves
    // only notes.txt.xz): improve-learned-tool-use.
    "compress",
    "decompress",
    "uncompress",
    // curl's `--remote-name`, `--remote-header-name`, `--remote-name-all`, `--remote-time`:
    // they save the download as a local file (add-value-learning).
    "remote",
    // Making or adding to files and folders (curl's `--create-dirs`, `--append`).
    "create",
    "append",
    // Sending the user's credentials: curl's `--netrc` (the logins in ~/.netrc),
    // `--location-trusted` (the password to every redirected host), and the system login used
    // by `--negotiate`, `--ntlm-wb` and `--socks5-gssapi`.
    "netrc",
    "trusted",
    "negotiate",
    "ntlm",
    "gssapi",
    "kerberos",
    // Turning off or weakening TLS checks (`--insecure`, `--ssl-allow-beast`).
    "insecure",
    "beast",
    // journalctl's maintenance actions: `--flush`, `--rotate`, `--sync`, `--relinquish-var`,
    // `--setup-keys` (makes a sealing key; not "keys": jq's `--sort-keys` only sorts).
    "flush",
    "rotate",
    "sync",
    "relinquish",
    "setup",
];

/// Phrases in an option's description that make it risky to offer.
const RISKY_SUMMARY: &[&str] = &[
    "local file",
    "password",
    "credential",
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
    // How many spaces come before each word: in the manual's layout the description starts
    // after a wide gap, even when it starts in lowercase (od's `-x     same as -t x2, …`); a
    // value follows its name after one space (`-e PATTERNS`).
    let mut gaps: Vec<usize> = Vec::new();
    let mut spaces = 0;
    let mut in_word = false;
    for c in text.chars() {
        if c.is_whitespace() {
            spaces += 1;
            in_word = false;
        } else if !in_word {
            gaps.push(spaces);
            spaces = 0;
            in_word = true;
        }
    }
    let (mut short, mut long, mut value) = (None, None, false);
    let mut i = 0;
    let mut after_comma = true; // the first word is a name
    while i < words.len() {
        let word = words[i];
        let bare = word.trim_end_matches([',', ':']);
        // A name: the first word, one after `,` or `/`, or one right after another name
        // (`-a --ascii`, gzip's style without commas).
        // `--` alone ends the options (lsof's entry for it): not a name. `-#` (curl's
        // `--progress-bar`) and `-?` (tar's `--help`) are.
        let looks_like_name =
            word.starts_with('-') && word.len() > 1 && bare != "--" && !word.starts_with("-[");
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
            let description = (word.chars().next().is_some_and(|c| c.is_ascii_uppercase())
                && word.chars().skip(1).any(|c| c.is_ascii_lowercase()))
                || gaps.get(i).is_some_and(|&gap| gap >= 2);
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

/// ffmpeg's style: a whole word after one dash (`-codecs`, "Show all codecs known to …"). Only
/// those with no value whose description says that they show something, each on its own: with
/// files, such a program may write.
fn learn_one_dash(lines: &[&str], learned: &mut Learned) {
    for (i, line) in lines.iter().enumerate() {
        let name = line.trim();
        let word = name.strip_prefix('-').unwrap_or("");
        let one_word = indent(line) == ENTRY_INDENT
            && word.len() > 2
            && word.chars().all(|c| c.is_ascii_lowercase() || c == '_');
        if !one_word {
            continue;
        }
        let rest: Vec<&str> = lines[i + 1..]
            .iter()
            .copied()
            .take_while(|l| l.trim().is_empty() || indent(l) > ENTRY_INDENT)
            .collect();
        let summary = summary_of(&rest, 0);
        let lower = summary.to_ascii_lowercase();
        let shows = lower
            .split_whitespace()
            .next()
            .is_some_and(|w| ["show", "shows", "list", "lists"].contains(&w));
        let risky = about_secrets(word)
            || word.split('_').any(|p| RISKY_OPTION.contains(&p))
            || RISKY_SUMMARY.iter().any(|w| lower.contains(w));
        if !shows || risky || learned.forms.len() >= MAX_FORMS {
            continue;
        }
        learned.card.flags.push(crate::cards::Flag {
            names: vec![name.to_string()],
            value: false,
            summary: summary.clone(),
        });
        learned.forms.push(Found {
            sub: name.to_string(),
            words: word.replace('_', " "),
            args: name.to_string(),
            alias: None,
            summary,
        });
    }
}

/// Find the options that take no value and offer each as a form (see the top of the file).
fn learn_options(tool: &str, lines: &[&str], learned: &mut Learned) {
    let mut entries = Vec::new();
    let mut above: Option<String> = None;
    learn_one_dash(lines, learned);
    for (i, line) in lines.iter().enumerate() {
        let Some((short, long, value, same_line)) = option_entry(line) else {
            continue;
        };
        // zip writes the names on two lines: `-r`, then `--recurse-paths`, then what it does.
        let short = short.or_else(|| above.take());
        above = None;
        if long.is_none()
            && !value
            && same_line.is_empty()
            && lines.get(i + 1).is_some_and(|next| {
                indent(next) == indent(line)
                    && option_entry(next).is_some_and(|(s, l, _, _)| s.is_none() && l.is_some())
            })
        {
            above = short;
            continue;
        }
        // A description in lowercase on the same line (od's `-x     same as -t x2, …`) belongs
        // to an option only in a list of options: cut's `-M     from first to M'th …` is a row
        // of the table of ranges (`N`, `N-`, `N-M`, `-M`), not an option.
        let lowercase = same_line
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_lowercase());
        let after_option = lines[..i]
            .iter()
            .rev()
            .find(|l| !l.trim().is_empty() && indent(l) == ENTRY_INDENT)
            .is_some_and(|l| l.trim_start().starts_with('-'));
        if lowercase && !after_option {
            continue;
        }
        let mut rest: Vec<&str> = vec![same_line.as_str()];
        rest.extend(
            lines[i + 1..]
                .iter()
                .copied()
                .take_while(|l| l.trim().is_empty() || indent(l) > ENTRY_INDENT),
        );
        // A value without a name (systemd's `-n, --lines=`) is a number when the description
        // says so: "The argument is a positive integer …".
        let unnamed = line.trim_end().ends_with('=');
        let value_kind = value
            .then(|| option_value(line))
            .flatten()
            .or_else(|| (value && unnamed && says_number(&rest.join(" "))).then_some("count"))
            // tree's `-L level`, "Max display depth …". (curl's `--krb <level>` is a word.)
            .or_else(|| {
                let level = line.split_whitespace().any(|w| w == "level");
                (value && level && rest.join(" ").contains("depth")).then_some("count")
            });
        // od's `-x     same as -t x2, select hexadecimal 2-byte units`: what it does is after
        // the comma.
        let summary = summary_of(&rest, 0);
        let summary = match summary
            .strip_prefix("same as ")
            .and_then(|s| s.split_once(", "))
        {
            Some((_, what)) => what.trim().to_string(),
            None => summary,
        };
        entries.push((short, long, value, summary, value_kind));
    }
    // A program whose own action downloads or uploads (wget, "the network downloader") writes or
    // sends with every form: only its version and help (add-value-learning).
    let takes = if name_words(lines)
        .iter()
        .any(|w| ["download", "downloader", "downloads", "upload", "uploads"].contains(&w.as_str()))
    {
        Takes::Unknown
    } else {
        synopsis_of(tool, lines)
    };
    offer_options(&takes, &own_values(tool, lines), entries, learned);
}

/// The options that have a SYNOPSIS line of their own, and the values that line gives them:
/// rg's `rg [OPTIONS] --files [PATH...]` takes a path and no pattern, `--type-list` nothing
/// (`rg --files {pattern} {file}` read the pattern as a path).
fn own_values(tool: &str, lines: &[&str]) -> std::collections::BTreeMap<String, Vec<&'static str>> {
    let mut own = std::collections::BTreeMap::new();
    for form in synopsis_texts(tool, lines).unwrap_or_default() {
        let mut words = form
            .split_whitespace()
            .skip(1)
            .skip_while(|w| w.starts_with('[') && w.to_ascii_lowercase().contains("option"));
        let Some(flag) = words
            .next()
            .filter(|w| w.starts_with("--") && !w.contains(['=', '[', '|']))
        else {
            continue;
        };
        let values: Option<Vec<&'static str>> = words
            .map(|w| value_name(w).ok().filter(|v| *v != "count"))
            .collect();
        if let Some(values) = values {
            own.insert(flag.to_string(), values);
        }
    }
    own
}

/// The name the NAME line gives the program ("fd - find entries in the filesystem").
fn documented_name(lines: &[&str]) -> Option<String> {
    let at = lines.iter().position(|l| l.trim() == "NAME")?;
    let line = lines[at + 1..].iter().find(|l| !l.trim().is_empty())?;
    line.split_whitespace().next().map(str::to_string)
}

/// The words of the NAME line's description ("tree - list contents of directories" → `list`,
/// `contents`, `of`, `directories`), lowercase.
fn name_words(lines: &[&str]) -> Vec<String> {
    let Some(name_at) = lines.iter().position(|l| l.trim() == "NAME") else {
        return Vec::new();
    };
    let Some(line) = lines[name_at + 1..].iter().find(|l| !l.trim().is_empty()) else {
        return Vec::new();
    };
    let line = line
        .trim()
        .replace(['\u{2010}', '\u{2014}', '\u{2013}'], "-");
    let Some((_, said)) = line.split_once(" - ") else {
        return Vec::new();
    };
    said.split(|c: char| !c.is_ascii_alphanumeric())
        .map(|w| w.to_ascii_lowercase())
        .filter(|w| !w.is_empty())
        .collect()
}

/// One option: (short name, long name, takes a value, its description's first sentence, the
/// kind of value it takes if Cyore has a name for it: `count`).
type OptionEntry = (
    Option<String>,
    Option<String>,
    bool,
    String,
    Option<&'static str>,
);

/// The kind of value an option line takes, by its name (`-n, --lines=[-]NUM` → `count`): only
/// a number (add-value-learning). Other values could be a file to write or a program to run.
/// Whether an option's description says its value is a number ("The argument is a positive
/// integer", "takes a number").
fn says_number(description: &str) -> bool {
    let text = description
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_ascii_lowercase();
    [
        "argument is a positive integer",
        "argument is an integer",
        "argument is a number",
        "takes a number",
        "takes an integer",
    ]
    .iter()
    .any(|p| text.contains(p))
}

fn option_value(line: &str) -> Option<&'static str> {
    let text = line.trim().replace(['\u{2010}', '\u{2212}'], "-");
    let mut words = text.split_whitespace();
    let raw = words.find_map(|w| {
        let w = w.trim_end_matches(',');
        if w.starts_with('-') {
            // `--lines=NUM`; an optional value (`--context[=NUM]`) is not taken.
            w.split_once('=')
                .filter(|_| !w.contains("[="))
                .map(|(_, v)| v.to_string())
        } else {
            Some(w.to_string())
        }
    })?;
    let clean: String = raw.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    match value_name(&clean) {
        Ok("count") => Some("count"),
        _ => None,
    }
}

/// Offer each option as a form (see the top of the file), with the values `takes` names.
fn offer_options(
    takes: &Takes,
    own: &std::collections::BTreeMap<String, Vec<&'static str>>,
    entries: Vec<OptionEntry>,
    learned: &mut Learned,
) {
    // Every option described goes on the card, also those never offered below.
    for (short, long, value, summary, _) in &entries {
        if !summary.is_empty() {
            learned.card.flags.push(crate::cards::Flag {
                names: short.iter().chain(long.iter()).cloned().collect(),
                value: *value,
                summary: summary.clone(),
            });
        }
    }
    let mut seen: std::collections::BTreeSet<String> =
        learned.forms.iter().map(|f| f.args.clone()).collect();
    for (short, long, value, summary, value_kind) in entries {
        // A value could be a file to write or a program to run: only a number is taken, and
        // only when the program's own values have no number of their own (add-value-learning).
        let number = match (value, value_kind, takes) {
            (false, _, _) => false,
            (true, Some("count"), Takes::Values(values))
                if !values.iter().any(|v| v.starts_with("count")) =>
            {
                true
            }
            _ => continue,
        };
        let flag = short.clone().or_else(|| long.clone()).expect("a name");
        // "DEPRECATED. Use --sort instead.": not worth learning.
        if summary.is_empty() || summary.to_ascii_lowercase().starts_with("deprecated") {
            continue;
        }
        let long_name = long
            .as_deref()
            .map(|l| l.trim_start_matches('-').to_string());
        // `--version`, `--help`, or a short `-V` that reports the version: no values needed.
        let lower = summary.to_ascii_lowercase();
        let alone = match long_name.as_deref() {
            _ if number => None,
            Some("version") => Some("version"),
            Some("help") => Some("help"),
            // It must say it prints the version ("Output version information", "Report the
            // tmux version"), not use one (curl's `-0`: "use HTTP version 1.0").
            None if lower.contains("version")
                && lower
                    .trim_start_matches("this option ")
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
                // Its own SYNOPSIS line, or `--pcre2-version`: not the program's usual values.
                let version = long.as_deref().is_some_and(|l| l.ends_with("-version"));
                let values = match long.as_ref().and_then(|l| own.get(l)) {
                    Some(values) => values,
                    None if version => &Vec::new(),
                    None => values,
                };
                let risky_name = long_name
                    .as_deref()
                    .is_some_and(|n| n.split('-').any(|p| RISKY_OPTION.contains(&p)));
                if risky_name || RISKY_SUMMARY.iter().any(|w| lower.contains(w)) {
                    learned.skipped.push(long.clone().unwrap_or(flag.clone()));
                    learned
                        .left_flags
                        .extend(short.iter().chain(long.iter()).cloned());
                    continue;
                }
                if name_words.is_empty() {
                    continue;
                }
                let mut placeholders: Vec<String> =
                    values.iter().map(|v| format!("{{{v}}}")).collect();
                // A number option's value comes right after it: `shuf -n {count} {file}`.
                if number {
                    placeholders.insert(0, "{count}".to_string());
                }
                let kinds: Vec<&str> = if number {
                    std::iter::once("count")
                        .chain(values.iter().copied())
                        .collect()
                } else {
                    values.clone()
                };
                let mut said = placeholders.clone();
                // "… {pattern} in {file}": the last place is read as where.
                if said.len() > 1 && matches!(kinds.last(), Some(&"file") | Some(&"dir")) {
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
        let value_kind = value
            .then(|| option_value(&format!("       {head}")))
            .flatten();
        entries.push((
            short,
            long,
            value,
            summary_of(&[description], 0),
            value_kind,
        ));
    }
    offer_options(&takes, &Default::default(), entries, &mut learned);
    learned.card.name = tool.to_string();
    // What clap prints first: the program's own one-line description.
    learned.card.purpose = lines
        .iter()
        .take_while(|l| !l.trim().to_ascii_lowercase().starts_with("usage:"))
        .find(|l| l.trim().contains(' ') && !l.trim().starts_with(tool))
        .map_or_else(|| "from its --help".to_string(), |l| l.trim().to_string());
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
/// dangling small word: "Follows symbolic links if they …" → `follows symbolic links`;
/// without "This option indicates …"; hyphenated words kept: `stay on the current file-system`).
fn described_words(summary: &str) -> String {
    let mut words: Vec<String> = summary
        .split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| !c.is_ascii_alphanumeric())
                .to_ascii_lowercase()
        })
        // "This option indicates that only IPv4 …" (dig) is not a phrase: what the option is
        // called comes after "this option" and a verb that only introduces it.
        .skip_while(|w| ["this", "option", "flag", "switch"].contains(&w.as_str()))
        .skip_while(|w| {
            ["indicates", "specifies", "causes", "tells", "means"].contains(&w.as_str())
        })
        .take_while(|w| !w.is_empty() && w.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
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
    let ok = is_name(first) && first != tool && (flags_follow(rest) || rest.is_empty());
    ok.then(|| first.to_string())
}

/// A command in a COMMANDS section (improve-learned-tool-use): a name alone or with optional values
/// only (`status`, `hostname [NAME]`, `session-status [ID...]`). One that needs a value
/// (`revert INTERFACE`) is not learned: its bare form would not work.
fn command_entry(tool: &str, line: &str) -> Option<String> {
    if indent(line) != ENTRY_INDENT {
        return None;
    }
    let body = line.trim();
    let (first, rest) = body.split_once(char::is_whitespace).unwrap_or((body, ""));
    let mut depth = 0i32;
    for word in rest.split_whitespace() {
        if depth == 0 && !word.starts_with('[') {
            return None; // a value it needs, or prose
        }
        depth =
            (depth + word.matches('[').count() as i32 - word.matches(']').count() as i32).max(0);
    }
    (is_name(first) && first != tool).then(|| first.to_string())
}

/// Whether an entry line has flags after its name (`[-F format]`, `-a`).
fn has_flags(line: &str) -> bool {
    let rest = line
        .trim()
        .split_once(char::is_whitespace)
        .map_or("", |(_, r)| r);
    flags_follow(rest)
}

/// Whether `rest`, what follows a name on an entry line, is its flags: it starts with a real
/// flag (`-a`, `[-F format]`; not a lone `-` or `--`) and has no prose outside brackets (a
/// word only sentences use: "the", "gives" …; `key command [argument ...]` is a synopsis).
/// Sentences in a manual that start with a word and a dash are not entries
/// (improve-learned-tool-use): lsof's "output - requested with …", patch's "setting -p0 gives
/// the entire file name", bc's "var -- The result …".
fn flags_follow(rest: &str) -> bool {
    let rest = rest.trim_start();
    let is_flag = |word: &str| {
        let word = word.trim_start_matches('[');
        word.starts_with('-')
            && word
                .trim_start_matches('-')
                .starts_with(|c: char| c.is_ascii_alphanumeric())
    };
    if !rest.split_whitespace().next().is_some_and(is_flag) {
        return false;
    }
    const PROSE: &[&str] = &[
        "the",
        "a",
        "an",
        "is",
        "are",
        "be",
        "of",
        "to",
        "with",
        "gives",
        "give",
        "that",
        "which",
        "this",
        "it",
        "and",
        "when",
        "if",
        "for",
        "by",
        "as",
        "requested",
    ];
    let mut depth = 0i32;
    for word in rest.split_whitespace() {
        if depth == 0 && PROSE.contains(&word.to_ascii_lowercase().as_str()) {
            return false;
        }
        depth =
            (depth + word.matches('[').count() as i32 - word.matches(']').count() as i32).max(0);
    }
    true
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

/// A subcommand whose summary says it runs, executes, launches or installs something, or
/// names a risky action (gh's `copilot`: "Run the GitHub Copilot CLI", `preview`: "Execute
/// previews"): its name alone does not say so.
fn runs_something(summary: &str) -> bool {
    let lower = summary.to_ascii_lowercase();
    let first = lower.split_whitespace().next().unwrap_or("");
    const RUNS: &[&str] = &[
        "run", "runs", "execute", "executes", "launch", "launches", "install", "installs",
    ];
    RUNS.contains(&first) || RISKY_SUMMARY.iter().any(|w| lower.contains(w))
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
    fn test_one_dash_words_and_a_short_name() {
        let learned = learn_from(
            "ffmpeg",
            "NAME\n       ffmpeg - ffmpeg media converter\n\nOPTIONS\n       -codecs\n           Show all codecs known to libavcodec.\n\n       -y  Overwrite output files without asking.\n\n       -report\n           Dump full command line to a file.\n\n       -sources device\n           Show autodetected sources.\n",
        );
        let args: Vec<&str> = learned.forms.iter().map(|f| f.args.as_str()).collect();
        assert_eq!(args, ["-codecs"]);
        // Debian's fdfind, whose manual says `fd`; not another program with a short name.
        let page = "NAME\n       fd - find entries in the filesystem\n\nSYNOPSIS\n       fd [-HI] [pattern] [path...]\n\nDESCRIPTION\n       fd is simple.\n";
        let forms = |tool: &str| -> Vec<String> {
            learn_from(tool, page)
                .forms
                .iter()
                .map(|f| f.args.clone())
                .collect()
        };
        assert_eq!(forms("fdfind"), ["{pattern} {file}"]);
        assert!(forms("other").is_empty());
    }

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
        assert_eq!(offered(&learn_from("tmux", bare)), (0, 0));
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

    /// How many commands a reading offers and leaves out.
    fn offered(learned: &Learned) -> (usize, usize) {
        (learned.forms.len(), learned.skipped.len())
    }

    /// ripgrep's manual, shortened (add-tool-cards).
    #[test]
    fn test_own_synopsis_lines_deprecated_and_card() {
        let manual = "NAME
       rg  - recursively search the current directory for lines matching a pat\u{2010}
       tern

SYNOPSIS
       rg [OPTIONS] PATTERN [PATH...]

       rg [OPTIONS] --files [PATH...]

       rg [OPTIONS] --type-list

DESCRIPTION
       ripgrep (rg) recursively searches. It is fast. It has options.

OPTIONS
       -i, --ignore-case
               Search case insensitively.

       -g GLOB, --glob=GLOB
               Include or exclude files.

       --files
               Print each file that would be searched.

       --type-list
               Show all supported file types.

       --pcre2-version
               Print the version of PCRE2 in use.

       --sort-files
               DEPRECATED. Use --sort instead.
";
        let learned = learn_from("rg", manual);
        let args: Vec<&str> = learned.forms.iter().map(|f| f.args.as_str()).collect();
        for want in [
            "-i {pattern} {file}",
            "--files {file}",
            "--type-list",
            "--pcre2-version",
        ] {
            assert!(args.contains(&want), "{want}: {args:?}");
        }
        assert!(!args.iter().any(|a| a.contains("sort-files")), "{args:?}");
        let card = learned.card;
        assert!(card.purpose.ends_with("matching a pattern"), "{card:?}");
        assert_eq!(card.about, "ripgrep (rg) recursively searches. It is fast.");
        // Every option is described, also one Cyore never runs.
        assert!(
            card.flags
                .iter()
                .any(|f| f.value && f.names == ["-g", "--glob"])
        );
    }

    #[test]
    fn test_no_entries() {
        let learned = learn_from("ls", "NAME\n       ls - list directory contents\n");
        assert_eq!(offered(&learned), (0, 0));
        assert_eq!(learned.card.purpose, "list directory contents");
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
        // A form that starts with a required option is that mode's (add-value-learning): tar's
        // modes give no values to its other options; shuf's `-e` lines are not files.
        assert_eq!(
            takes(
                "tar",
                "tar {A|c|d|r|t|u|x}[GnSkUWOmpsMBiajJzZhPlRvwo] [ARG...]\n\n       tar -c [-f ARCHIVE] [OPTIONS] [FILE...]\n\n       tar -x [-f ARCHIVE] [OPTIONS] [MEMBER...]"
            ),
            Takes::Unknown
        );
        assert_eq!(
            takes(
                "shuf",
                "shuf [OPTION]... [FILE]\n       shuf -e [OPTION]... [ARG]...\n       shuf -i LO-HI [OPTION]..."
            ),
            Takes::Values(vec!["file"])
        );
        // URLs and numbers have names (add-value-learning).
        assert_eq!(
            takes("curl", "curl [options / URLs]"),
            Takes::Values(vec!["url"])
        );
        assert_eq!(
            takes("seq", "seq [OPTION]... FIRST INCREMENT LAST"),
            Takes::Values(vec!["count", "count2", "count3"])
        );
        // A value without a name: only version and help.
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
       gzip [ -acdfhklLnNrtvV19 ] [ name ...  ]

OPTIONS
       -0, --http1.0
              (HTTP) Tells curl to use HTTP version 1.0 instead of its own.

       --compressed
              (HTTP) Request a compressed response.

       -V, --version
              Displays information about gzip and the zlib version it uses.
";
        let learned = learn_from("gzip", manual);
        let commands: Vec<String> = learned.forms.iter().map(|f| command("gzip", f)).collect();
        assert_eq!(commands, ["gzip -V"]);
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

    /// Sentences that start with a word and a dash are not subcommands
    /// (improve-learned-tool-use): lsof, patch and bc manuals gave `lsof output`, `patch
    /// setting`, `bc var`.
    #[test]
    fn test_sentences_with_a_dash_are_not_entries() {
        for (tool, line) in [
            (
                "lsof",
                "       output - requested with the -h or -? options",
            ),
            (
                "patch",
                "       setting -p0 gives the entire file name unmodified, -p1 gives",
            ),
            (
                "bc",
                "       var -- The result of the expression is the value",
            ),
            ("bc", "       expr - expr"),
        ] {
            assert_eq!(entry(tool, line), None, "{line:?}");
            assert!(!has_flags(line), "{line:?}");
        }
        for line in [
            "       list-sessions [-F format] [-f filter]",
            "       attach-session [-dErx] [-c working-directory] [-t target-session]",
            "       send-keys [-FHKlMRX] [-t target-pane] key ...",
            "       bind-key [-nr] [-N note] [-T key-table] key command [argument ...]",
            "       has-session -t target",
        ] {
            assert!(has_flags(line), "{line:?}");
        }
    }

    /// xz's options that replace the file are never offered; reading ones are.
    #[test]
    fn test_compress_options_are_risky() {
        let manual = "\
SYNOPSIS
       xz [option...] [file...]

OPTIONS
       -z, --compress
              Compress.  This is the default operation mode.

       -d, --decompress, --uncompress
              Decompress.

       -l, --list
              Print information about compressed files.
";
        let learned = learn_from("xz", manual);
        let commands: Vec<String> = learned.forms.iter().map(|f| command("xz", f)).collect();
        assert_eq!(commands, ["xz -l {file}"]);
        assert_eq!(learned.skipped.len(), 2, "{:?}", learned.skipped);
    }

    /// A short option's phrase leaves out "This option indicates"; hyphenated words stay (at
    /// most 5 words).
    #[test]
    fn test_described_words() {
        assert_eq!(
            described_words("This option enables memory usage debugging."),
            "enables memory usage debugging"
        );
        assert_eq!(
            described_words("This option indicates that only IPv4 should be used."),
            ""
        );
        assert_eq!(
            described_words("Stay on the current file-system only."),
            "stay on the current file-system"
        );
        assert_eq!(described_words("Show the tree view."), "show the tree view");
    }

    /// `diff [OPTION]... FILES` takes two files.
    #[test]
    fn test_plural_files_are_two() {
        let manual = "\
SYNOPSIS
       diff [OPTION]... FILES

DESCRIPTION
       -q, --brief
              report only when files differ

       -y, --side-by-side
              output in two columns
";
        let learned = learn_from("diff", manual);
        let forms: Vec<(String, String)> = learned
            .forms
            .iter()
            .map(|f| (phrase("diff", f), command("diff", f)))
            .collect();
        assert_eq!(
            forms[0],
            (
                "diff brief {file} {file2}".to_string(),
                "diff -q {file} {file2}".to_string()
            )
        );
        assert_eq!(forms[1].1, "diff -y {file} {file2}");
    }

    /// systemd's layout: a COMMANDS section of bare names (improve-learned-tool-use).
    #[test]
    fn test_command_sections() {
        let manual = "\
NAME
       loginctl - Control the systemd login manager

COMMANDS
       The following commands are understood:

   Session Commands
       list-sessions
           List current sessions.

       session-status [ID...]
           Show terse runtime status information about one or more sessions.

       terminate-session ID...
           Kill all processes of a session.

       revert INTERFACE
           Revert the settings.

OPTIONS
       status
           Not a command: outside COMMANDS.
";
        let learned = learn_from("loginctl", manual);
        let commands: Vec<String> = learned
            .forms
            .iter()
            .map(|f| command("loginctl", f))
            .collect();
        assert_eq!(
            commands,
            ["loginctl list-sessions", "loginctl session-status"]
        );
    }

    /// A subcommand that runs another program is left out by what it says, not its name.
    #[test]
    fn test_subcommands_that_run_things() {
        assert!(runs_something("Run the GitHub Copilot CLI (preview)"));
        assert!(runs_something("Execute previews for gh features"));
        assert!(runs_something("Delete a cache"));
        assert!(!runs_something("List all sessions"));
        assert!(!runs_something("Show the status of a pull request"));
        assert!(about_secrets("secret") && about_secrets("ssh-key") && about_secrets("auth token"));
        assert!(!about_secrets("pr list"));
    }

    /// Options that send credentials, weaken TLS or make files are left out (curl).
    #[test]
    fn test_curl_risky_options() {
        for name in [
            "netrc-optional",
            "location-trusted",
            "insecure",
            "doh-insecure",
            "create-dirs",
            "append",
            "negotiate",
            "socks5-gssapi",
        ] {
            assert!(name.split('-').any(|p| RISKY_OPTION.contains(&p)), "{name}");
        }
        for name in ["flush", "rotate", "setup-keys", "relinquish-var", "sync"] {
            assert!(name.split('-').any(|p| RISKY_OPTION.contains(&p)), "{name}");
        }
        for name in ["compressed", "location", "silent", "include", "head"] {
            assert!(
                !name.split('-').any(|p| RISKY_OPTION.contains(&p)),
                "{name}"
            );
        }
    }

    #[test]
    fn test_says_number() {
        assert!(says_number(
            "Show the most recent journal events. The argument is a positive\n   integer or \"all\""
        ));
        assert!(!says_number("The argument is a unit name"));
    }

    /// A program that only prints, from its NAME line or its description's first sentence.
    #[test]
    fn test_prints_only() {
        let manual = |name: &str, description: &str| {
            format!("NAME\n       {name}\n\nDESCRIPTION\n       {description}\n\n")
        };
        let only = |name: &str, description: &str| {
            let text = manual(name, description);
            let lines: Vec<&str> = text.lines().collect();
            prints_only(&lines)
        };
        // Copying to standard output only prints (rev).
        assert!(only(
            "rev - reverse lines characterwise",
            "The rev utility copies the specified files to standard output, reversing the order."
        ));
        assert!(only(
            "lsof - list open files",
            "Lsof revision 4.95 lists on its standard output"
        ));
        assert!(only(
            "factor - factor numbers",
            "Print the prime factors of each specified integer NUMBER."
        ));
        assert!(only(
            "shuf - generate random permutations",
            "Write a random permutation of the input lines to standard output."
        ));
        assert!(!only(
            "tr - translate or delete characters",
            "Translate, squeeze, and/or delete characters from standard input, writing to standard output."
        ));
        assert!(!only(
            "xz - Compress or decompress .xz and .lzma files",
            "Print nothing."
        ));
        assert!(!only(
            "sponge - soak up input",
            "Write standard input to a file."
        ));
    }

    /// docker's commands from the manual index, gh's from its group pages (add-command-pages).
    #[test]
    fn test_command_pages() {
        let gh = "\
CORE COMMANDS
       gh-pr(1)
              Manage pull requests

       gh-repo(1)
              Manage repositories
";
        assert_eq!(
            command_pages("gh", gh),
            (vec!["gh-pr".to_string(), "gh-repo".to_string()], false)
        );
        assert_eq!(
            command_pages("docker", "       Run man docker-run for more.\n"),
            (vec![], true)
        );
        assert_eq!(
            command_pages("curl", "SEE ALSO\n       curl-config(1), wget(1)\n")
                .0
                .len(),
            0
        );
        let index = "\
docker-container (1) - Manage containers
docker-container-ls (1) - List containers
docker-container-rm (1) - Remove one or more containers
docker-ps (1)        - List containers
docker-run (1)       - Create and run a new container from an image
docker-swarm-ca (1)  - Display and rotate the root CA
docker-system (1)    - Manage Docker
docker-system-df (1) - Show docker disk usage
";
        let pages = index_pages(index);
        let known: Vec<String> = pages.iter().map(|(p, _)| p.clone()).collect();
        let learned = learn_from_pages("docker", &pages, &known);
        let commands: Vec<String> = learned.forms.iter().map(|f| command("docker", f)).collect();
        assert_eq!(
            commands,
            ["docker container ls", "docker ps", "docker system df"]
        );
        assert!(learned.skipped.contains(&"swarm-ca".to_string()));
        assert!(learned.skipped.contains(&"run".to_string()));
        let pr = "\
GENERAL COMMANDS
       gh-pr-create(1)
              Create a pull request

       gh-pr-list(1)
              List pull requests in a repository
";
        // A hyphen inside a command's own name stays (made up: `show-default`); a command
        // with a risky word is left out even when its description starts with "View".
        let repo = "       gh-repo-show-default(1)\n              Show the default repository\n\n       gh-repo-set-default(1)\n              View or set the default repository\n";
        let mut pages = group_pages("gh", pr);
        pages.extend(group_pages("gh", repo));
        let known = vec!["gh-pr".to_string(), "gh-repo".to_string()];
        let learned = learn_from_pages("gh", &pages, &known);
        let commands: Vec<String> = learned.forms.iter().map(|f| command("gh", f)).collect();
        assert_eq!(commands, ["gh pr list", "gh repo show-default"]);
        assert!(learned.skipped.contains(&"repo set-default".to_string()));
    }

    /// A description that starts in lowercase after the wide gap is not a value (od's traditional
    /// formats), and "same as -t x2," is left out of what it does.
    #[test]
    fn test_lowercase_description_after_gap() {
        let entry = option_entry("       -x     same as -t x2, select hexadecimal 2-byte units");
        assert_eq!(
            entry,
            Some((
                Some("-x".to_string()),
                None,
                false,
                "same as -t x2, select hexadecimal 2-byte units".to_string()
            ))
        );
        // A value still follows its name after one space.
        let entry = option_entry("       -e PATTERNS, --regexp=PATTERNS").unwrap();
        assert!(entry.2);
        let manual = "NAME\n       od - dump files in octal and other formats\n\nSYNOPSIS\n       od [OPTION]... [FILE]...\n\nDESCRIPTION\n       Write an unambiguous representation of FILE to standard output.\n\n       -v, --output-duplicates\n              do not use * to mark line suppression\n\n       -x     same as -t x2, select hexadecimal 2-byte units\n\n";
        let learned = learn_from("od", manual);
        let hex = learned
            .forms
            .iter()
            .find(|f| f.args == "-x {file}")
            .expect("od -x");
        assert_eq!(hex.summary, "select hexadecimal 2-byte units");
        // A row of a table of ranges is not an option (cut's `-M`).
        let manual = "NAME\n       cut - remove sections from each line of files\n\nSYNOPSIS\n       cut OPTION... [FILE]...\n\nDESCRIPTION\n       Print selected parts of lines from each FILE to standard output.\n\n       N-M    from N'th to M'th (included) byte, character or field\n\n       -M     from first to M'th (included) byte, character or field\n\n";
        assert!(
            !learn_from("cut", manual)
                .forms
                .iter()
                .any(|f| f.sub == "-M")
        );
    }

    /// The last bare word of a synopsis is a value even when the manual's brackets do not balance
    /// (objdump's `[--visualize-jumps[=color|…]` never closes).
    #[test]
    fn test_synopsis_unbalanced_brackets() {
        let manual = "SYNOPSIS\n       objdump [-a|--archive-headers]\n               [--visualize-jumps[=color|=off]\n               [-H|--help]\n               objfile...\n\nDESCRIPTION\n";
        let lines: Vec<&str> = manual.lines().collect();
        assert_eq!(synopsis_forms("objdump", &lines).1[0], vec!["file"]);
    }

    /// A mode that only reads gets its own command; modes that write do not (tar).
    #[test]
    fn test_reading_modes() {
        let manual = "NAME\n       tar - an archiving utility\n\nSYNOPSIS\n   UNIX-style usage\n       tar -c [-f ARCHIVE] [OPTIONS] [FILE...]\n\n       tar -t [-f ARCHIVE] [OPTIONS] [MEMBER...]\n\n       tar -x [-f ARCHIVE] [OPTIONS] [MEMBER...]\n\nDESCRIPTION\n       GNU tar is an archiving program designed to store multiple files.\n\nOPTIONS\n       -c, --create\n              Create a new archive.\n\n       -t, --list\n              List the contents of an archive.  Arguments are optional.\n\n       -x, --extract, --get\n              Extract files from an archive.\n\n       -f, --file=ARCHIVE\n              Use archive file or device ARCHIVE.\n\n";
        let learned = learn_from("tar", manual);
        let args: Vec<&str> = learned.forms.iter().map(|f| f.args.as_str()).collect();
        assert!(args.contains(&"-t -f {file}"), "{args:?}");
        assert!(
            !args
                .iter()
                .any(|a| a.starts_with("-c") || a.starts_with("-x")),
            "{args:?}"
        );
        let list = learned
            .forms
            .iter()
            .find(|f| f.args == "-t -f {file}")
            .unwrap();
        assert_eq!(list.words, "list contents archive {file}");
    }
}
