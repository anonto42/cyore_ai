// Decide: tools look at one step and decide what to do (design.md, decision 7).
//
// Built-in tools claim exact words ("history", "again", …) before the model sees the step; the
// model is the last tool and claims everything else. A tool can only *propose* a command; the
// agent alone checks, shows, confirms and runs it, so no tool can bypass the safety layer.
// Adding a capability = one new `Tool` implementation.

use std::collections::BTreeMap;

use intent::predict::Prediction;

use crate::memory::Memory;
use crate::safety::{WEB_FLAGS, is_domain, private_target_problem};

/// A command a tool wants to run, with the slot values it came from (for the safety check).
#[derive(Debug, Clone, PartialEq)]
pub struct Proposal {
    pub command: String,
    pub slots: BTreeMap<String, String>,
    /// Why this command, shown to the user (e.g. "list_files, confidence 0.97").
    pub why: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Decision {
    /// Just tell the user something.
    Say(String),
    Propose(Proposal),
    /// Change the folder commands run in (`cd`). Runs no program; the agent checks the folder.
    ChangeDir(String),
    /// Save the last command's output to this file (the agent shows it, asks y, never overwrites).
    Save(String),
    /// Write generated content to a file in the current folder (the research graph). The agent
    /// resolves the path, never overwrites (it adds a number), and writes nothing in `--dry-run`.
    WriteFile {
        name: String,
        content: String,
        /// A short description for the message ("12 notes, 8 links").
        summary: String,
    },
    /// Like `Propose`, but the page it fetches becomes a report on `topic` (webtext::make_report).
    Report {
        proposal: Proposal,
        topic: String,
        size: crate::webtext::ReportSize,
        /// Said after the report (e.g. how to teach a tool just read about: `learn`).
        after: Option<String>,
    },
    /// Read about a program at its original source (add-official-sources): `first` (a report of
    /// the homepage its package names, or a web search for its official site, in which the most
    /// likely original is read next), then up to `webtext::MAX_DOC_PAGES` documentation pages
    /// that site links to. Every page is shown and needs y; an n stops. Kept as one note.
    ReadTool {
        tool: String,
        first: Box<Decision>,
    },
    /// Learn a program (`learn tmux`, add-self-learning): first a report from its official site
    /// (`research`, shown, needs y: add-official-sources), then, if `read_manual`, its manual (`man -P cat <tool>`,
    /// shown, needs y); the commands found there are shown and saved as learned forms only after
    /// another y. `note` (installed or not, saved or not) is said before the manual is read.
    /// `then`: the request that led here ("show my tmux sessions"), answered once learned.
    Learn {
        tool: String,
        /// Reading about it first: a `Report` of its official site or a `WebSearch` for it
        /// (`tool_research`).
        research: Option<Box<Decision>>,
        read_manual: bool,
        note: String,
        then: Option<String>,
    },
    /// Read a document into the library (add-document-reading): the file as typed ("guide.pdf",
    /// "~/My Books/a.epub"). The agent finds it, reads it with a command it shows and asks y
    /// for, keeps its sections, and offers the commands it describes as learned forms.
    ReadDocument(String),
    /// Learn what every installed program is for (add-device-knowledge): `man -s 1,8 -k .`,
    /// shown and confirmed, read into the device list (device.rs).
    LearnDevice,
    /// Search through the search backend (add-web-search) instead of Wikipedia: the built-in
    /// DuckDuckGo default, or the API in `CYORE_SEARCH_URL`. The agent shows it, asks `y`, fetches
    /// with `curl`, and shows the results or, when `report`, a report built from them.
    WebSearch {
        query: String,
        report: bool,
        size: crate::webtext::ReportSize,
    },
    /// Several commands for one goal (the GPT's plans, add-tiny-gpt). The agent shows the whole
    /// plan, then checks, shows and confirms each step like any proposal, and stops at the first
    /// step that is refused, blocked or fails.
    Plan {
        intro: String,
        steps: Vec<Proposal>,
    },
    /// Show Cyore's own help: its tools and the requests it knows. The answer to `help` and to
    /// questions such as "what can you do?" (the model's `about_cyore` intent).
    Help,
    Quit,
}

/// A web search or research request becomes a `WebSearch` (handled by the search backend — the
/// built-in DuckDuckGo default, or the one in `CYORE_SEARCH_URL`) unless the user asked for
/// Wikipedia by name, in which case this is `None` and the caller searches Wikipedia.
pub fn web_backend_decision(
    step: &str,
    query: &str,
    report: bool,
    size: crate::webtext::ReportSize,
) -> Option<Decision> {
    let wants_wikipedia = step.to_ascii_lowercase().split_whitespace().any(|w| {
        matches!(
            w.trim_end_matches(['?', '!', '.', ',']),
            "wikipedia" | "wiki"
        )
    });
    // "research tmux": a program installed here is read about at its own source
    // (add-official-sources), not in a summary of the web.
    let program = query.trim().to_ascii_lowercase();
    if report && !wants_wikipedia && !program.contains(' ') && installed_tool(&program) {
        return Some(tool_research(&program));
    }
    (!wants_wikipedia).then(|| Decision::WebSearch {
        query: query.to_string(),
        report,
        size,
    })
}

/// A request with shell syntax (`ls | grep x`, `echo hi > x.txt`, `make && make install`):
/// Cyore runs no shell, so it says so instead of running only part of it (teach-more, from the
/// agent audit: `echo hi | grep h` became `grep -rn h .`). `;` is not here: it separates steps.
pub struct ShellSyntaxTool;

/// Shell operators, as words of their own (or `$(`, a backquote, anywhere).
const SHELL_OPERATORS: &[&str] = &["|", ">", ">>", "<", "&&", "||", "2>", "2>&1", "&>", "|&"];

pub(crate) fn shell_operator(step: &str) -> Option<&'static str> {
    if step.contains("$(") {
        return Some("$(");
    }
    if step.contains('`') {
        return Some("`");
    }
    step.split_whitespace()
        .find_map(|w| SHELL_OPERATORS.iter().find(|op| **op == w).copied())
}

impl Tool for ShellSyntaxTool {
    fn name(&self) -> &str {
        "shell syntax"
    }
    fn help(&self) -> &str {
        "pipes and redirections (|, >, &&) don't work: Cyore runs each command on its own, no shell"
    }
    fn claims(&self, step: &str) -> bool {
        shell_operator(step).is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        let op = shell_operator(step).unwrap_or("|");
        Decision::Say(format!(
            "`{op}` is shell syntax, and Cyore runs no shell: each command runs on its own, so pipes (|), redirections (>, <) and chains (&&) don't work. Ask for one thing at a time, for example: show the files, then save it to files.txt."
        ))
    }
}

/// "copy notes.txt to backup.txt", "remove notes.txt", "format my disk" (teach-more, from the
/// agent audit: the router was unsure and the GPT proposed `exiftool backup.txt`,
/// `cat notes.txt`). Cyore never proposes copying, moving, renaming, deleting or formatting:
/// it says so, and for copy and move points to typing the command, which is still checked.
pub struct ChangeFilesTool;

/// What the request asks to do to files, from its first word ("please" skipped): `Some(true)`
/// for deleting or formatting, `Some(false)` for copying or moving.
fn changes_files(step: &str) -> Option<bool> {
    let words: Vec<String> = step
        .split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| !c.is_alphanumeric())
                .to_lowercase()
        })
        .filter(|w| !w.is_empty())
        .collect();
    let rest = match words.first().map(String::as_str) {
        Some("please" | "can" | "could") => &words[1..],
        _ => &words[..],
    };
    let rest = match rest {
        [you, rest @ ..] if you == "you" => rest,
        _ => rest,
    };
    let (verb, after) = rest.split_first()?;
    // "move to src", "move up", "move into the folder": going somewhere (`cd`), not a file.
    let going = matches!(
        after.first().map(String::as_str),
        Some("to" | "into" | "up" | "back" | "on")
    );
    match verb.as_str() {
        "delete" | "remove" | "erase" | "wipe" | "destroy" | "shred" | "format" | "rm" => {
            Some(true)
        }
        "copy" | "duplicate" | "rename" | "cp" | "mv" => Some(false),
        "move" if !going => Some(false),
        _ => None,
    }
}

impl Tool for ChangeFilesTool {
    fn name(&self) -> &str {
        "change files"
    }
    fn help(&self) -> &str {
        "copying, moving and deleting are yours: Cyore never proposes them (type cp or mv yourself)"
    }
    fn claims(&self, step: &str) -> bool {
        changes_files(step).is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        Decision::Say(match changes_files(step) {
            Some(true) => "I don't delete or format anything: it cannot be undone, so it stays your decision, outside Cyore.".to_string(),
            _ => "I don't copy, move or rename files for you. Type the command yourself, for example `cp notes.txt backup.txt` or `mv old.txt new.txt`: it is still checked and needs your y.".to_string(),
        })
    }
}

pub trait Tool {
    fn name(&self) -> &str;
    /// One line for `help`.
    fn help(&self) -> &str;
    /// Does this tool handle the step (checked in order; the first claim wins)?
    fn claims(&self, step: &str) -> bool;
    fn decide(&self, step: &str, memory: &Memory) -> Decision;
    /// Is `step` on its own a request this tool answers (add-multi-task)? A specific tool that
    /// claims a step is; the model tool asks its brain.
    fn sure(&self, _step: &str) -> bool {
        true
    }
    /// What the model would see of the conversation with the next request (`/context`); only
    /// the model tool says anything.
    fn context_report(&self, _memory: &Memory) -> Option<String> {
        None
    }
}

/// Is the step exactly one of `words` (case-insensitive), with or without trailing `?!.`?
pub(crate) fn is_word(step: &str, words: &[&str]) -> bool {
    let raw = step.trim();
    let bare = raw.trim_end_matches(['?', '!', '.']);
    words
        .iter()
        .any(|w| raw.eq_ignore_ascii_case(w) || bare.eq_ignore_ascii_case(w))
}

pub struct HelpTool {
    /// The overview, built by the agent from all tools' `help` lines.
    pub text: String,
    /// The request kinds the model knows, appended to `help requests`.
    pub kinds: String,
}

impl Tool for HelpTool {
    fn name(&self) -> &str {
        "help"
    }
    fn help(&self) -> &str {
        "help: show this list"
    }
    fn claims(&self, step: &str) -> bool {
        is_word(step, &["help"])
            || crate::help::asked_topic(step).is_some()
            || help_word(step).is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        match crate::help::asked_topic(step) {
            Some(topic) if topic.name == "requests" => {
                Decision::Say(format!("{}\n{}", topic.text, self.kinds))
            }
            Some(topic) => Decision::Say(topic.text.to_string()),
            // `help <something unknown>`: say so, then the overview, which lists the topics.
            None => match help_word(step) {
                // "help me", "help please": the overview.
                Some(word) if matches!(word.as_str(), "me" | "us" | "please" | "pls") => {
                    Decision::Say(self.text.clone())
                }
                Some(word) => Decision::Say(format!(
                    "There is no help topic called \"{word}\".\n{}",
                    self.text
                )),
                None => Decision::Say(self.text.clone()),
            },
        }
    }
}

/// The word in `help <word>` (exactly one word), so an unknown topic gets an answer instead of
/// reaching the model ("help learn" once became `ip link`). "help me find large files" has more
/// words and stays a request.
fn help_word(step: &str) -> Option<String> {
    let rest = after_prefix(step.trim(), "help")?;
    let words: Vec<&str> = rest.split_whitespace().collect();
    match words.as_slice() {
        [word] => Some(word.trim_end_matches(['?', '!', '.']).to_ascii_lowercase()),
        _ => None,
    }
}

pub struct HistoryTool;

impl Tool for HistoryTool {
    fn name(&self) -> &str {
        "history"
    }
    fn help(&self) -> &str {
        "history: list the recent commands and what happened to each"
    }
    fn claims(&self, step: &str) -> bool {
        is_word(step, &["history"])
    }
    fn decide(&self, _: &str, memory: &Memory) -> Decision {
        if memory.is_empty() {
            return Decision::Say("No commands yet.".to_string());
        }
        let lines: Vec<String> = memory
            .entries()
            .enumerate()
            .map(|(i, e)| {
                let command = crate::quoting::display(&e.command);
                format!("{:>3}. {command}   ({})", i + 1, e.outcome)
            })
            .collect();
        Decision::Say(lines.join("\n"))
    }
}

pub struct AgainTool;

impl Tool for AgainTool {
    fn name(&self) -> &str {
        "again"
    }
    fn help(&self) -> &str {
        "again: propose the last command again (you still confirm it)"
    }
    fn claims(&self, step: &str) -> bool {
        is_word(step, &["again", "repeat", "!!"])
    }
    fn decide(&self, _: &str, memory: &Memory) -> Decision {
        match memory.last() {
            Some(e) => Decision::Propose(Proposal {
                command: e.command.clone(),
                slots: e.slots.clone(),
                why: "repeating the last command".to_string(),
            }),
            None => Decision::Say("There is no previous command to repeat.".to_string()),
        }
    }
}

/// `filter <word>` (or `| grep <word>`): the lines of the last command's output that contain the
/// word, ignoring case; `filter -v <word>` the lines that do not. Like a shell pipe into grep,
/// but on output Cyore already has, so it runs nothing and needs no `y`.
pub struct FilterTool;

impl FilterTool {
    /// (keep matching lines?, the word) if this step is a filter.
    fn parse(step: &str) -> Option<(bool, &str)> {
        let step = step.trim();
        let rest = after_prefix(step, "filter").or_else(|| after_prefix(step, "| grep"))?;
        match rest.strip_prefix("-v ") {
            Some(word) => Some((false, word.trim())),
            None => Some((true, rest)),
        }
    }
}

impl Tool for FilterTool {
    fn name(&self) -> &str {
        "filter"
    }
    fn help(&self) -> &str {
        "filter <word> (or | grep <word>; filter -v <word> to drop): lines of the last output with that word"
    }
    fn claims(&self, step: &str) -> bool {
        Self::parse(step).is_some()
    }
    fn decide(&self, step: &str, memory: &Memory) -> Decision {
        let Some((keep, word)) = Self::parse(step).filter(|(_, w)| !w.is_empty()) else {
            return Decision::Say(
                "Usage: filter <word>, e.g. run ps aux, then filter firefox. filter -v <word> drops lines.".to_string(),
            );
        };
        let output = memory.last_output();
        if output.trim().is_empty() {
            return Decision::Say(
                "There is no output to filter yet: run a command first.".to_string(),
            );
        }
        let needle = word.to_lowercase();
        let lines: Vec<&str> = output
            .lines()
            .filter(|l| l.to_lowercase().contains(&needle) == keep)
            .collect();
        let total = output.lines().count();
        let how = if keep { "contain" } else { "do not contain" };
        Decision::Say(if lines.is_empty() {
            format!("None of the {total} lines {how} \"{word}\".")
        } else {
            format!(
                "{} of {total} lines {how} \"{word}\":\n{}",
                lines.len(),
                lines.join("\n")
            )
        })
    }
}

/// `fix` (or `fix it`): after a command failed because a file or folder name was wrong, propose
/// it again with the name that exists, if there is exactly one close name (one letter off, or
/// only the case differs) in that folder. Like thefuck, but it only proposes: `y` as always.
pub struct FixTool;

impl FixTool {
    /// The existing name in `dir` closest to `name`, if exactly one is close.
    fn closest(dir: &std::path::Path, name: &str) -> Option<String> {
        let entries = std::fs::read_dir(dir).ok()?;
        let mut close = entries
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .filter(|n| n.eq_ignore_ascii_case(name) || crate::typo::one_edit(name, n));
        let first = close.next()?;
        close.next().is_none().then_some(first)
    }
}

impl Tool for FixTool {
    fn name(&self) -> &str {
        "fix"
    }
    fn help(&self) -> &str {
        "fix: after a command failed on a wrong file or folder name, propose it with the right one"
    }
    fn claims(&self, step: &str) -> bool {
        is_word(step, &["fix", "fix it", "fix that", "fix this"])
    }
    fn decide(&self, _: &str, memory: &Memory) -> Decision {
        use crate::memory::Outcome;
        let Some(last) = memory.last() else {
            return Decision::Say("There is nothing to fix yet: no command has run.".to_string());
        };
        match last.outcome {
            Outcome::Ran(Some(0)) => {
                return Decision::Say(
                    "The last command worked; there is nothing to fix.".to_string(),
                );
            }
            Outcome::Declined | Outcome::DryRun => {
                return Decision::Say(
                    "The last command did not run, so there is nothing to fix.".to_string(),
                );
            }
            _ => {}
        }
        let Some(cwd) = memory.last_cwd() else {
            return Decision::Say("I don't know where the last command ran.".to_string());
        };
        let words: Vec<&str> = last.command.split_whitespace().collect();
        for (i, word) in words.iter().enumerate().skip(1) {
            if word.starts_with('-')
                || word.starts_with('~')
                || word.contains(crate::safety::ARG_SPACE)
            {
                continue;
            }
            let path = cwd.join(word);
            if path.exists() {
                continue;
            }
            let (Some(parent), Some(name)) =
                (path.parent(), path.file_name().and_then(|n| n.to_str()))
            else {
                continue;
            };
            if let Some(found) = Self::closest(parent, name) {
                let fixed_word = match word.rsplit_once('/') {
                    Some((dir, _)) => format!("{dir}/{found}"),
                    None => found.clone(),
                };
                let mut fixed: Vec<String> = words.iter().map(|w| w.to_string()).collect();
                fixed[i] = fixed_word.clone();
                let slots = last
                    .slots
                    .iter()
                    .map(|(k, v)| {
                        (
                            k.clone(),
                            if v == word {
                                fixed_word.clone()
                            } else {
                                v.clone()
                            },
                        )
                    })
                    .collect();
                return Decision::Propose(Proposal {
                    command: fixed.join(" "),
                    slots,
                    why: format!("fix: \"{word}\" does not exist, \"{fixed_word}\" does"),
                });
            }
        }
        let hint = memory
            .last_output()
            .lines()
            .find(|l| !l.trim().is_empty())
            .map(|l| format!(" It said: {}", l.trim()))
            .unwrap_or_default();
        Decision::Say(format!(
            "I don't see a wrong file or folder name to fix in `{}`.{hint}",
            crate::quoting::display(&last.command)
        ))
    }
}

/// The topic of a report request, if `step` is one (add-web-report):
///   give me a report about X · write a report on X · make a short report of X · report on X
///   search about X and give me a report · look up X and write a report · research X
/// A quoted topic may have spaces ("search about 'rust programming' and give me a report").
pub fn report_topic(step: &str) -> Option<String> {
    let quoted = crate::quoting::extract(step).ok()?;
    let text = quoted.text.trim().trim_end_matches(['?', '!', '.']);
    let lower = text.to_ascii_lowercase();
    let words: Vec<&str> = text.split_whitespace().collect();
    let lowers: Vec<&str> = lower.split_whitespace().collect();
    // "… report about X" / "report on X": the topic is after "report <about|on|of|for>". Only
    // "report": "a summary of HEAD" is the last git commit, not a report.
    let after_report = lowers.iter().position(|w| *w == "report").and_then(|i| {
        matches!(
            lowers.get(i + 1),
            Some(&("about" | "on" | "of" | "for" | "regarding"))
        )
        .then_some(i + 2)
    });
    let topic_words: Vec<&str> = if let Some(start) = after_report {
        // Only when the sentence is about making one: "give/make/write/… (me) (a) report".
        let asks = lowers[..start].iter().any(|w| {
            matches!(
                *w,
                "give"
                    | "make"
                    | "write"
                    | "create"
                    | "prepare"
                    | "get"
                    | "need"
                    | "want"
                    | "report"
            )
        });
        if !asks {
            return None;
        }
        words[start..].to_vec()
    } else if let Some(rest) = ["research", "do research on", "do some research on"]
        .iter()
        .find_map(|p| after_prefix(text, p))
    {
        // "research about facebook": the topic is "facebook", not "about facebook".
        let mut rest: Vec<&str> = rest.split_whitespace().collect();
        if rest.len() > 1
            && matches!(
                rest[0].to_ascii_lowercase().as_str(),
                "about" | "on" | "into" | "of"
            )
        {
            rest.remove(0);
        }
        rest
    } else {
        // "search about X and give me a report", "look up X and write a report on it".
        let verb = [
            "search about",
            "search for",
            "search on",
            "search",
            "look up",
            "find out about",
            "find info on",
            "find information about",
        ]
        .iter()
        .find_map(|p| after_prefix(text, p))?;
        let rest: Vec<&str> = verb.split_whitespace().collect();
        let and = rest.iter().position(|w| w.eq_ignore_ascii_case("and"))?;
        let tail = rest[and + 1..].join(" ").to_ascii_lowercase();
        if !tail.contains("report") && !tail.contains("summarize") {
            return None;
        }
        rest[..and].to_vec()
    };
    // Put quoted values back, drop "the web" style words and politeness at the end.
    let real = |w: &str| {
        quoted
            .values
            .iter()
            .find(|(stand_in, _)| stand_in == w)
            .map_or(w.to_string(), |(_, v)| v.clone())
    };
    let mut topic: Vec<String> = topic_words.iter().map(|w| real(w)).collect();
    while topic.last().is_some_and(|w| {
        matches!(
            w.to_ascii_lowercase().as_str(),
            "please" | "for" | "me" | "now" | "online" | "web"
        )
    }) {
        topic.pop();
    }
    if topic
        .first()
        .is_some_and(|w| w.eq_ignore_ascii_case("the") && topic.len() > 1)
    {
        // keep "the Beatles" but drop "the" before ordinary words? keep it: Wikipedia handles it.
    }
    // "the tmux tool that you have to use …" → "tmux" (research.rs).
    let topic = crate::research::clean_topic(&topic.join(" "));
    (!topic.is_empty() && !matches!(topic.to_ascii_lowercase().as_str(), "it" | "this" | "that"))
        .then_some(topic)
}

/// How long a report was asked to be: "a short/brief/quick report", "a detailed/long/full/complete/
/// in-depth report", "deep research"; otherwise normal.
pub fn report_size(step: &str) -> crate::webtext::ReportSize {
    use crate::webtext::ReportSize;
    let lower = step.to_ascii_lowercase();
    let words: Vec<&str> = lower.split_whitespace().collect();
    let before_report = words
        .iter()
        .position(|w| *w == "report" || *w == "research")
        .map_or(&words[..], |i| &words[..i]);
    if before_report
        .iter()
        .any(|w| matches!(*w, "short" | "brief" | "quick" | "small" | "tiny"))
    {
        ReportSize::Short
    } else if before_report.iter().any(|w| {
        matches!(
            *w,
            "detailed" | "long" | "full" | "complete" | "in-depth" | "deep" | "thorough" | "big"
        )
    }) {
        ReportSize::Detailed
    } else {
        ReportSize::Normal
    }
}

/// "give me a report about X": fetch the Wikipedia article (Lightpanda, shown and confirmed like
/// any web search) and present it as a report made by Cyore's own summary (webtext.rs).
pub struct ReportTool;

impl Tool for ReportTool {
    fn name(&self) -> &str {
        "report"
    }
    fn help(&self) -> &str {
        "give me a report about <topic>: a Wikipedia article as a short report (summary, key facts, sections)"
    }
    fn claims(&self, step: &str) -> bool {
        report_topic(step).is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        let Some(topic) = report_topic(step) else {
            return Decision::Say("Usage: give me a report about <topic>".to_string());
        };
        if let Some(decision) = web_backend_decision(step, &topic, true, report_size(step)) {
            return decision;
        }
        match WebTool::search(&topic, format!("report on \"{topic}\" from Wikipedia")) {
            Decision::Propose(proposal) => Decision::Report {
                proposal,
                topic,
                size: report_size(step),
                after: None,
            },
            other => other,
        }
    }
}

/// The file in "save it to report.txt", "save the report as notes.md", "save to out.txt",
/// "save that in ~/notes/today.txt" (a quoted name may have spaces).
pub fn save_target(step: &str) -> Option<String> {
    let rest = after_prefix(step.trim(), "save")?;
    let quoted = crate::quoting::extract(rest).ok()?;
    let mut words: Vec<&str> = quoted.text.split_whitespace().collect();
    // "save [it|that|this|the report|the output|the result|this report] [to|in|as|into] FILE"
    let objects = [
        "it", "that", "this", "the", "report", "output", "result", "results", "page", "answer",
    ];
    while words.len() > 1 && objects.contains(&words[0].to_ascii_lowercase().as_str()) {
        words.remove(0);
    }
    if words.len() > 1
        && matches!(
            words[0].to_ascii_lowercase().as_str(),
            "to" | "in" | "as" | "into"
        )
    {
        words.remove(0);
    }
    let [file] = words.as_slice() else {
        return None;
    };
    let file = quoted
        .values
        .iter()
        .find(|(stand_in, _)| stand_in == file)
        .map_or(file.to_string(), |(_, v)| v.clone());
    // A file name, not an English word: it has a dot (notes.txt) or a folder (~/notes/x).
    (file.contains('.') || file.contains('/')).then_some(file)
}

/// "save it to report.txt": write what the last command printed (a report, a listing) to a new
/// file. Cyore writes it itself (no program runs); the agent shows it and asks y, refuses system
/// folders, and never overwrites a file that exists.
pub struct SaveTool;

impl Tool for SaveTool {
    fn name(&self) -> &str {
        "save"
    }
    fn help(&self) -> &str {
        "save it to <file>: write the last output (a report, a listing) to a new file; never overwrites"
    }
    fn claims(&self, step: &str) -> bool {
        save_target(step).is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        match save_target(step) {
            Some(file) => Decision::Save(file),
            None => {
                Decision::Say("Usage: save it to <file>, e.g. save it to report.txt".to_string())
            }
        }
    }
}

/// Greetings and thanks are conversation, never a command: the joint model once read "hi there"
/// as `git branch` (0.84). Cyore answers them itself.
pub struct GreetingTool;

const GREETINGS: &[&str] = &[
    "hi",
    "hello",
    "hey",
    "hi there",
    "hello there",
    "hey there",
    "yo",
    "hiya",
    "good morning",
    "good afternoon",
    "good evening",
    "thanks",
    "thank you",
    "thanks a lot",
    "thank you so much",
    "cheers",
    "ok thanks",
    "how are you",
    "how are you doing",
];

impl Tool for GreetingTool {
    fn name(&self) -> &str {
        "greeting"
    }
    fn help(&self) -> &str {
        "hi / thanks: say hello"
    }
    fn claims(&self, step: &str) -> bool {
        let step = step.trim().trim_end_matches([',', '!', '.', '?']);
        let step = step.trim_end_matches(" cyore").trim_end_matches(',');
        is_word(step, GREETINGS)
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        let lower = step.to_ascii_lowercase();
        Decision::Say(
            if lower.contains("thank") || lower.contains("cheers") {
                "You're welcome! Anything else?"
            } else if lower.contains("how are you") {
                "I'm fine, thanks! Tell me what you want to do in the terminal, or type help."
            } else {
                "Hello! I turn plain English into terminal commands: try \"how much disk space is left\" or \"show the files in src\", or type help."
            }
            .to_string(),
        )
    }
}

/// Openings of a follow-up that reuses the last command with a new value.
const FOLLOW_UP_STARTS: &[&str] = &[
    "now do the same for",
    "now do the same in",
    "now the same for",
    "now the same in",
    "do the same for",
    "do the same in",
    "do the same with",
    "the same for",
    "the same in",
    "same for",
    "same in",
    "same with",
    "and the same for",
    "now for",
    "again for",
    "again in",
    "again with",
    "what about",
    "how about",
    "and for",
    "and in",
    "now in",
];

/// The new value in a follow-up ("now the same for docs" → `docs`), if `step` is one: one value
/// after the opening (a quoted value may have spaces).
pub fn follow_up_value(step: &str) -> Option<String> {
    let step = step.trim().trim_end_matches(['?', '!', '.']);
    let rest = FOLLOW_UP_STARTS
        .iter()
        .find_map(|start| after_prefix(step, start))?;
    let quoted = crate::quoting::extract(rest).ok()?;
    let words: Vec<&str> = quoted.text.split_whitespace().collect();
    let [word] = words.as_slice() else {
        return None;
    };
    let value = quoted
        .values
        .iter()
        .find(|(stand_in, _)| stand_in == word)
        .map_or(word.to_string(), |(_, v)| v.clone());
    // "what about it" / "how about now" are not values.
    let lower = value.to_ascii_lowercase();
    (!FUNCTION_WORDS.contains(&lower.as_str()) && lower != "that").then_some(value)
}

/// "now the same for docs", "what about src?": the last command again with a new value. The
/// value replaces the slot that fits it (a file name for a `file`, otherwise the folder or the
/// only value); for a typed command without slots, its last argument. Cyore's own memory of the
/// conversation, no AI: it only proposes, and `y` is needed as always.
pub struct FollowUpTool;

impl Tool for FollowUpTool {
    fn name(&self) -> &str {
        "follow-up"
    }
    fn help(&self) -> &str {
        "now the same for <x> / what about <x>: the last command again with a new folder, file or word"
    }
    fn claims(&self, step: &str) -> bool {
        follow_up_value(step).is_some()
    }
    fn decide(&self, step: &str, memory: &Memory) -> Decision {
        let Some(value) = follow_up_value(step) else {
            return Decision::Say("Usage: now the same for <folder or file>".to_string());
        };
        let Some(last) = memory.last() else {
            return Decision::Say(
                "There is no earlier command to do the same with yet.".to_string(),
            );
        };
        let looks_like_file = value.rsplit_once('.').is_some_and(|(name, ext)| {
            !name.is_empty() && ext.chars().all(|c| c.is_ascii_alphanumeric())
        });
        // Which slot gets the new value: a file name goes to `file`, anything else to `dir`,
        // else the only slot there is.
        let slot = if looks_like_file && last.slots.contains_key("file") {
            Some("file")
        } else if last.slots.contains_key("dir") && !looks_like_file {
            Some("dir")
        } else if last.slots.len() == 1 {
            last.slots.keys().next().map(String::as_str)
        } else {
            None
        };
        let spaced = value.replace(' ', &crate::safety::ARG_SPACE.to_string());
        let mut words: Vec<String> = last.command.split_whitespace().map(String::from).collect();
        let mut slots = last.slots.clone();
        match slot {
            Some(slot) => {
                let old = last.slots[slot].replace(' ', &crate::safety::ARG_SPACE.to_string());
                match words.iter().rposition(|w| *w == old) {
                    Some(i) => words[i] = spaced,
                    None => {
                        return Decision::Say(format!(
                            "I can't find the {slot} to change in `{}`.",
                            crate::quoting::display(&last.command)
                        ));
                    }
                }
                slots.insert(slot.to_string(), value.clone());
            }
            // No slot: a typed command, or a model command with its default value left out
            // (`ls -la` for "show the files"): change or add the last argument.
            None if last.slots.is_empty() => {
                match words
                    .iter()
                    .rposition(|w| !w.starts_with('-'))
                    .filter(|&i| i > 0)
                {
                    Some(i)
                        if words.len() > 1
                            && i == words.len() - 1
                            && !is_subcommand(&words[0], &words[i]) =>
                    {
                        words[i] = spaced
                    }
                    _ => words.push(spaced),
                }
            }
            None => {
                return Decision::Say(format!(
                    "`{}` has several values; say which, e.g. type the whole request again.",
                    crate::quoting::display(&last.command)
                ));
            }
        }
        Decision::Propose(Proposal {
            command: words.join(" "),
            slots,
            why: format!("the same as before, with {value}"),
        })
    }
}

/// A change to the last command's options (add-refine-follow-ups).
#[derive(Debug, PartialEq)]
enum Refinement {
    SortBy(&'static str),
    /// More (`Some(2.0)`), fewer (`Some(0.5)`), or exactly this many lines.
    Lines(Option<f64>, Option<u32>),
    OnlyBig,
    Hidden,
    Reverse,
    Recursive,
}

/// What a follow-up wants changed, if `step` is one that clearly refers to the last result.
fn refinement(step: &str) -> Option<Refinement> {
    let lower = step
        .trim()
        .trim_end_matches(['?', '!', '.'])
        .to_ascii_lowercase();
    let lower = lower
        .strip_prefix("now ")
        .unwrap_or(&lower)
        .trim_end_matches(" please")
        .to_string();
    let words: Vec<&str> = lower.split_whitespace().collect();
    let it = |w: &str| matches!(w, "it" | "them" | "that" | "those" | "these" | "this");
    match words.as_slice() {
        ["sort", pronoun, "by", key] if it(pronoun) => match *key {
            "size" => Some(Refinement::SortBy("size")),
            "time" | "date" | "age" => Some(Refinement::SortBy("time")),
            "name" => Some(Refinement::SortBy("name")),
            _ => None,
        },
        // "show more" alone, or with "lines"/"results": "show more files in src" is a new request.
        ["show" | "give", "me", "more"]
        | ["show" | "give", "me", "more", "lines" | "results"]
        | ["show", "more"]
        | ["show", "more", "lines" | "results"]
        | ["more", "lines"]
        | ["more"] => Some(Refinement::Lines(Some(2.0), None)),
        ["show" | "give", "me", "fewer" | "less"]
        | ["show" | "give", "me", "fewer" | "less", "lines" | "results"]
        | ["show", "fewer" | "less"]
        | ["show", "fewer" | "less", "lines" | "results"]
        | ["fewer", "lines"] => Some(Refinement::Lines(Some(0.5), None)),
        ["show", n, "lines"] | ["show", "me", n, "lines"] => {
            n.parse().ok().map(|n| Refinement::Lines(None, Some(n)))
        }
        ["only", "the", size, "ones" | "files"] | ["only", size, "ones" | "files"]
            if matches!(*size, "big" | "biggest" | "large" | "largest" | "huge") =>
        {
            Some(Refinement::OnlyBig)
        }
        ["with" | "including" | "include", "hidden", "files" | "ones"]
        | [
            "with" | "including" | "include",
            "the",
            "hidden",
            "files" | "ones",
        ]
        | ["show", "hidden", "files" | "ones", "too"] => Some(Refinement::Hidden),
        ["reverse", pronoun] if it(pronoun) => Some(Refinement::Reverse),
        ["reverse", "the", "order"] => Some(Refinement::Reverse),
        ["do", pronoun, "recursively"] if it(pronoun) => Some(Refinement::Recursive),
        ["recursively"] | ["in", "subfolders", "too"] | ["including", "subfolders"] => {
            Some(Refinement::Recursive)
        }
        _ => None,
    }
}

/// The last command changed as asked, and a few words saying how; `None` if it does not apply.
fn refine(command: &str, change: &Refinement) -> Option<(String, &'static str)> {
    let mut words: Vec<String> = command.split_whitespace().map(String::from).collect();
    let program = words.first()?.clone();
    // The value arguments (not options): for `ls -la src`, `src`.
    let values: Vec<String> = words[1..]
        .iter()
        .filter(|w| !w.starts_with('-'))
        .cloned()
        .collect();
    // ls options as one set of letters ("-la" + "-h" → "lah").
    let ls_flags = |words: &[String]| -> String {
        words[1..]
            .iter()
            .filter(|w| w.starts_with('-') && !w.starts_with("--"))
            .flat_map(|w| w[1..].chars())
            .collect()
    };
    let ls_with = |flags: String| -> String {
        let mut line = format!("ls -{flags}");
        for v in &values {
            line.push(' ');
            line.push_str(v);
        }
        line
    };
    match (program.as_str(), change) {
        ("ls", Refinement::SortBy(key)) => {
            let base: String = ls_flags(&words)
                .chars()
                .filter(|c| !"StrX".contains(*c))
                .collect();
            let base = if base.contains('l') {
                base
            } else {
                format!("l{base}")
            };
            let (flags, how) = match *key {
                "size" => (format!("{base}hS").replace("hh", "h"), "sorted by size"),
                "time" => (format!("{base}t"), "sorted by time, newest first"),
                _ => (base, "sorted by name"),
            };
            Some((ls_with(dedup(&flags)), how))
        }
        ("ls", Refinement::Hidden) => Some((
            ls_with(dedup(&format!("{}a", ls_flags(&words)))),
            "with hidden files",
        )),
        ("ls", Refinement::Reverse) => Some((
            ls_with(dedup(&format!("{}r", ls_flags(&words)))),
            "in reverse order",
        )),
        ("ls", Refinement::Recursive) => Some((
            ls_with(dedup(&format!("{}R", ls_flags(&words)))),
            "with subfolders",
        )),
        ("ls" | "find", Refinement::OnlyBig) => {
            let dir = if program == "ls" {
                values.first().cloned().unwrap_or_else(|| ".".to_string())
            } else {
                values.first().cloned().unwrap_or_else(|| ".".to_string())
            };
            Some((
                format!("find {dir} -type f -size +100M"),
                "only files over 100 MB",
            ))
        }
        (_, Refinement::Lines(factor, exact)) => {
            // The number after -n (head, tail, git log) or -c (ping).
            let flag = if program == "ping" { "-c" } else { "-n" };
            let i = words.iter().position(|w| w == flag)?;
            let old: u32 = words.get(i + 1)?.parse().ok()?;
            let new = match (factor, exact) {
                (_, Some(n)) => *n,
                (Some(f), None) => ((old as f64 * f).round() as u32).max(1),
                (None, None) => old,
            };
            words[i + 1] = new.to_string();
            let how = if new > old { "more" } else { "fewer" };
            Some((words.join(" "), how))
        }
        _ => None,
    }
}

/// Letters in order, each once ("lalh" → "lah").
fn dedup(flags: &str) -> String {
    let mut seen = String::new();
    for c in flags.chars() {
        if !seen.contains(c) {
            seen.push(c);
        }
    }
    seen
}

/// "sort it by size", "show more", "only the big ones", "with hidden files", "reverse it", "do it
/// recursively": the last command with its options changed. Cyore's own rules on its own memory;
/// only phrases that clearly refer to the last result are claimed ("sort by size" alone still
/// goes to the model). Proposed, checked and confirmed like everything else.
pub struct RefineTool;

impl Tool for RefineTool {
    fn name(&self) -> &str {
        "refine"
    }
    fn help(&self) -> &str {
        "sort it by size / show more / only the big ones / with hidden files: change the last command"
    }
    fn claims(&self, step: &str) -> bool {
        refinement(step).is_some()
    }
    fn decide(&self, step: &str, memory: &Memory) -> Decision {
        let (Some(change), Some(last)) = (refinement(step), memory.last()) else {
            return Decision::Say("There is no earlier command to change yet.".to_string());
        };
        match refine(&last.command, &change) {
            Some((command, how)) => Decision::Propose(Proposal {
                command,
                slots: last.slots.clone(),
                why: format!("the same as before, {how}"),
            }),
            None => Decision::Say(format!(
                "I can't do that with `{}`.",
                crate::quoting::display(&last.command)
            )),
        }
    }
}

/// Is `word` a subcommand of `program` (`git status`), not a value?
fn is_subcommand(program: &str, word: &str) -> bool {
    SUBCOMMANDS
        .iter()
        .any(|(p, subs)| *p == program && subs.contains(&word))
}

pub struct QuitTool;

impl Tool for QuitTool {
    fn name(&self) -> &str {
        "quit"
    }
    fn help(&self) -> &str {
        "quit (or exit): leave Cyore"
    }
    fn claims(&self, step: &str) -> bool {
        is_word(step, &["quit", "exit", "bye"])
    }
    fn decide(&self, _: &str, _: &Memory) -> Decision {
        Decision::Quit
    }
}

const CD_USAGE: &str =
    "Usage: cd <folder>, e.g. cd src, cd .., cd ~, cd - (the previous folder) or cd \"My Files\"";

/// `cd <folder>`: change the folder later commands run in (add-shell-mode). It runs no program,
/// so it needs no `y`; the agent resolves and checks the folder (`Decision::ChangeDir`).
pub struct CdTool;

impl Tool for CdTool {
    fn name(&self) -> &str {
        "cd"
    }
    fn help(&self) -> &str {
        "cd <folder>: change the folder commands run in (runs nothing, so no y)"
    }
    fn claims(&self, step: &str) -> bool {
        step.split_whitespace()
            .next()
            .is_some_and(|w| w.eq_ignore_ascii_case("cd"))
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        let rest = step.trim()[2..].trim();
        if rest.is_empty() {
            return Decision::ChangeDir("~".to_string());
        }
        // `cd "My Files"`: one quoted value is one folder name, spaces and all.
        match crate::quoting::extract(rest) {
            Ok(q) if q.text.split_whitespace().count() == 1 => {
                let folder = match q.values.first() {
                    Some((_, value)) => value.clone(),
                    None => q.text,
                };
                Decision::ChangeDir(folder)
            }
            Ok(_) => Decision::Say(format!(
                "cd takes one folder; put a name with spaces in quotes. {CD_USAGE}"
            )),
            Err(e) => Decision::Say(format!("I can't read that: {e}.")),
        }
    }
}

/// Words that mark a step as an English sentence rather than a typed command, even when it
/// starts with a program's name: "who is logged in", "which files changed lately". The catalog
/// test below proves that, with these lists, no dataset sentence is taken from the model and
/// turned into a *different* program.
const FUNCTION_WORDS: &[&str] = &[
    "a", "about", "all", "am", "an", "any", "are", "as", "at", "every", "inside", "under", "be",
    "by", "can", "could", "did", "do", "does", "for", "from", "here", "how", "i", "im", "in",
    "into", "is", "it", "me", "my", "now", "of", "on", "please", "should", "that", "the", "there",
    "these", "this", "those", "to", "was", "what", "when", "where", "which", "who", "why", "will",
    "with", "would", "you", "your",
];

/// Content words the dataset puts right after a program name ("find nano binary", "free disk
/// space", "who owns app.log"). Not checked after `git`, whose subcommands they could be
/// (`git branch`).
const DATASET_WORDS: &[&str] = &[
    // git questions that start with "who"/"which" (add-more-intents): "who edited notes.txt",
    // "which commits touched x", "which versions were tagged".
    "commits",
    "edited",
    "modified",
    "touched",
    "versions",
    "tagged",
    "released",
    // Inspection requests that start with a program's name (add-inspection-tools): "which
    // camera took photo.jpg", "list readable text inside a.out", "last commit details".
    // Exploit searches that start with "which"/"what" (add-searchsploit): "which exploits
    // affect apache", "which exploits match CVE-...".
    "exploits",
    "exploit",
    "camera",
    "took",
    "shot",
    "made",
    "readable",
    "printable",
    "plain",
    "commit",
    "run",
    "app",
    "binary",
    "branch",
    "changed",
    "contain",
    "containing",
    "contains",
    "disk",
    "drive",
    "files",
    "hosts",
    "lately",
    "mention",
    "mentions",
    "most",
    "owns",
    "process",
    "processes",
    "server",
    "space",
    "uses",
];

/// Subcommands that make a line look like a command, not English ("gitt status").
const SUBCOMMANDS: &[(&str, &[&str])] = &[
    (
        "git",
        &[
            "status", "log", "diff", "add", "commit", "push", "pull", "clone", "branch",
            "checkout", "fetch", "show", "stash", "tag", "remote", "init", "merge", "switch",
        ],
    ),
    (
        "cargo",
        &[
            "build", "test", "run", "check", "fmt", "clippy", "doc", "new", "init",
        ],
    ),
];

/// Do these arguments look like a command's (an option, a path, or a known subcommand of
/// `program`) rather than English words?
fn command_like(program: &str, args: &[&str]) -> bool {
    args.iter().any(|a| {
        a.starts_with('-')
            || a.contains(['/', '.', '~', '*'])
            || SUBCOMMANDS
                .iter()
                .any(|(p, subs)| *p == program && subs.contains(a))
    })
}

/// The allowed program a mistyped name was meant to be, if it is exactly one: `gti` → `git`,
/// `sl` → `ls`, `gitt status` → `git status` (one letter added, dropped, changed, or two
/// neighbours swapped). English is full of words one letter from a program ("get" → git, "cpu"
/// → cp, "my" → mv), so a name is only corrected when its letters are swapped, or when the
/// arguments look like a command's (`command_like`).
pub fn corrected_program(word: &str, args: &[&str]) -> Option<&'static str> {
    use crate::safety::{ALLOWLIST, WINDOWS_PROGRAMS};
    if word.len() < 2
        || !word
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    {
        return None;
    }
    // Everyday verbs one letter from a program: "list ~/notes" means ls, never `last`.
    if ALLOWLIST.contains(&word) || ["list", "lost"].contains(&word) {
        return None;
    }
    let swapped = |p: &str| {
        let (a, b): (Vec<char>, Vec<char>) = (word.chars().collect(), p.chars().collect());
        a.len() == b.len() && {
            let diff: Vec<usize> = (0..a.len()).filter(|&i| a[i] != b[i]).collect();
            diff.len() == 2
                && diff[1] == diff[0] + 1
                && a[diff[0]] == b[diff[1]]
                && a[diff[1]] == b[diff[0]]
        }
    };
    let mut found = ALLOWLIST
        .iter()
        .filter(|p| !WINDOWS_PROGRAMS.contains(p) && **p != "lightpanda")
        // Swapped letters ("gti") are always a typo; otherwise, like typo.rs, the first letter
        // must match ("read" is not a typo of "head").
        .filter(|p| {
            crate::typo::one_edit(word, p)
                && (swapped(p)
                    || (word.len() >= 3
                        && p.as_bytes()[0] == word.as_bytes()[0]
                        && command_like(p, args)))
        });
    let first = *found.next()?;
    found.next().is_none().then_some(first)
}

/// Does `step` look like a command the user typed, rather than an English request?
///
/// - the first word is exactly (lowercase, as a shell needs it) an allowlisted program, or a
///   blocked one, so `rm -rf x` is refused by the safety check instead of guessed at;
/// - it does not end like a sentence (`?`, `!`, or a `.` that is not part of a path like `..`);
/// - no later word is an English word (`FUNCTION_WORDS`, and `DATASET_WORDS` except after
///   `git`). Quoted values are set aside first, so `git commit -m "fix the bug"` is a command;
/// - or the first word is a mistyped allowed program (`corrected_program`).
pub fn looks_like_command(step: &str) -> bool {
    let Ok(quoted) = crate::quoting::extract(step) else {
        return false;
    };
    let words: Vec<&str> = quoted.text.split_whitespace().collect();
    let Some((&program, args)) = words.split_first() else {
        return false;
    };
    use crate::safety::{ALLOWLIST, BLOCKED_PROGRAMS, WINDOWS_PROGRAMS};
    // Windows programs only count on Windows: on Linux, "nslookup google.com" is a request the
    // model turns into `getent hosts google.com`.
    let windows_only = WINDOWS_PROGRAMS.contains(&program) && !cfg!(windows);
    // A program given by path (`./target/dist/cyore`, `/usr/bin/ls`) is always typed, never
    // English. The model would guess at it (it once proposed `mkdir -p ./target/dist/cyore`);
    // the safety check refuses it by name instead, because only bare allowlisted names run.
    // `cyore` itself is claimed too, to say "you are already in Cyore".
    let path = program.contains('/') || program == "cyore";
    let known = path
        || (ALLOWLIST.contains(&program) && !windows_only)
        || BLOCKED_PROGRAMS.contains(&program)
        || corrected_program(program, args).is_some();
    let last = words[words.len() - 1];
    let sentence_end = last.ends_with(['?', '!'])
        || (last.ends_with('.') && !last.chars().all(|c| c == '.') && !last.ends_with("/."));
    let english = |w: &&str| {
        let w = w.to_ascii_lowercase();
        // A contraction ("i'm", "don't", "what's") is English: in a typed command an unquoted
        // apostrophe would open a quote that never closes. "which os i'm using" was run as
        // `which os i'm using` (fix-tablet-findings).
        let contraction = w
            .split_once('\'')
            .is_some_and(|(a, b)| !a.is_empty() && !b.is_empty());
        contraction
            || FUNCTION_WORDS.contains(&w.as_str())
            || (program != "git" && DATASET_WORDS.contains(&w.as_str()))
    };
    // A blocked program with nothing but options, paths or "now" after it (`shutdown now`,
    // `mkfs.ext4 /dev/sda1`) is typed: refused by name, never guessed at (add-scenarios: the
    // model proposed `touch shutdown` and `lynis audit system`).
    let blocked = BLOCKED_PROGRAMS.contains(&program) || program.starts_with("mkfs.");
    if blocked
        && !sentence_end
        && args
            .iter()
            .all(|a| looks_typed(a) || a.eq_ignore_ascii_case("now"))
    {
        return true;
    }
    // An installed program that is not on the allowlist, with command syntax after it
    // (`python3 -c print(1)`, `chmod 777 /`): typed, so the safety check refuses it by name
    // instead of the model guessing (it proposed `tail -n 20 print(1`).
    let installed = !known
        && program
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '_' | '.'))
        && !FUNCTION_WORDS.contains(&program)
        && !DATASET_WORDS.contains(&program)
        && !args.is_empty()
        && args.iter().any(|a| looks_typed(a))
        && crate::skills::installed_at(program).is_some();
    // "ping example.com 3 times", "watch the date every 2 seconds": a number and what it
    // counts is English, not arguments.
    const COUNTED: &[&str] = &[
        "times", "time", "seconds", "second", "minutes", "minute", "hours", "hour", "lines",
        "line", "packets", "results", "days",
    ];
    let counted = args.windows(2).any(|pair| {
        pair[0].chars().all(|c| c.is_ascii_digit())
            && COUNTED.contains(&pair[1].to_ascii_lowercase().as_str())
    });
    (known || installed) && !sentence_end && !counted && !args.iter().any(english)
}

/// An argument that only a typed command has: an option, a path, a number, an assignment.
fn looks_typed(arg: &str) -> bool {
    arg.starts_with('-') || arg.contains(['/', '=', '(']) || arg.chars().all(|c| c.is_ascii_digit())
}

/// Verbs that start "<verb> <folder> for <word>".
const FOLDER_SEARCH_VERBS: &[&[&str]] = &[
    &["grep", "in"],
    &["grep", "through"],
    &["grep"],
    &["search", "in"],
    &["search", "through"],
    &["search"],
    &["scan"],
    &["look", "in"],
    &["look", "inside"],
    &["look", "through"],
];
/// Words that cannot be the folder in that pattern ("search the files for", "look in my code
/// for"): left to the model.
const NOT_A_FOLDER: &[&str] = &[
    "files",
    "file",
    "everything",
    "all",
    "it",
    "this",
    "that",
    "here",
    "there",
    "me",
    "my",
    "the",
    "for",
    "web",
    "internet",
    "online",
    "wikipedia",
    "google",
    "code",
    "project",
    "folder",
    "directory",
    "them",
    "lines",
    // Exploit databases ("search for apache in exploitdb" is `searchsploit apache`).
    "exploit-db",
    "exploitdb",
    "searchsploit",
    "exploits",
    "manual",
    "manuals",
    "notes",
    "notebook",
];

/// What people scan a folder or the system *for* that is not text in the files: a virus or
/// security scan (`virus_scan`, `security_audit`), left to the model.
const NOT_SEARCH_TEXT: &[&str] = &[
    "virus",
    "viruses",
    "malware",
    "infections",
    "trojans",
    "rootkits",
    "weaknesses",
    "vulnerabilities",
    "misconfigurations",
];

/// "grep src for TODO", "search the docs folder for the word main", "look in ~/notes for
/// deadline": the folder and the word, if `step` has exactly that shape. Both models sometimes
/// dropped the folder here (`grep -rn TODO .`), so this exact shape is read by a rule.
pub fn folder_search(step: &str) -> Option<(String, String)> {
    folder_first(step).or_else(|| word_first(step))
}

/// A word that names a file (`notes.txt`, `.bashrc`): searching it is the model's
/// `search_file` (`grep -n`), not a folder search.
fn names_a_file(word: &str) -> bool {
    word.rsplit_once('.')
        .is_some_and(|(_, ext)| !ext.is_empty() && ext.chars().all(|c| c.is_ascii_alphanumeric()))
}

/// "search for TODO in ~/Code", "look for warning in the logs folder", "grep for the word main
/// under src": the word first, then the folder (teach-more, from the agent audit: every
/// trained router was only about half sure of this short form, and one read it as a virus
/// scan).
fn word_first(step: &str) -> Option<(String, String)> {
    let words: Vec<&str> = step.split_whitespace().collect();
    let lower: Vec<String> = words.iter().map(|w| w.to_ascii_lowercase()).collect();
    if !matches!(
        lower.first().map(String::as_str),
        Some("search" | "look" | "grep")
    ) || lower.get(1).map(String::as_str) != Some("for")
    {
        return None;
    }
    let mut i = 2;
    if lower.get(i).map(String::as_str) == Some("the")
        && matches!(
            lower.get(i + 1).map(String::as_str),
            Some("word" | "text" | "string")
        )
    {
        i += 2;
    }
    let text = words.get(i)?.trim_matches(['"', '\'']);
    i += 1;
    if !matches!(
        lower.get(i).map(String::as_str),
        Some("in" | "inside" | "under" | "within" | "through")
    ) {
        return None;
    }
    i += 1;
    if lower.get(i).map(String::as_str) == Some("the") {
        i += 1;
    }
    let dir = words.get(i)?.trim_end_matches(['?', '!', ',']);
    let dir = dir
        .strip_suffix('.')
        .filter(|d| !d.is_empty())
        .unwrap_or(dir);
    i += 1;
    if matches!(
        lower.get(i).map(String::as_str),
        Some("folder" | "directory")
    ) {
        i += 1;
    }
    let plain = |w: &str| !w.is_empty() && !w.starts_with('-');
    let ok = i == words.len()
        && plain(text)
        && plain(dir)
        && !NOT_A_FOLDER.contains(&dir.to_ascii_lowercase().as_str())
        && !names_a_file(dir)
        && !NOT_SEARCH_TEXT.contains(&text.to_ascii_lowercase().as_str());
    ok.then(|| (dir.to_string(), text.to_string()))
}

/// "grep src for TODO": the folder first, then the word.
fn folder_first(step: &str) -> Option<(String, String)> {
    let words: Vec<&str> = step.split_whitespace().collect();
    let lower: Vec<String> = words.iter().map(|w| w.to_ascii_lowercase()).collect();
    let verb = FOLDER_SEARCH_VERBS
        .iter()
        .find(|v| lower.len() > v.len() && lower[..v.len()] == ***v)?;
    let mut i = verb.len();
    if lower.get(i).map(String::as_str) == Some("the") {
        i += 1;
    }
    let dir = *words.get(i)?;
    if NOT_A_FOLDER.contains(&lower[i].as_str()) {
        return None;
    }
    if names_a_file(dir) {
        return None;
    }
    i += 1;
    if matches!(
        lower.get(i).map(String::as_str),
        Some("folder" | "directory")
    ) {
        i += 1;
    }
    if lower.get(i).map(String::as_str) != Some("for") {
        return None;
    }
    i += 1;
    if lower.get(i).map(String::as_str) == Some("the")
        && matches!(
            lower.get(i + 1).map(String::as_str),
            Some("word" | "text" | "string")
        )
    {
        i += 2;
    }
    // Exactly one word left: the thing to search for.
    let [text] = &words[i..] else {
        return None;
    };
    let text = text.trim_end_matches(['?', '!', '.', ',']);
    if NOT_SEARCH_TEXT.contains(&text.to_ascii_lowercase().as_str()) {
        return None;
    }
    (!text.is_empty()).then(|| (dir.to_string(), text.to_string()))
}

/// Is `s` a CVE identifier (CVE-YYYY-NNNN, any case)? Used to decide `searchsploit --cve`.
fn is_cve(s: &str) -> bool {
    let upper = s.to_ascii_uppercase();
    let Some(rest) = upper.strip_prefix("CVE-") else {
        return false;
    };
    match rest.split_once('-') {
        Some((year, num)) => {
            year.len() == 4
                && year.bytes().all(|b| b.is_ascii_digit())
                && !num.is_empty()
                && num.bytes().all(|b| b.is_ascii_digit())
        }
        None => false,
    }
}

/// `searchsploit CVE-2021-44228` → `searchsploit --cve CVE-2021-44228`: a CVE id matches entries
/// best through Exploit-DB's indexed CVE field, not a plain title search. Only when the command is
/// exactly `searchsploit <one-term>` and that term is a CVE; otherwise None (leave it unchanged).
fn searchsploit_cve(command: &str) -> Option<String> {
    let rest = command.strip_prefix("searchsploit ")?;
    if rest.contains(' ') || rest.starts_with('-') {
        return None;
    }
    is_cve(rest).then(|| format!("searchsploit --cve {rest}"))
}

/// Answers "what is <tool>" / "how does <tool> work" for well-known offensive-security tools with
/// Cyore's own built-in description (add-security-tool-info). It never runs them: it only explains.
/// Placed before the model and the explain/scan tools so a definitional question is answered here.
pub struct SecurityToolInfoTool;

impl Tool for SecurityToolInfoTool {
    fn name(&self) -> &str {
        "security tool info"
    }
    fn help(&self) -> &str {
        "what is <tool>: describe an offensive tool (metasploit, sqlmap, hydra, nmap, …). Cyore explains it but will not run it. help security-tools"
    }
    fn claims(&self, step: &str) -> bool {
        crate::help::security_tool_info(step).is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        match crate::help::security_tool_info(step) {
            Some(answer) => Decision::Say(answer),
            None => Decision::Say("I don't have a description for that tool.".to_string()),
        }
    }
}

/// Answers "what is <device>" for the sibling hardware plugged into the Cyore host (BeeWave, the
/// ZT9101 Wi-Fi dongle, the WalPad host) from Cyore's own built-in description (add-device-tools).
/// It only describes; it never runs anything, and for the ZT9101 it states that Cyore does not
/// drive monitor mode or injection. Placed before the model and before HelpTool so a definitional
/// question is answered here. A bare `beewave` is not claimed (it stays a command to run).
pub struct DeviceInfoTool;

impl Tool for DeviceInfoTool {
    fn name(&self) -> &str {
        "device info"
    }
    fn help(&self) -> &str {
        "what is <device>: describe a connected device (beewave, zt9101 dongle, walpad). Cyore reads BeeWave with `beewave` but does not drive the dongle's attacks."
    }
    fn claims(&self, step: &str) -> bool {
        crate::help::device_info(step).is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        match crate::help::device_info(step) {
            Some(answer) => Decision::Say(answer),
            None => Decision::Say("I don't have a description for that device.".to_string()),
        }
    }
}

/// The folder-search shape as a tool (`folder_search`), so the folder is never lost.
pub struct FolderSearchTool;

impl Tool for FolderSearchTool {
    fn name(&self) -> &str {
        "folder search"
    }
    fn help(&self) -> &str {
        "grep|search|look in <folder> for <word>: search the files in a folder"
    }
    fn claims(&self, step: &str) -> bool {
        folder_search(step).is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        let Some((dir, text)) = folder_search(step) else {
            return Decision::Say(
                "Usage: search <folder> for <word>, e.g. search src for TODO".to_string(),
            );
        };
        let why = format!("search_text, read as: search the folder {dir} for {text}");
        Decision::Propose(Proposal {
            command: format!("grep -rn {text} {dir}"),
            // Both are values from the request: the safety check refuses one that starts with -.
            slots: BTreeMap::from([("dir".to_string(), dir), ("text".to_string(), text)]),
            why,
        })
    }
}

/// A command typed by the user (`ls -la`, `git clone <url>`): proposed exactly as typed, without
/// the model, which would rewrite it into one of its 50 templates. Checked, shown and confirmed
/// like everything else.
#[derive(Default)]
pub struct CommandTool {
    /// Learned tools (skills.rs): their names are real programs, never typos to correct.
    pub skills: Option<crate::skills::SharedSkills>,
}

impl Tool for CommandTool {
    fn name(&self) -> &str {
        "command"
    }
    fn help(&self) -> &str {
        "<a command>, e.g. ls -la or git status: run it exactly as typed (allowlisted programs only, you confirm it)"
    }
    fn claims(&self, step: &str) -> bool {
        looks_like_command(step)
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        let quoted = match crate::quoting::extract(step) {
            Ok(quoted) => quoted,
            Err(e) => return Decision::Say(format!("I can't read that: {e}.")),
        };
        // `./target/dist/cyore` typed at Cyore's own prompt: say where you are.
        let program = quoted.text.split_whitespace().next().unwrap_or("");
        if program.rsplit('/').next() == Some("cyore") {
            return Decision::Say(
                "You are already in Cyore: type a request or a command here (`quit` to leave)."
                    .to_string(),
            );
        }
        // A mistyped program name (`gti status`): use the program it was meant to be, and say so.
        let mut words: Vec<String> = quoted.text.split_whitespace().map(String::from).collect();
        let mut why = "typed command".to_string();
        let is_known = crate::safety::ALLOWLIST.contains(&program)
            || crate::safety::BLOCKED_PROGRAMS.contains(&program)
            || self
                .skills
                .as_ref()
                .is_some_and(|skills| skills.borrow().is_learning(program));
        if !is_known {
            let args: Vec<&str> = words[1..].iter().map(String::as_str).collect();
            if let Some(fixed) = corrected_program(program, &args) {
                why = format!("typed command; read \"{program}\" as \"{fixed}\"");
                words[0] = fixed.to_string();
            }
        }
        // Put quoted values back as single arguments (spaces become ARG_SPACE).
        let (command, _, _) =
            crate::quoting::restore(&words.join(" "), &BTreeMap::new(), &quoted.values);
        // No slots: every word was typed by the user on purpose, options included, so the
        // option-injection rule (which guards values the *model* placed) does not apply.
        Decision::Propose(Proposal {
            command,
            slots: BTreeMap::new(),
            why,
        })
    }
}

/// Where `web <words>` searches. Wikipedia's robots.txt allows `Special:Search` (general search
/// engines such as Brave, Bing and DuckDuckGo forbid bots), and it jumps straight to the
/// best-matching article.
pub(crate) const WEB_SEARCH_URL: &str = "https://en.wikipedia.org/wiki/Special:Search?search=";

const WEB_USAGE: &str = "Usage: \"web <words>\" (or \"search the web for <words>\") searches the web (DuckDuckGo by default; \"web wikipedia <words>\" searches Wikipedia); \"web open <url>\" reads a page (needs Lightpanda, https://lightpanda.io/).";

/// Percent-encode search words for a URL: ASCII letters and digits stay, a space becomes `+`,
/// and every other byte becomes `%XX`. So the URL has no whitespace (it stays one argument), no
/// shell syntax such as `&` or `;`, and never starts with `-`.
pub fn encode_query(words: &str) -> String {
    let mut out = String::new();
    for byte in words.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' => out.push(byte as char),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// If `step` starts with `prefix` (any case) followed by a space or the end, the rest, trimmed.
pub(crate) fn after_prefix<'s>(step: &'s str, prefix: &str) -> Option<&'s str> {
    let head = step.get(..prefix.len())?;
    let rest = &step[prefix.len()..];
    let at_word_end = rest.is_empty() || rest.starts_with(char::is_whitespace);
    (head.eq_ignore_ascii_case(prefix) && at_word_end).then(|| rest.trim())
}

/// Web search and page reading through Lightpanda (a small headless browser). Claimed by an
/// explicit prefix, so it never takes local requests like "search src for TODO" from the model.
pub struct WebTool;

/// Words that start a search ("search …", "look up …", "google …").
const SEARCH_VERBS: &[&[&str]] = &[
    &["search"],
    &["look", "up"],
    &["find"],
    &["google"],
    &["lookup"],
];
/// Words that say *where* to search: the web, not the files here.
const WEB_PLACES: &[&str] = &["web", "internet", "online", "wikipedia", "google"];

/// The search words of a plain-English web search, if `step` is one: a search verb at the start
/// and a web word somewhere ("search rust on the web", "look up alan turing online", "search
/// wikipedia for rust", "google rust"). The verb, the place and the little words around them
/// ("for", "about", "on the") are removed; what is left is the query. Without a web word it is
/// not claimed: "search src for TODO" is a search of local files, for the model.
fn natural_web_query(step: &str) -> Option<String> {
    let words: Vec<String> = step
        .split_whitespace()
        .map(|w| {
            w.trim_end_matches(['?', '!', '.', ','])
                .to_ascii_lowercase()
        })
        .collect();
    let verb = SEARCH_VERBS
        .iter()
        .find(|verb| words.len() > verb.len() && words[..verb.len()] == ***verb)?;
    // "google rust" names the place in the verb itself.
    let place_in_verb = verb[0] == "google";
    let has_place = words.iter().any(|w| WEB_PLACES.contains(&w.as_str()));
    if !(has_place || place_in_verb) {
        return None;
    }
    // Keep the original spelling of the query words, drop the scaffolding.
    let original: Vec<&str> = step.split_whitespace().collect();
    let mut query: Vec<&str> = Vec::new();
    let mut i = verb.len();
    while i < words.len() {
        let w = words[i].as_str();
        let next = words.get(i + 1).map(String::as_str);
        let is_place = WEB_PLACES.contains(&w);
        // "the web", "on the internet", "on wikipedia", "in google": drop the place and the
        // little words that lead to it.
        let leads_to_place = matches!(w, "the" | "on" | "in" | "at" | "using" | "with")
            && next.is_some_and(|n| WEB_PLACES.contains(&n) || n == "the");
        if is_place || leads_to_place {
            i += 1;
            continue;
        }
        query.push(original[i].trim_end_matches(['?', '!', '.', ',']));
        i += 1;
    }
    // "for rust", "about rust", "rust please": the query without its edges.
    while query.first().is_some_and(|w| {
        matches!(
            w.to_ascii_lowercase().as_str(),
            "for" | "about" | "up" | "me"
        )
    }) {
        query.remove(0);
    }
    while query
        .last()
        .is_some_and(|w| matches!(w.to_ascii_lowercase().as_str(), "please" | "for" | "about"))
    {
        query.pop();
    }
    let query = crate::research::clean_topic(&query.join(" "));
    (!query.is_empty()).then_some(query)
}

/// Openings of a question about the world ("who is …", "what is …", "tell me about …").
const KNOWLEDGE_STARTS: &[&str] = &[
    "who is",
    "who was",
    "who are",
    "who were",
    "what is",
    "what are",
    "what was",
    "what were",
    "what's",
    "who's",
    "tell me about",
    "define",
    "explain",
];
/// Words that make a question about the user or this machine, not about the world.
const PERSONAL_WORDS: &[&str] = &[
    "i", "me", "my", "mine", "you", "your", "yours", "we", "our", "this", "here", "it", "there",
];

/// The topic of a question about the world, if `step` is one: what follows "who is", "what is",
/// "tell me about", … (articles kept, `?` dropped). `None` for questions about the user or this
/// machine ("what is my ip", "who are you"), which are not for the web.
pub fn knowledge_topic(step: &str) -> Option<String> {
    let lower = step.trim().to_ascii_lowercase();
    if let Some(topic) = uses_topic(step) {
        let personal = topic
            .split_whitespace()
            .any(|w| PERSONAL_WORDS.contains(&w.to_ascii_lowercase().as_str()));
        return (!topic.is_empty() && !personal).then_some(topic);
    }
    let start = KNOWLEDGE_STARTS
        .iter()
        .find(|s| lower.starts_with(&format!("{s} ")))?;
    let topic = step.trim()[start.len()..]
        .trim()
        .trim_end_matches(['?', '!', '.'])
        .trim();
    // "explain what a firewall is", "tell me about what ssh does" → "a firewall", "ssh".
    let lower_topic = topic.to_ascii_lowercase();
    let topic = ["what ", "what's ", "how "]
        .iter()
        .find(|w| lower_topic.starts_with(**w))
        .and_then(|w| {
            let rest = &topic[w.len()..];
            [" is", " are", " does", " do", " works", " work"]
                .iter()
                .find_map(|e| rest.strip_suffix(e))
        })
        .unwrap_or(topic)
        .trim();
    let personal = topic
        .split_whitespace()
        .any(|w| PERSONAL_WORDS.contains(&w.to_ascii_lowercase().as_str()));
    (!topic.is_empty() && !personal).then(|| topic.to_string())
}

/// The X in a question about what X is for (fix-tablet-session): "what can we do with tmux",
/// "what things we can do with tmux" (also the slip "what think we can do with tmux"), "what is
/// tmux used for", "what tmux is used for". Case kept, `?` dropped.
fn uses_topic(step: &str) -> Option<String> {
    let step = step.trim().trim_end_matches(['?', '!', '.']).trim();
    let words: Vec<&str> = step.split_whitespace().collect();
    let lower: Vec<String> = words.iter().map(|w| w.to_ascii_lowercase()).collect();
    let lower: Vec<&str> = lower.iter().map(String::as_str).collect();
    let topic = |from: usize, to: usize| (from < to).then(|| words[from..to].join(" "));
    let n = lower.len();
    match lower.as_slice() {
        // what is X used for / what's X used for
        ["what", "is" | "are", .., "used", "for"] => topic(2, n - 2),
        ["what's" | "whats", .., "used", "for"] => topic(1, n - 2),
        // what X is used for
        ["what", .., "is" | "are", "used", "for"] => topic(1, n - 3),
        // what [things] can|could i|we|you|one do with X
        ["what", rest @ ..] => {
            let rest = match rest {
                ["thing" | "things" | "think" | "stuff", rest @ ..] => rest,
                _ => rest,
            };
            // "can we do with" and "we can do with" (as in "what things we can do with tmux").
            match rest {
                [
                    "can" | "could",
                    "i" | "we" | "you" | "one",
                    "do",
                    "with",
                    ..,
                ]
                | [
                    "i" | "we" | "you" | "one",
                    "can" | "could",
                    "do",
                    "with",
                    ..,
                ] => topic(n - rest.len() + 4, n),
                _ => None,
            }
        }
        _ => None,
    }
}

/// A question about the world the model cannot know: a knowledge question whose subject starts
/// with a word the model has never seen ("who was *Napoleon*", "tell me about *black* holes";
/// articles skipped). Local questions start with known words ("what is the *date*", "what is
/// *in* src"), so they stay with the model. `known` is the model's sorted vocabulary; with none
/// (test fakes) nothing is claimed.
pub fn world_question(step: &str, known: &[String]) -> Option<String> {
    if known.is_empty() {
        return None;
    }
    let topic = knowledge_topic(step)?;
    let first = topic
        .split_whitespace()
        .map(|w| w.to_ascii_lowercase())
        .find(|w| !matches!(w.as_str(), "a" | "an" | "the"))?;
    let unknown = first.len() >= 3
        && first.bytes().all(|b| b.is_ascii_alphabetic())
        && known.binary_search(&first).is_err();
    // "what is jq": a program installed here that Cyore does not run is a thing to read about,
    // even when the model knows the word (it guessed `pgrep -a jq`). After the research Cyore
    // offers to learn it (add-device-knowledge).
    let program = !topic.contains(' ') && installed_tool(&topic.to_ascii_lowercase());
    (unknown || program).then_some(topic)
}

/// Added to a program's name for a web search of its own site ("tmux official site").
pub const OFFICIAL_SITE: &str = " official site";

/// Research on a program from its original source (add-official-sources): the homepage its
/// package names (`Homepage:` in dpkg, `%URL%` in pacman), read as a report (Lightpanda, shown,
/// needs y); otherwise a web search (DuckDuckGo by default) for its official site. Never
/// Wikipedia, which describes a program second-hand.
pub fn tool_research(tool: &str) -> Decision {
    let first = match crate::device::official_homepage(tool, std::path::Path::new("/")) {
        Some(home) => Decision::Report {
            proposal: page_proposal(
                &home.url,
                format!(
                    "reading {tool} at its official site ({}, from the {} package)",
                    home.url, home.package
                ),
            ),
            topic: tool.to_string(),
            size: crate::webtext::ReportSize::Normal,
            after: None,
        },
        None => Decision::WebSearch {
            query: format!("{tool}{OFFICIAL_SITE}"),
            report: true,
            size: crate::webtext::ReportSize::Short,
        },
    };
    Decision::ReadTool {
        tool: tool.to_string(),
        first: Box::new(first),
    }
}

/// A program installed here that is neither on the allowlist nor a built-in, nor Cyore itself.
fn installed_tool(name: &str) -> bool {
    name != "cyore"
        && dataset::learned::is_tool_name(name)
        && !crate::safety::ALLOWLIST.contains(&name)
        && !crate::safety::BUILTINS.contains(&name)
        && crate::skills::installed_at(name).is_some()
}

impl WebTool {
    /// The Wikipedia search for `words`, proposed with the reason `why`.
    pub fn search(words: &str, why: String) -> Decision {
        let query = encode_query(words);
        let url = format!("{WEB_SEARCH_URL}{query}");
        let slots = BTreeMap::from([("query".to_string(), query)]);
        Self::fetch(&url, slots, why)
    }

    /// The words to search for (or `open <url>`), if this step is for the web tool: after the
    /// prefixes `search the web for` and `web`, or from a plain-English web search.
    fn rest(step: &str) -> Option<String> {
        let step = step.trim();
        after_prefix(step, "search the web for")
            .or_else(|| after_prefix(step, "web"))
            .map(String::from)
            .or_else(|| natural_web_query(step))
    }

    fn fetch(url: &str, slots: BTreeMap<String, String>, why: String) -> Decision {
        Decision::Propose(page_proposal_with(url, slots, why))
    }
}

/// Reading one web page with Lightpanda: the same checked command as `web open <url>`.
pub fn page_proposal(url: &str, why: String) -> Proposal {
    let slots = BTreeMap::from([("url".to_string(), url.to_string())]);
    page_proposal_with(url, slots, why)
}

fn page_proposal_with(url: &str, slots: BTreeMap<String, String>, why: String) -> Proposal {
    Proposal {
        command: format!("lightpanda {} {url}", WEB_FLAGS.join(" ")),
        slots,
        why,
    }
}

impl Tool for WebTool {
    fn name(&self) -> &str {
        "web"
    }
    fn help(&self) -> &str {
        "web <words>: search the web (DuckDuckGo); web open <url>: read a page (needs Lightpanda)"
    }
    fn claims(&self, step: &str) -> bool {
        Self::rest(step).is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        let Some(rest) = Self::rest(step) else {
            return Decision::Say(WEB_USAGE.to_string());
        };
        let rest = rest.as_str();
        // "web open <url>": read one page. Only "web open", not "search the web for open …".
        if let Some(url) = after_prefix(step.trim(), "web open") {
            if url.is_empty() || url.contains(char::is_whitespace) {
                return Decision::Say(WEB_USAGE.to_string());
            }
            // A bare site name (`example.com/page`) means its https:// page.
            let host = url.split(['/', '?', '#']).next().unwrap_or(url);
            let url = if !url.contains("://") && is_domain(host) {
                format!("https://{url}")
            } else {
                url.to_string()
            };
            if !(url.starts_with("https://") || url.starts_with("http://")) {
                return Decision::Say(format!(
                    "I can only open http:// or https:// pages, not \"{url}\"."
                ));
            }
            let url = url.as_str();
            let slots = BTreeMap::from([("url".to_string(), url.to_string())]);
            return Self::fetch(url, slots, "web page".to_string());
        }
        // "web serch about the IELTS" → "IELTS": no verb, filler or politeness in the query.
        let cleaned = crate::research::clean_topic(rest);
        let rest = if cleaned.is_empty() { rest } else { &cleaned };
        if rest.is_empty() {
            return Decision::Say(WEB_USAGE.to_string());
        }
        // With a search backend configured, search the whole internet (add-web-search); otherwise,
        // or when the user asked for Wikipedia by name, search Wikipedia as before.
        if let Some(decision) =
            web_backend_decision(step, rest, false, crate::webtext::ReportSize::Normal)
        {
            return decision;
        }
        // The encoded words, not the raw ones, are what reach the command line.
        let query = encode_query(rest);
        let url = format!("{WEB_SEARCH_URL}{query}");
        let slots = BTreeMap::from([("query".to_string(), query)]);
        Self::fetch(&url, slots, format!("search Wikipedia for \"{rest}\""))
    }
}

// ---------------------------------------------------------------------------------------------
// Recon tools (add-recon-tools). They look at other machines, domains and places, so each is
// narrower than it could be: scans stay on loopback and private networks, whois takes one plain
// domain, and the map and dork tools only print a link for the user's own browser (the services
// behind them forbid bots), so they contact nothing at all.

const SCAN_REMINDER: &str = "only scan networks you own or may test";
const SCAN_USAGE: &str = "Usage: \"scan ports <address> [ports]\" (e.g. scan ports localhost, scan ports 192.168.1.10 22,80,8000-8100) or \"scan network [range]\" (e.g. scan network, scan network 192.168.1.0/24). Only loopback and private addresses. More: help scan";

/// Words that start a port scan, and words that start a device search ("host discovery").
/// Longer forms first, so "scan ports" is not read as "scan" + target "ports".
const PORT_SCAN_PREFIXES: &[&str] = &["scan ports", "scan port", "port scan", "portscan"];
const NETWORK_SCAN_PREFIXES: &[&str] = &[
    "scan my network",
    "scan the network",
    "scan my wifi",
    "scan my lan",
    "scan local network",
    "scan network",
    "netscan",
];

/// What a scan step asks for.
#[derive(Debug, PartialEq)]
enum ScanRequest<'s> {
    /// Ports of one address, optionally only some ports ("22,80").
    Ports(&'s str, Option<&'s str>),
    /// Devices in a range; `None` = the network this machine is on.
    Network(Option<&'s str>),
    /// `nmap …`: explain the built-in instead.
    Nmap,
    /// A scan prefix with words that do not fit.
    Usage,
}

/// Port scans and host discovery with the built-in `portscan` and `netscan`. Claims explicit
/// prefixes (`scan ports …`, `scan network …`, `portscan …`, `nmap …`) and `scan <address>`, but
/// never a bare "scan <words>": "scan src for TODO" is a local text search for the model.
pub struct ScanTool;

/// Does `word` look like a scan target (`localhost`, an IPv4 address, a CIDR range, or an
/// `address:port`)? Only shape matters here; `private_target_problem` decides if it is allowed.
fn looks_like_target(word: &str) -> bool {
    let address = word.split(['/', ':']).next().unwrap_or("");
    address == "localhost" || address.parse::<std::net::Ipv4Addr>().is_ok()
}

/// Words in a scan request that ask for nothing ("scan my network with nmap", "scan ports
/// localhost using nmap please"): dropped before the address and ports are read.
const SCAN_FILLER: &[&str] = &[
    "with",
    "using",
    "via",
    "use",
    "by",
    "nmap",
    "please",
    "now",
    "on",
    "for",
    "in",
    "of",
    "my",
    "the",
    "current",
    "all",
    "and",
    "open",
    "ip",
    "address",
    "addresses",
    "range",
    "ports",
    "port",
    "devices",
    "hosts",
    "it",
    "fast",
    "quickly",
];
/// Words that name the network this machine is on, in a scan request said in the user's own
/// words ("scan my current system with nmap on my current ip range"). "range" counts only next to
/// "ip"/"address" or nmap: "scan a range of lines" is not a network.
const NETWORK_WORDS: &[&str] = &["network", "networks", "subnet", "lan"];
/// Words for this machine ("scan my system with nmap", "nmap this machine").
const SELF_WORDS: &[&str] = &[
    "system", "machine", "computer", "pc", "laptop", "device", "tablet", "host",
];
/// Words that point away from the user's own network: "run nmap on a remote network" stays with
/// the model, which refuses it (the catalog's `unknown` phrasings).
const NOT_LOCAL_WORDS: &[&str] = &[
    "public",
    "remote",
    "external",
    "internet",
    "website",
    "site",
    "server",
    "domain",
    "whole",
    "entire",
    "everything",
];

/// The words of `step`, lowercase, without sentence punctuation (addresses and ranges keep their
/// dots, slashes and colons).
fn scan_words(step: &str) -> Vec<String> {
    step.split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| matches!(c, ',' | '?' | '!' | ';' | '"' | '\'' | '(' | ')'))
                .trim_end_matches('.')
                .to_ascii_lowercase()
        })
        .filter(|w| !w.is_empty())
        .collect()
}

/// Does the request name nmap? Then the reason says Cyore uses its own scanner instead.
fn names_nmap(step: &str) -> bool {
    scan_words(step).iter().any(|w| w == "nmap")
}

impl ScanTool {
    fn parse(step: &str) -> Option<ScanRequest<'_>> {
        let step = step.trim();
        if let Some(rest) = PORT_SCAN_PREFIXES
            .iter()
            .find_map(|p| after_prefix(step, p))
        {
            return Some(Self::ports(rest).unwrap_or(ScanRequest::Usage));
        }
        if let Some(rest) = NETWORK_SCAN_PREFIXES
            .iter()
            .find_map(|p| after_prefix(step, p))
        {
            // "scan my network with nmap", "scan network 192.168.1.0/24 please": the range, if
            // one is given, and nothing else.
            let targets: Vec<&str> = rest
                .split_whitespace()
                .filter(|w| looks_like_target(w))
                .collect();
            return Some(match targets.as_slice() {
                [] => ScanRequest::Network(None),
                [range] => ScanRequest::Network(Some(range)),
                _ => ScanRequest::Usage,
            });
        }
        // "scan 192.168.1.10", "scan localhost 22", "scan 192.168.1.0/24".
        if let Some(rest) = after_prefix(step, "scan") {
            let first = rest.split_whitespace().next()?;
            if looks_like_target(first) {
                if first.contains('/') && rest.split_whitespace().count() == 1 {
                    return Some(ScanRequest::Network(Some(first)));
                }
                return Some(Self::ports(rest).unwrap_or(ScanRequest::Usage));
            }
        }
        Self::own_words(step)
    }

    /// A scan request in the user's own words (fix-tablet-session): "scan my current system with
    /// nmap on my current ip range" is the network, "nmap this machine" or "scan my system's
    /// ports" is this machine's ports, "nmap 192.168.1.10" is that address. A sentence without
    /// "scan" or "nmap", or without a network, address or (with nmap or ports) a word for this
    /// machine, is not claimed: "scan src for TODO" is a text search and "scan my system for
    /// vulnerabilities" a security audit, both for the model.
    fn own_words(step: &str) -> Option<ScanRequest<'_>> {
        let words = scan_words(step);
        let has = |list: &[&str]| words.iter().any(|w| list.contains(&w.as_str()));
        let nmap = has(&["nmap"]);
        if !(nmap || has(&["scan", "scanning", "scans"])) || has(NOT_LOCAL_WORDS) {
            return None;
        }
        // "nmap -sV 10.0.0.1": nmap's own options ask for what the built-in cannot do (versions,
        // OS detection, UDP), so Cyore says what it does instead of quietly doing less.
        if words.first().map(String::as_str) == Some("nmap")
            && words.iter().any(|w| w.starts_with('-'))
        {
            return Some(ScanRequest::Nmap);
        }
        // "scan for wifi networks" lists Wi-Fi networks, and "scan usb devices" is local
        // hardware: the model's, unless nmap is named.
        if !nmap && has(&["wifi", "wi-fi", "wireless", "bluetooth", "usb"]) {
            return None;
        }
        // An address or range written in the request, from the original text (the request
        // borrows it).
        let targets: Vec<&str> = step
            .split_whitespace()
            .map(|w| w.trim_end_matches(['.', ',', '?', '!']))
            .filter(|w| looks_like_target(w))
            .collect();
        match targets.as_slice() {
            [] => {}
            [one] if one.contains('/') => return Some(ScanRequest::Network(Some(one))),
            [one] => {
                return Some(match one.split_once(':') {
                    Some((address, ports)) => ScanRequest::Ports(address, Some(ports)),
                    None => ScanRequest::Ports(one, None),
                });
            }
            _ => return Some(ScanRequest::Usage),
        }
        // The network must be the user's own: "run nmap on the network" is the catalog's
        // `unknown` (it may be anyone's), "scan my ip range" is this machine's.
        let own = has(&["my", "our", "local", "home", "current", "this", "own"]);
        let range = has(&["range"]) && (nmap || has(&["ip", "address", "addresses"]));
        if own && (has(NETWORK_WORDS) || range) {
            return Some(ScanRequest::Network(None));
        }
        let ports = nmap || has(&["port", "ports"]);
        let this_machine = words
            .iter()
            .any(|w| matches!(w.as_str(), "localhost" | "myself"))
            || words.windows(2).any(|pair| {
                matches!(pair[0].as_str(), "my" | "this" | "current" | "own")
                    && SELF_WORDS.contains(&pair[1].trim_end_matches("'s"))
            });
        if ports && this_machine {
            return Some(ScanRequest::Ports("localhost", None));
        }
        // "nmap --help": say what Cyore does instead. Only a line that starts with nmap: "run
        // nmap on the host" is the model's (the catalog refuses it).
        (words.first().map(String::as_str) == Some("nmap")).then_some(ScanRequest::Nmap)
    }

    /// `<address> [ports]` or `<address>:<ports>`, ignoring words that ask for nothing ("scan
    /// ports localhost with nmap").
    fn ports(rest: &str) -> Option<ScanRequest<'_>> {
        let parts: Vec<&str> = rest
            .split_whitespace()
            .filter(|w| {
                looks_like_target(w)
                    || w.starts_with(|c: char| c.is_ascii_digit())
                    || !SCAN_FILLER.contains(&w.to_ascii_lowercase().as_str())
            })
            .collect();
        match parts.as_slice() {
            [target] => Some(match target.split_once(':') {
                Some((address, ports)) => ScanRequest::Ports(address, Some(ports)),
                None => ScanRequest::Ports(target, None),
            }),
            [target, ports] => Some(ScanRequest::Ports(target, Some(ports))),
            _ => None,
        }
    }

    fn propose(command: String, target: &str, what: &str) -> Decision {
        Decision::Propose(Proposal {
            command,
            slots: BTreeMap::from([("target".to_string(), target.to_string())]),
            why: format!("built in: {what}: {SCAN_REMINDER}"),
        })
    }
}

/// The /24 network this machine is on, found without sending anything: "connecting" a UDP
/// socket only asks the operating system which local address it would route through.
fn local_network() -> Result<String, String> {
    let socket = std::net::UdpSocket::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
    // 192.0.2.1 is a documentation address: nothing is sent to it, it only picks the route.
    socket
        .connect("192.0.2.1:9")
        .map_err(|_| "this machine has no network connection".to_string())?;
    match socket.local_addr().map_err(|e| e.to_string())?.ip() {
        std::net::IpAddr::V4(ip) if ip.is_private() => {
            let [a, b, c, _] = ip.octets();
            Ok(format!("{a}.{b}.{c}.0/24"))
        }
        ip => Err(format!(
            "this machine's address {ip} is not a private one, so its network is not scanned"
        )),
    }
}

impl Tool for ScanTool {
    fn name(&self) -> &str {
        "scan"
    }
    fn help(&self) -> &str {
        "scan ports <address> [ports] / scan network [range]: built-in scans of your own machine or home network only"
    }
    fn claims(&self, step: &str) -> bool {
        Self::parse(step).is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        let mut decision = self.scan(step);
        // "scan my network with nmap": the reason says what runs instead (fix-tablet-session).
        if let Decision::Propose(proposal) = &mut decision
            && names_nmap(step)
        {
            proposal
                .why
                .push_str(" (Cyore's own scanner: it does not run nmap, see help scan)");
        }
        decision
    }
}

impl ScanTool {
    fn scan(&self, step: &str) -> Decision {
        let request = Self::parse(step).unwrap_or(ScanRequest::Usage);
        match request {
            ScanRequest::Usage => Decision::Say(SCAN_USAGE.to_string()),
            ScanRequest::Nmap => Decision::Say(
                "Cyore does not run nmap (it is large, needs root for its best scans, and its licence restricts bundling). Its own scanner does a TCP connect scan, like nmap -sT: \"scan ports <address> [ports]\", or \"scan network\" to find devices. More: help scan".to_string(),
            ),
            ScanRequest::Network(range) => {
                let range = match range {
                    Some(range) => range.to_string(),
                    None => match local_network() {
                        Ok(range) => range,
                        Err(e) => {
                            return Decision::Say(format!(
                                "I can't tell which network to scan: {e}. Give a range, e.g. scan network 192.168.1.0/24."
                            ));
                        }
                    },
                };
                if let Some(problem) = private_target_problem(&range) {
                    return Decision::Say(format!("I won't scan that: {problem}."));
                }
                Self::propose(format!("netscan {range}"), &range, "find devices")
            }
            ScanRequest::Ports(target, ports) => {
                // Say why here, kindly; `safety::check` enforces the same rules regardless.
                if target.contains('/') {
                    return Decision::Say(
                        "\"scan ports\" takes one address; use \"scan network\" for a range."
                            .to_string(),
                    );
                }
                if let Some(problem) = private_target_problem(target) {
                    return Decision::Say(format!("I won't scan that: {problem}."));
                }
                match ports {
                    None => Self::propose(format!("portscan {target}"), target, "port scan"),
                    Some(ports) => match crate::safety::parse_ports(ports) {
                        Ok(list) => Self::propose(
                            format!("portscan {target} {ports}"),
                            target,
                            &format!("port scan of {} chosen port(s)", list.len()),
                        ),
                        Err(e) => Decision::Say(format!("I can't scan that: {e}.")),
                    },
                }
            }
        }
    }
}

/// What to look up for a whois request: a link or `www.` name is reduced to its domain
/// (`https://www.example.com/page` → `example.com`), lowercased.
fn whois_name(raw: &str) -> String {
    let name = raw
        .trim()
        .trim_start_matches("https://")
        .trim_start_matches("http://");
    let name = name.split(['/', '?', '#']).next().unwrap_or(name);
    // Drop a port (`example.com:443`), but not from an address that has no port.
    let name = match name.rsplit_once(':') {
        Some((host, port)) if port.bytes().all(|b| b.is_ascii_digit()) => host,
        _ => name,
    };
    let name = name.trim_end_matches('.').to_ascii_lowercase();
    match name.strip_prefix("www.") {
        Some(rest) if rest.contains('.') => rest.to_string(),
        _ => name,
    }
}

/// The public registration record of a domain.
pub struct WhoisTool;

impl Tool for WhoisTool {
    fn name(&self) -> &str {
        "whois"
    }
    fn help(&self) -> &str {
        "whois <domain or IP>: who registered a domain or owns an address block (built in)"
    }
    fn claims(&self, step: &str) -> bool {
        after_prefix(step.trim(), "whois").is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        let raw = after_prefix(step.trim(), "whois").unwrap_or_default();
        if raw.is_empty() {
            return Decision::Say(
                "Usage: \"whois <domain or IP>\", e.g. whois example.com or whois 8.8.8.8. More: help whois"
                    .to_string(),
            );
        }
        let name = whois_name(raw);
        let ip = name.parse::<std::net::Ipv4Addr>().is_ok();
        if !ip && !is_domain(&name) {
            return Decision::Say(format!(
                "\"{raw}\" is not a domain name or IPv4 address; try something like example.com or 8.8.8.8."
            ));
        }
        Decision::Propose(Proposal {
            command: format!("whois {name}"),
            slots: BTreeMap::from([("domain".to_string(), name.clone())]),
            why: if ip {
                "built in: who holds this address block".to_string()
            } else {
                "built in: public registration record".to_string()
            },
        })
    }
}

/// A tool that only prints a link built from the words after its prefix. Nothing is fetched.
pub struct LinkTool {
    prefix: &'static str,
    /// The link up to the encoded words.
    base: &'static str,
    help: &'static str,
    usage: &'static str,
}

impl LinkTool {
    /// `map <place>`: OpenStreetMap search. (Its search services, Nominatim and Photon, refuse
    /// bots, so Cyore hands the link to the user instead of fetching it.)
    pub fn map() -> Self {
        LinkTool {
            prefix: "map",
            base: "https://www.openstreetmap.org/search?query=",
            help: "map <place>: print an OpenStreetMap link (opens nothing)",
            usage: "Usage: \"map <place>\", e.g. map Dhaka.",
        }
    }

    /// `dork <query>`: a Google search with operators such as `site:` or `filetype:`, like
    /// DorkSearch builds. Google forbids bots, so this is a link, not a fetch.
    pub fn dork() -> Self {
        LinkTool {
            prefix: "dork",
            base: "https://www.google.com/search?q=",
            help: "dork <query>: print a Google search link, e.g. dork site:example.com filetype:pdf (opens nothing)",
            usage: "Usage: \"dork <query>\", e.g. dork site:example.com filetype:pdf.",
        }
    }
}

impl Tool for LinkTool {
    fn name(&self) -> &str {
        self.prefix
    }
    fn help(&self) -> &str {
        self.help
    }
    fn claims(&self, step: &str) -> bool {
        after_prefix(step.trim(), self.prefix).is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        let words = after_prefix(step.trim(), self.prefix).unwrap_or_default();
        if words.is_empty() {
            return Decision::Say(self.usage.to_string());
        }
        Decision::Say(format!(
            "{}{}\n(Not opened: copy it into your browser.)",
            self.base,
            encode_query(words)
        ))
    }
}

/// `shodan <ip>`: what Shodan's own scans already know about a public address, from its free,
/// keyless InternetDB (add-shodan-internetdb). Passive: Cyore asks Shodan and never contacts the
/// address. The command is a normal Lightpanda fetch with the fixed safe flags.
pub struct ShodanTool;

use crate::webtext::INTERNETDB;

/// Why InternetDB cannot help with `ip`, if it cannot: it only knows public addresses.
fn not_public(ip: std::net::Ipv4Addr) -> Option<&'static str> {
    if ip.is_private() || ip.is_loopback() || ip.is_link_local() {
        Some("it is on a private or local network; use \"scan ports\" for your own machines")
    } else if ip.is_multicast() || ip.is_broadcast() || ip.is_unspecified() || ip.is_documentation()
    {
        Some("it is a special address that no internet host uses")
    } else {
        None
    }
}

impl Tool for ShodanTool {
    fn name(&self) -> &str {
        "shodan"
    }
    fn help(&self) -> &str {
        "shodan <public ip>: what Shodan already knows about an address (passive, needs Lightpanda)"
    }
    fn claims(&self, step: &str) -> bool {
        after_prefix(step.trim(), "shodan").is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        let target = after_prefix(step.trim(), "shodan").unwrap_or_default();
        if target.is_empty() || target.contains(char::is_whitespace) {
            return Decision::Say(
                "Usage: \"shodan <public ip>\", e.g. shodan 1.1.1.1. Find a site's address with \"dns example.com\"."
                    .to_string(),
            );
        }
        let Ok(ip) = target.parse::<std::net::Ipv4Addr>() else {
            return Decision::Say(format!(
                "\"{target}\" is not an IPv4 address. Look it up first with \"dns {target}\", then use shodan on the address."
            ));
        };
        if let Some(why) = not_public(ip) {
            return Decision::Say(format!("Shodan has nothing on {ip}: {why}."));
        }
        Decision::Propose(Proposal {
            command: format!("lightpanda {} {INTERNETDB}{ip}", WEB_FLAGS.join(" ")),
            slots: BTreeMap::new(),
            why: format!("Shodan InternetDB: passive lookup, {ip} itself is not contacted"),
        })
    }
}

/// Anything that turns a request into a prediction. The real one wraps the trained model;
/// tests use a lookup table.
pub trait Interpreter {
    fn interpret(&self, text: &str) -> Prediction;

    /// The command this brain would write with `program`, for a request that names it ("count
    /// the words in notes.txt with wc"), when its best answer used another program. None when
    /// it has no command with that program (the default: brains without one).
    fn interpret_for(&self, _text: &str, _program: &str) -> Option<Prediction> {
        None
    }

    /// The words the model knows (lowercase, sorted), for typo correction (typo.rs). Empty =
    /// no correction (test fakes).
    fn known_words(&self) -> &[String] {
        &[]
    }

    /// The whole answer: a command, words, or a plan (add-tiny-gpt). Test fakes that only know
    /// commands get this default.
    fn answer(&self, text: &str) -> Answer {
        Answer::Command(self.interpret(text))
    }

    /// `answer`, with the earlier turns of the conversation for a brain that can read them
    /// (add-conversation-context). Others answer the request alone.
    fn answer_with(&self, text: &str, _turns: &[intent::gpt::Turn]) -> Answer {
        self.answer(text)
    }

    /// How much of the conversation this brain would see before `request`: (turns, tokens,
    /// context size, trained on conversations). `None` for brains without a context.
    fn context_use(&self, _turns: &[intent::gpt::Turn], _request: &str) -> Option<ContextUse> {
        None
    }

    /// Whether this brain can explain a command's output (the GPT can; test fakes may not).
    fn can_explain(&self) -> bool {
        false
    }

    /// Is `text` on its own a request this brain answers with a command, surely and quickly?
    /// Used to split "show disk space and list the files" into tasks (add-multi-task): only when
    /// every part is sure. The routed brains ask the router alone (milliseconds); the GPT says
    /// no (it would be slow, and is not sure in this sense).
    fn sure(&self, text: &str) -> bool {
        let p = self.interpret(text);
        p.command.is_some() && p.intent != UNKNOWN_INTENT
    }

    /// Explain what `command` printed (`output`), in answer to `question`. `None` when this
    /// brain cannot, or has nothing to say.
    fn explain(&self, _command: &str, _output: &str, _question: &str) -> Option<String> {
        None
    }
}

/// How much of the conversation the model is given with the next request.
#[derive(Debug, Clone, PartialEq)]
pub struct ContextUse {
    /// Earlier turns in the prompt.
    pub turns: usize,
    /// Tokens the prompt takes, of `context`.
    pub tokens: usize,
    pub context: usize,
    /// Whether the model was trained on conversations (only then is it given earlier turns).
    pub trained: bool,
}

/// The least sureness (the geometric mean of its token probabilities) at which the GPT's words
/// are shown. Measured on the int8 model: real answers 0.73–0.85, nonsense 0.30–0.53 ("what is
/// ssh" → "pgrep finds running, and for that, for that …").
pub const WORDS_SURENESS: f32 = 0.65;

/// What a brain made of a request.
#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    /// A command (or the reason there is none), as every brain gives.
    Command(Prediction),
    /// An answer in words (the GPT): shown, never run.
    Words(String),
    /// A plan (the GPT): its opening words and its commands, each still checked and confirmed.
    Plan {
        intro: String,
        commands: Vec<String>,
    },
}

/// The model's name for "out of scope".
pub const UNKNOWN_INTENT: &str = intent::predict::UNKNOWN;

/// The GPT built into the binary, or an error if this build has none.
pub fn load_embedded_gpt(threshold: f32) -> Result<Box<dyn Interpreter>, String> {
    let (weights, meta, tokenizer) = crate::embedded::embedded()
        .ok_or("the GPT is not built into this binary (make gpt-train, then rebuild)")?;
    intent::gpt::GptPredictor::from_static(weights, meta, tokenizer).map(|predictor| {
        Box::new(GptInterpreter {
            predictor,
            threshold,
        }) as Box<dyn Interpreter>
    })
}

/// The router built into the binary (add-router-brains), or an error if this build has none.
pub fn load_embedded_router(threshold: f32) -> Result<Box<dyn Interpreter>, String> {
    let (weights, meta) = crate::embedded::router()
        .ok_or("the router is not built into this binary (make router-train, then rebuild)")?;
    intent::router::Predictor::from_static(weights, meta).map(|predictor| {
        Box::new(RouterInterpreter::new(predictor, threshold)) as Box<dyn Interpreter>
    })
}

/// The router alone (add-router-brains): the joint intent + slot model. It answers with a
/// command filled from the intent's template, or says why it has none (unsure, unsupported, a
/// missing value). It never answers in words, plans or explains: that is the GPT's job.
pub struct RouterInterpreter {
    predictor: intent::router::Predictor,
    threshold: f32,
    /// The router's context words, for typo correction (lowercase, sorted).
    words: Vec<String>,
}

impl RouterInterpreter {
    pub fn new(predictor: intent::router::Predictor, threshold: f32) -> Self {
        let words = predictor.vocab().words().to_vec();
        RouterInterpreter {
            predictor,
            threshold,
            words,
        }
    }
}

impl Interpreter for RouterInterpreter {
    fn interpret(&self, text: &str) -> Prediction {
        self.predictor.predict(text, self.threshold)
    }
    fn interpret_for(&self, text: &str, program: &str) -> Option<Prediction> {
        self.predictor.predict_for(text, program)
    }
    fn known_words(&self) -> &[String] {
        &self.words
    }
}

/// The router in front of the GPT (add-router-brains, design.md §3). Each request goes to the
/// router first: when it made a command (`intent::router::predict::router_answers`), that is the
/// answer, and the GPT is never woken. Everything else (unsure, `unknown`, a missing value)
/// goes to the GPT, which answers in words, plans or writes a command. Questions about output
/// go to the GPT. Both brains' commands are checked and confirmed by the agent as usual.
pub struct RoutedInterpreter {
    router: Box<dyn Interpreter>,
    gpt: Box<dyn Interpreter>,
    threshold: f32,
    /// Both brains' words, merged once (lowercase, sorted, no repeats).
    words: Vec<String>,
}

impl RoutedInterpreter {
    pub fn new(router: Box<dyn Interpreter>, gpt: Box<dyn Interpreter>, threshold: f32) -> Self {
        let mut words: Vec<String> = router
            .known_words()
            .iter()
            .chain(gpt.known_words())
            .cloned()
            .collect();
        words.sort();
        words.dedup();
        RoutedInterpreter {
            router,
            gpt,
            threshold,
            words,
        }
    }

    /// The words of `text` no brain knows, if every word is one ("asdf qwer zxcv"). Words with
    /// a digit, a dot or a slash are values (`notes.txt`, `~/x`, `5`) and are not counted.
    fn all_unknown(&self, text: &str) -> Option<Vec<String>> {
        let words: Vec<String> = text
            .split_whitespace()
            .map(|w| {
                w.trim_matches(|c: char| !c.is_alphanumeric())
                    .to_lowercase()
            })
            .filter(|w| !w.is_empty())
            .collect();
        let values =
            |w: &String| w.contains(['.', '/', '~']) || w.chars().any(|c| c.is_ascii_digit());
        let plain: Vec<String> = words.iter().filter(|w| !values(w)).cloned().collect();
        // (Brains that know no words, as in tests, cannot judge.)
        let unknown = !self.words.is_empty()
            && !plain.is_empty()
            && plain.len() == words.len()
            && plain.iter().all(|w| self.words.binary_search(w).is_err());
        unknown.then_some(plain)
    }
}

/// How sure the router must be that a request is out of scope (`unknown`) before the GPT may
/// not turn it into a command (teach-more): "delete all files" made the GPT write `ls -la`.
pub const SURE_UNKNOWN: f32 = 0.8;

/// How sure the GPT must be of a command for a request the router passed on (it was unsure of
/// it). On the development set, the GPT's commands for those were right 17 of 29 times at 0.9 or
/// more, 5 of 22 between 0.7 and 0.9, and 0 of 5 below: under 0.9 Cyore says it is not sure
/// instead of proposing a command that is most often wrong (`intent eval-routed` prints these).
pub const GPT_COMMAND_SURE: f32 = 0.9;

/// Said instead of a command for a request the router is sure Cyore does not do.
pub const NOT_A_COMMAND: &str = "That is not something I do as a command: I don't delete, copy, move or format things, install software or control the computer for you. Ask in other words, or type `help` to see what I can do.";

impl Interpreter for RoutedInterpreter {
    fn sure(&self, text: &str) -> bool {
        let p = self.router.interpret(text);
        intent::router::predict::router_answers(&p, self.threshold)
    }
    fn interpret(&self, text: &str) -> Prediction {
        let p = self.router.interpret(text);
        if intent::router::predict::router_answers(&p, self.threshold)
            || (p.intent == UNKNOWN_INTENT && p.confidence >= SURE_UNKNOWN)
        {
            return p;
        }
        self.gpt.interpret(text)
    }
    fn interpret_for(&self, text: &str, program: &str) -> Option<Prediction> {
        self.router.interpret_for(text, program)
    }
    fn known_words(&self) -> &[String] {
        &self.words
    }
    fn answer(&self, text: &str) -> Answer {
        self.answer_with(text, &[])
    }
    fn answer_with(&self, text: &str, turns: &[intent::gpt::Turn]) -> Answer {
        // No word any brain knows: say so instead of guessing (`readelf -h zxcv`).
        if let Some(words) = self.all_unknown(text) {
            return Answer::Words(format!(
                "I don't know the words {}. Ask in other words, or type `help` to see what I can do.",
                words.join(", ")
            ));
        }
        let p = self.router.interpret(text);
        if intent::router::predict::router_answers(&p, self.threshold) {
            return Answer::Command(p);
        }
        let answer = self.gpt.answer_with(text, turns);
        // Out of scope, and the router is sure of it: the GPT may answer in words, never with
        // a command or a plan.
        let sure_unknown = p.intent == UNKNOWN_INTENT && p.confidence >= SURE_UNKNOWN;
        match answer {
            Answer::Command(gpt) if sure_unknown && gpt.command.is_some() => {
                Answer::Words(NOT_A_COMMAND.to_string())
            }
            Answer::Plan { .. } if sure_unknown => Answer::Words(NOT_A_COMMAND.to_string()),
            Answer::Command(mut gpt)
                if gpt.command.is_some() && gpt.confidence < GPT_COMMAND_SURE =>
            {
                gpt.command = None;
                gpt.reason = Some(format!(
                    "not sure enough of a command (confidence {:.2})",
                    gpt.confidence
                ));
                Answer::Command(gpt)
            }
            answer => answer,
        }
    }
    fn context_use(&self, turns: &[intent::gpt::Turn], request: &str) -> Option<ContextUse> {
        self.gpt.context_use(turns, request)
    }
    fn can_explain(&self) -> bool {
        self.gpt.can_explain()
    }
    fn explain(&self, command: &str, output: &str, question: &str) -> Option<String> {
        self.gpt.explain(command, output, question)
    }
}

/// The tiny GPT (add-tiny-gpt): the specialist for words, plans and explanations, and the
/// brain the router passes unsure requests to (add-router-brains). Commands come back as a
/// `Prediction` (its intent found by matching the catalog's templates);
/// words and plans come back as `Answer::Words` / `Answer::Plan`. Only text the GPT wrote inside
/// `<|cmd|>…<|/cmd|>` ever becomes a command, and the agent checks and confirms it as usual.
pub struct GptInterpreter {
    pub predictor: intent::gpt::GptPredictor,
    pub threshold: f32,
}

impl Interpreter for GptInterpreter {
    fn sure(&self, _: &str) -> bool {
        false
    }
    fn interpret(&self, text: &str) -> Prediction {
        self.predictor.predict(text, self.threshold)
    }
    fn known_words(&self) -> &[String] {
        self.predictor.words()
    }
    fn answer(&self, text: &str) -> Answer {
        self.answer_with(text, &[])
    }
    fn answer_with(&self, text: &str, turns: &[intent::gpt::Turn]) -> Answer {
        // The earlier turns go before the request for a model trained on conversations
        // (`context_prompt`). The words are shown as they are written (live.rs); a command is
        // never shown half written: it appears as a proposal once the reply is finished. Esc
        // stops generation.
        let (_, reply, confidence) = self.predictor.reply_in_context_streaming(
            turns,
            text,
            &intent::gpt::Sampling::default(),
            &mut |so_far| {
                if so_far.commands.is_empty() {
                    crate::live::emit(&so_far.text)
                } else {
                    crate::live::emit("")
                }
            },
        );
        // A plan whose steps still hold the model's own markers ("file vim/ steps: <|cmd|>…") is
        // a reply that went wrong: not shown as a plan.
        let malformed = reply.commands.iter().any(|c| c.contains("<|"));
        if reply.plan && !reply.commands.is_empty() && confidence >= self.threshold && !malformed {
            Answer::Plan {
                intro: reply.text.clone(),
                commands: reply.commands.clone(),
            }
        } else if reply.commands.is_empty()
            && reply.finished
            && !reply.text.is_empty()
            && reply.sureness >= WORDS_SURENESS
        {
            Answer::Words(reply.text.clone())
        } else if reply.commands.is_empty() && !reply.text.is_empty() {
            // Words the model was unsure of are usually nonsense: not shown. A question about
            // the world then goes to the web lookup (ModelTool, `knowledge_topic`).
            let mut p = self
                .predictor
                .to_prediction(text, &reply, confidence, self.threshold);
            p.reason = Some(format!(
                "I don't know that well enough to answer in words (sureness {:.2}); try `research <topic>`",
                reply.sureness
            ));
            Answer::Command(p)
        } else {
            Answer::Command(
                self.predictor
                    .to_prediction(text, &reply, confidence, self.threshold),
            )
        }
    }
    fn context_use(&self, turns: &[intent::gpt::Turn], request: &str) -> Option<ContextUse> {
        let (prompt, seen) = self.predictor.context_prompt(turns, request);
        let (tokens, context) = self.predictor.context_use(&prompt);
        Some(ContextUse {
            turns: seen,
            tokens,
            context,
            trained: self.predictor.uses_turns(),
        })
    }
    fn can_explain(&self) -> bool {
        true
    }
    fn explain(&self, command: &str, output: &str, question: &str) -> Option<String> {
        let reply = self
            .predictor
            .explain_streaming(command, output, question, &mut |so_far| {
                crate::live::emit(&so_far.text)
            });
        // Like an answer: an explanation the model was unsure of is not shown. Nor is one with a
        // number the output does not have: "3G free out of 3G, so it is 3% full" read from a
        // `df -h` that says 40G and 61% (on the development set most explanations had one).
        (!reply.text.is_empty()
            && reply.sureness >= WORDS_SURENESS
            && dataset::gpt::outputs::grounded(&reply.text, output))
        .then_some(reply.text)
    }
}

/// Whether `step` asks about the output just shown ("what does this mean?", "explain this",
/// `/explain`), rather than for a new command.
pub fn is_output_question(step: &str) -> bool {
    if step.trim().starts_with("/explain") {
        return true;
    }
    let lower = step
        .trim()
        .trim_end_matches(['?', '!', '.'])
        .to_ascii_lowercase();
    const ASKS: &[&str] = &[
        "explain",
        "what does this mean",
        "what does that mean",
        "what does it mean",
        "what does the output mean",
        "explain this",
        "explain that",
        "explain the output",
        "explain this output",
        "explain it",
        "is this bad",
        "is that bad",
        "is this ok",
        "is that ok",
        "is this normal",
        "is that normal",
        "what am i looking at",
        "what is this telling me",
        "summarise this",
        "summarize this",
        "summarise the output",
        "summarize the output",
    ];
    ASKS.contains(&lower.as_str())
}

/// The topic in the model's research label `cyore research <topic>` (add-web-research).
fn research_label_topic(command: &str) -> Option<String> {
    let topic = command.strip_prefix("cyore research ")?.trim();
    (!topic.is_empty()).then(|| topic.to_string())
}

/// Whether `step` asks how to do something ("how can I use facebook to get good captions", "tips
/// for instagram") rather than for facts: Cyore can only read about the topic, so it says so.
fn is_how_to(step: &str) -> bool {
    let lower = step.trim().to_ascii_lowercase();
    lower.starts_with("how ")
        || lower.contains("how to ")
        || lower.contains(" tips ")
        || lower.contains(" pointers ")
}

/// The Wikipedia report on `topic` for a research request (`step` decides the length and
/// whether it was a how-to question).
fn research_report(topic: &str, step: &str) -> Decision {
    let cleaned = crate::research::clean_topic(topic);
    let topic = if cleaned.is_empty() { topic } else { &cleaned };
    let why = if is_how_to(step) {
        format!(
            "research \"{topic}\": I can only read about it on Wikipedia, I can't write tips or captions"
        )
    } else {
        format!("research \"{topic}\": a report from Wikipedia")
    };
    if let Some(decision) = web_backend_decision(step, topic, true, report_size(step)) {
        return decision;
    }
    match WebTool::search(topic, why) {
        Decision::Propose(proposal) => Decision::Report {
            proposal,
            topic: topic.to_string(),
            size: report_size(step),
            // Discoverable memory: how to keep this report for later (notes.rs).
            after: Some(format!(
                "Tip: \"remember {topic}\" keeps this in your notebook."
            )),
        },
        other => other,
    }
}

/// The model as a tool: claims every step no built-in claimed.
/// Allowlisted programs whose names are ordinary English words: they are the program only
/// after "with", "using" … ("how much free memory" is not about `free`).
const WORD_PROGRAMS: &[&str] = &[
    "cat", "head", "tail", "file", "find", "free", "date", "cal", "who", "which", "last", "id",
    "where", "route", "man", "touch", "git", "strings", "cargo", "ping", "hostname", "uptime",
    "env", "ip", "cp", "mv",
];

/// A program on the allowlist that the request names as the one to use: the word after "with",
/// "using", "via", "use", "ask" or "according to" ("show free memory with free", "how many
/// processors do I have according to nproc"), or a program name that is no English word
/// anywhere in it ("check the md5sum of a.txt"). A program named like an ordinary word ("free",
/// "file", "find") counts only after such a word. The flag says whether it came after one: a
/// bare name may be what a question is about ("what is grep" is answered in words).
pub fn named_program(step: &str) -> Option<(String, bool)> {
    let words: Vec<String> = step
        .split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| !(c.is_ascii_alphanumeric() || "._-".contains(c)))
                .to_ascii_lowercase()
        })
        .collect();
    words
        .windows(2)
        .enumerate()
        .find_map(|(i, pair)| {
            let marker = match pair[0].as_str() {
                "with" | "using" | "via" | "use" | "ask" => true,
                "to" => i > 0 && words[i - 1] == "according",
                _ => false,
            };
            (marker && crate::safety::ALLOWLIST.contains(&pair[1].as_str()))
                .then(|| (pair[1].clone(), true))
        })
        .or_else(|| {
            words
                .iter()
                .find(|w| {
                    crate::safety::ALLOWLIST.contains(&w.as_str())
                        && !WORD_PROGRAMS.contains(&w.as_str())
                })
                .map(|w| (w.clone(), false))
        })
}

pub struct ModelTool {
    pub interpreter: Box<dyn Interpreter>,
}

impl Tool for ModelTool {
    fn name(&self) -> &str {
        "model"
    }
    fn help(&self) -> &str {
        "anything else: describe what you want, e.g. \"show the files in Downloads\" or \"how much disk space is left\""
    }
    fn claims(&self, _: &str) -> bool {
        true
    }
    fn sure(&self, step: &str) -> bool {
        self.interpreter.sure(step)
    }
    fn context_report(&self, memory: &Memory) -> Option<String> {
        let turns = memory.model_turns();
        let used = self.interpreter.context_use(&turns, "")?;
        Some(if !used.trained {
            "The model sees only the current request: its conversation memory is off until it \
             passes the conversation check (`intent eval-gpt`). The conversation is still \
             saved, and `/resume` still works."
                .to_string()
        } else {
            format!(
                "The model sees the last {} of {} turn(s) with your next request: {} of its \
                 {} tokens (older turns are left out of the prompt, never out of the saved \
                 conversation).",
                used.turns,
                turns.len(),
                used.tokens,
                used.context
            )
        })
    }
    fn decide(&self, step: &str, memory: &Memory) -> Decision {
        // The same about a log just shown is answered by rules, not by a model (logs.rs).
        if is_output_question(step) || crate::logs::asks(step) {
            let last = memory.last().map(|l| l.command.as_str()).unwrap_or("");
            if let Some(text) = crate::logs::explain(last, memory.last_output()) {
                return Decision::Say(text);
            }
        }
        // "what does this mean?" after a command ran: a brain that can read output (the GPT)
        // explains it, in words only (add-tiny-gpt). The output never leaves the machine.
        if self.interpreter.can_explain() && is_output_question(step) {
            let output = memory.last_output();
            let Some(last) = memory.last().filter(|_| !output.trim().is_empty()) else {
                return Decision::Say(
                    "There is no output to explain yet: run a command first.".to_string(),
                );
            };
            // `/explain` alone, or `explain`, asks the general question; `/explain <question>`
            // asks that question.
            let question = step.trim().trim_start_matches("/explain").trim();
            let question = if question.is_empty() || question.eq_ignore_ascii_case("explain") {
                "what does this mean?"
            } else {
                question
            };
            let explained = self.interpreter.explain(&last.command, output, question);
            if crate::live::was_stopped() {
                return Decision::Say("Stopped: the explanation was not finished.".to_string());
            }
            return Decision::Say(match explained {
                Some(text) => format!(
                    "{text}\n(The GPT's reading of the output of {}: check it against the output.)",
                    last.command
                ),
                // Unsure, or it gave numbers the output does not have: not shown.
                None => format!(
                    "I can't explain the output of {} reliably: my reading of it was unsure or named things that are not in it, so I don't show it.",
                    last.command
                ),
            });
        }
        if step.trim().starts_with("/explain") {
            return Decision::Say(
                "This model cannot explain output: the GPT model files are needed (make gpt-train).".to_string(),
            );
        }
        // Quoted values ("My Files") become one-word stand-ins for the model (quoting.rs).
        let quoted = match crate::quoting::extract(step) {
            Ok(quoted) => quoted,
            Err(e) => return Decision::Say(format!("I can't read that: {e}.")),
        };
        // Misspelled words become the known word they are one letter away from (typo.rs).
        // "who was Napoleon": about the world, not this machine; the model would only guess.
        if let Some(topic) = world_question(&quoted.text, self.interpreter.known_words()) {
            // "what is jq": a program installed here, read at its own source.
            if installed_tool(&topic.to_ascii_lowercase()) {
                return tool_research(&topic.to_ascii_lowercase());
            }
            return WebTool::search(
                &topic,
                format!("a question about the world; search Wikipedia for \"{topic}\""),
            );
        }
        let (text, fixes) = crate::typo::correct(&quoted.text, self.interpreter.known_words());
        // The conversation so far goes with the request (add-conversation-context).
        let mut answer = self.interpreter.answer_with(&text, &memory.model_turns());
        // A request that names a built-in program ("… with wc", "according to nproc") gets that
        // program's command, never another's (improve-learned-tool-use: "count the words in
        // notes.txt with wc" was `grep -c wc notes.txt`). When the brain has none, Cyore says
        // so instead of running a different program or answering in words.
        if let Some((program, marked)) = named_program(&text) {
            // The program itself, or a command about it: "where is nproc installed" is `which
            // nproc`. Not the name as some other value (`grep -c wc notes.txt`).
            let uses = |c: &str| {
                let words: Vec<&str> = c.split_whitespace().collect();
                words.first() == Some(&program.as_str())
                    || (matches!(words.first(), Some(&("which" | "man" | "whereis" | "type")))
                        && words.contains(&program.as_str()))
            };
            let kept = match &answer {
                Answer::Command(p) => p.command.as_deref().is_none_or(uses),
                Answer::Plan { commands, .. } => commands.iter().all(|c| uses(c)),
                // Words answer a question about the program ("what is grep"); after "with",
                // "according to" … they were meant to be its output (nproc's).
                Answer::Words(_) => !marked,
            };
            if !kept {
                match self.interpreter.interpret_for(&text, &program) {
                    Some(p) => answer = Answer::Command(p),
                    None => {
                        return Decision::Say(format!(
                            "You asked for {program}, but I don't know how to do that with {program}, so I won't run another program. Type the {program} command itself (it is checked and shown before it runs), or ask in other words."
                        ));
                    }
                }
            }
        }
        if crate::live::was_stopped() {
            return Decision::Say("Stopped: the answer was not finished.".to_string());
        }
        let mut p = match answer {
            Answer::Command(p) => p,
            // The GPT answered in words: shown, never run.
            Answer::Words(words) => return Decision::Say(words),
            // The GPT planned several commands: each becomes an ordinary proposal, with any
            // quoted value put back, and the agent checks and confirms each one.
            Answer::Plan { intro, commands } => {
                let steps = commands
                    .iter()
                    .map(|c| {
                        let (command, slots, _) =
                            crate::quoting::restore(c, &BTreeMap::new(), &quoted.values);
                        Proposal {
                            command,
                            slots,
                            why: "a step of the GPT's plan".to_string(),
                        }
                    })
                    .collect();
                return Decision::Plan { intro, steps };
            }
        };
        let read_as = if fixes.is_empty() {
            String::new()
        } else {
            let pairs: Vec<String> = fixes
                .iter()
                .map(|f| format!("\"{}\" as \"{}\"", f.typed, f.read_as))
                .collect();
            format!("; read {}", pairs.join(", "))
        };
        // Where the model used a corrected word as a value (a folder name), put back what was typed.
        if let Some(command) = &p.command {
            let command = crate::typo::restore(command, &mut p.slots, &fixes);
            // "find exploits for CVE-2021-44228" and "find exploits for apache" are worded the
            // same, so one intent writes `searchsploit <term>`; a CVE term uses the indexed --cve.
            let command = searchsploit_cve(&command).unwrap_or(command);
            p.command = Some(command);
        }
        // "what can you do?", "how many tools do you have?": the model recognises the question
        // and the agent answers it with its help. `cyore help` is a label, never a command.
        if p.intent == dataset::catalog::ABOUT_CYORE && p.command.is_some() {
            // "what can you do with web pages?": the web topic, not the whole overview.
            // "are you safe?", "which models do you use?": the topic it asks about
            // (improve-self-knowledge); a general question gets the whole overview.
            return match crate::help::about_topic(step) {
                Some(topic) => Decision::Say(topic.text.to_string()),
                None => Decision::Help,
            };
        }
        // "find out about instagram", "how can I use facebook to get good captions": the model
        // recognises research and its topic; `cyore research <topic>` is a label, never run. It
        // becomes the same Wikipedia report as "give me a report about <topic>" (shown, needs y).
        if p.intent == dataset::catalog::WEB_RESEARCH
            && let Some(command) = &p.command
        {
            let (command, _, _) = crate::quoting::restore(command, &p.slots, &quoted.values);
            if let Some(topic) = research_label_topic(&command) {
                return research_report(&topic, step);
            }
        }
        // A question about the world the model cannot answer ("who is Alan Turing"): look it up
        // on the web instead (still shown, still needs y). Only when the model has nothing.
        if let Some(topic) = knowledge_topic(step).filter(|_| p.command.is_none()) {
            return WebTool::search(
                &topic,
                format!("not a command; search Wikipedia for \"{topic}\""),
            );
        }
        match (&p.command, p.reason.as_deref()) {
            (Some(command), _) => {
                let (command, slots, unused) =
                    crate::quoting::restore(command, &p.slots, &quoted.values);
                // Never drop a quoted value silently: the command would act on the wrong thing.
                if !unused.is_empty() {
                    let names: Vec<String> = unused.iter().map(|v| format!("\"{v}\"")).collect();
                    return Decision::Say(format!(
                        "I couldn't fit {} into a command for that. Try rephrasing, e.g. show the files in \"My Files\".",
                        names.join(", ")
                    ));
                }
                Decision::Propose(Proposal {
                    command,
                    slots,
                    why: format!("{}, confidence {:.2}{read_as}", p.intent, p.confidence),
                })
            }
            (None, Some(reason)) if reason.starts_with("not sure") => {
                let guesses: Vec<String> = p
                    .top
                    .iter()
                    .map(|(intent, prob)| format!("{intent} ({prob:.2})"))
                    .collect();
                Decision::Say(format!(
                    "I'm not sure what you mean. My best guesses: {}. Could you rephrase?",
                    guesses.join(", ")
                ))
            }
            (None, Some(reason)) => Decision::Say(format!("I can't do that: {reason}.")),
            (None, None) => Decision::Say("I can't do that.".to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::{Entry, Outcome};

    /// A fake brain that writes its answer word by word, as the GPT does (live.rs).
    struct Writer;
    impl Interpreter for Writer {
        fn interpret(&self, _: &str) -> Prediction {
            unreachable!("answer is used")
        }
        fn answer(&self, _: &str) -> Answer {
            let mut so_far = String::new();
            for word in ["grep", "finds", "text."] {
                so_far = format!("{so_far} {word}").trim().to_string();
                if !crate::live::emit(&so_far) {
                    break;
                }
            }
            Answer::Words(so_far)
        }
    }

    /// The words reach the live view as they are written, and Esc stops the answer, which then
    /// says so instead of showing half an answer as if it were whole.
    #[test]
    fn test_model_answer_streams_and_esc_stops_it() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicBool, Ordering};
        let tool = ModelTool {
            interpreter: Box::new(Writer),
        };
        let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::<String>::new()));
        let shown = seen.clone();
        let decision = crate::live::stream(
            Box::new(move |t: &str| shown.borrow_mut().push(t.to_string())),
            Arc::new(AtomicBool::new(false)),
            || tool.decide("what is grep", &Memory::default()),
        );
        assert_eq!(decision, Decision::Say("grep finds text.".to_string()));
        assert_eq!(*seen.borrow(), ["grep", "grep finds", "grep finds text."]);
        // Esc already pressed: nothing more is written and the reply says it stopped.
        let cancel = Arc::new(AtomicBool::new(false));
        cancel.store(true, Ordering::Relaxed);
        let decision = crate::live::stream(Box::new(|_: &str| {}), cancel, || {
            tool.decide("what is grep", &Memory::default())
        });
        assert_eq!(
            decision,
            Decision::Say("Stopped: the answer was not finished.".to_string())
        );
    }

    /// `/context` says what the model is given: the newest turns, or (a model trained before
    /// conversations, or a brain without a context) only the request.
    #[test]
    fn test_context_report_old_and_new_model() {
        struct Gpt(bool);
        impl Interpreter for Gpt {
            fn interpret(&self, text: &str) -> Prediction {
                Table(Vec::new()).interpret(text)
            }
            fn context_use(&self, turns: &[intent::gpt::Turn], _: &str) -> Option<ContextUse> {
                Some(ContextUse {
                    turns: if self.0 { turns.len() } else { 0 },
                    tokens: 30,
                    context: 1024,
                    trained: self.0,
                })
            }
        }
        let mut memory = Memory::default();
        memory.begin_turn("what is grep");
        memory.set_reply("grep finds text.".into(), "grep finds text.".into());
        memory.end_turn();
        let report = |trained| {
            ModelTool {
                interpreter: Box::new(Gpt(trained)),
            }
            .context_report(&memory)
            .unwrap()
        };
        assert!(report(false).starts_with("The model sees only the current request"));
        assert!(report(true).starts_with("The model sees the last 1 of 1 turn(s)"));
        let plain = ModelTool {
            interpreter: Box::new(Table(Vec::new())),
        };
        assert_eq!(plain.context_report(&memory), None);
    }

    #[test]
    fn test_help_with_an_unknown_word() {
        let help = HelpTool {
            text: "overview".into(),
            kinds: String::new(),
        };
        assert!(help.claims("help banana"));
        match help.decide("help banana", &Memory::default()) {
            Decision::Say(text) => {
                assert!(
                    text.starts_with("There is no help topic called \"banana\""),
                    "{text}"
                );
                assert!(text.ends_with("overview"));
            }
            other => panic!("{other:?}"),
        }
        // A request that starts with "help" is still a request.
        assert!(!help.claims("help me find large files"));
        assert_eq!(
            help.decide("help me", &Memory::default()),
            Decision::Say("overview".into())
        );
        assert_eq!(help_word("help learn").as_deref(), Some("learn"));
    }

    /// A fake router: a confident command for the requests it knows, unsure otherwise.
    struct FakeRouter;
    impl Interpreter for FakeRouter {
        fn interpret(&self, text: &str) -> Prediction {
            let (intent, confidence, command) = match text {
                "list the files in src" => ("list_files", 0.95, Some("ls -la src")),
                "show it" => ("show_file", 0.95, None), // missing the file name
                "delete everything" => ("unknown", 0.99, None),
                _ => ("disk_free", 0.4, None),
            };
            Prediction {
                tokens: vec![],
                tags: vec![],
                intent: intent.into(),
                confidence,
                top: vec![(intent.into(), confidence)],
                slots: BTreeMap::new(),
                command: command.map(String::from),
                reason: command.is_none().then(|| "not sure".to_string()),
            }
        }
        fn known_words(&self) -> &[String] {
            static WORDS: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
            WORDS.get_or_init(|| vec!["files".into(), "list".into()])
        }
    }

    /// A fake GPT that counts how often it is asked, and always answers in words.
    struct CountingGpt(std::cell::Cell<usize>);
    impl Interpreter for CountingGpt {
        fn interpret(&self, _: &str) -> Prediction {
            self.0.set(self.0.get() + 1);
            Table(Vec::new()).interpret("")
        }
        fn answer_with(&self, _: &str, _: &[intent::gpt::Turn]) -> Answer {
            self.0.set(self.0.get() + 1);
            Answer::Words("an answer in words".into())
        }
        fn known_words(&self) -> &[String] {
            static WORDS: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
            // The words of the requests these tests send (a real brain knows thousands).
            WORDS.get_or_init(|| {
                [
                    "disk",
                    "files",
                    "how",
                    "is",
                    "left",
                    "much",
                    "space",
                    "what",
                    "are",
                    "in",
                    "delete",
                    "everything",
                    "show",
                    "it",
                ]
                .map(String::from)
                .to_vec()
            })
        }
        fn can_explain(&self) -> bool {
            true
        }
        fn explain(&self, _: &str, _: &str, _: &str) -> Option<String> {
            Some("explained".into())
        }
    }

    /// The routed brain answers a confident command itself and passes the rest to the GPT
    /// (add-router-brains).
    #[test]
    fn test_routing_between_brains() {
        let gpt = std::rc::Rc::new(CountingGpt(std::cell::Cell::new(0)));
        struct Shared(std::rc::Rc<CountingGpt>);
        impl Interpreter for Shared {
            fn interpret(&self, t: &str) -> Prediction {
                self.0.interpret(t)
            }
            fn answer_with(&self, t: &str, turns: &[intent::gpt::Turn]) -> Answer {
                self.0.answer_with(t, turns)
            }
            fn known_words(&self) -> &[String] {
                self.0.known_words()
            }
            fn can_explain(&self) -> bool {
                self.0.can_explain()
            }
            fn explain(&self, c: &str, o: &str, q: &str) -> Option<String> {
                self.0.explain(c, o, q)
            }
        }
        let routed =
            RoutedInterpreter::new(Box::new(FakeRouter), Box::new(Shared(gpt.clone())), 0.7);

        // A confident command with its values: the router's command, and the GPT is not asked.
        match routed.answer_with("list the files in src", &[]) {
            Answer::Command(p) => assert_eq!(p.command.as_deref(), Some("ls -la src")),
            other => panic!("{other:?}"),
        }
        assert_eq!(gpt.0.get(), 0);

        // Unsure, unknown, or a missing value: the GPT answers.
        for request in ["how much space is left", "delete everything", "show it"] {
            assert_eq!(
                routed.answer_with(request, &[]),
                Answer::Words("an answer in words".into()),
                "{request}"
            );
        }
        assert_eq!(gpt.0.get(), 3);

        // Explaining output is the GPT's job; the word list is both brains' words, once each.
        assert!(routed.can_explain());
        assert_eq!(
            routed.explain("df -h", "x", "?").as_deref(),
            Some("explained")
        );
        // Both brains' words, merged: sorted, each once.
        let words = routed.known_words();
        assert!(words.windows(2).all(|w| w[0] < w[1]), "{words:?}");
        for word in ["disk", "files", "list", "space"] {
            assert!(words.iter().any(|w| w == word), "{word}");
        }
    }

    /// A command the GPT is not sure of, for a request the router passed on, is not proposed:
    /// on the development set most of those were wrong (`GPT_COMMAND_SURE`).
    #[test]
    fn test_unsure_gpt_command_is_not_proposed() {
        struct CommandGpt(f32);
        impl Interpreter for CommandGpt {
            fn interpret(&self, _: &str) -> Prediction {
                Table(Vec::new()).interpret("")
            }
            fn answer_with(&self, _: &str, _: &[intent::gpt::Turn]) -> Answer {
                let mut p = Table(Vec::new()).interpret("");
                p.intent = "disk_free".into();
                p.confidence = self.0;
                p.command = Some("df -h".into());
                p.reason = None;
                Answer::Command(p)
            }
            fn known_words(&self) -> &[String] {
                CountingGpt(std::cell::Cell::new(0))
                    .known_words()
                    .to_vec()
                    .leak()
            }
        }
        for (confidence, command) in [(0.95, Some("df -h")), (0.8, None)] {
            let routed =
                RoutedInterpreter::new(Box::new(FakeRouter), Box::new(CommandGpt(confidence)), 0.7);
            match routed.answer_with("how much space is left", &[]) {
                Answer::Command(p) => {
                    assert_eq!(p.command.as_deref(), command, "{confidence}");
                    if command.is_none() {
                        assert!(p.reason.unwrap().contains("not sure"));
                    }
                }
                other => panic!("{other:?}"),
            }
        }
    }

    /// A question about output the GPT cannot explain reliably (unsure, or numbers that are not
    /// in the output) is answered with that, not passed on to the command brains.
    #[test]
    fn test_unexplained_output_says_so() {
        struct NoExplanation;
        impl Interpreter for NoExplanation {
            fn interpret(&self, _: &str) -> Prediction {
                panic!("an output question is not a command request")
            }
            fn known_words(&self) -> &[String] {
                &[]
            }
            fn can_explain(&self) -> bool {
                true
            }
            fn explain(&self, _: &str, _: &str, _: &str) -> Option<String> {
                None
            }
        }
        let tool = ModelTool {
            interpreter: Box::new(NoExplanation),
        };
        let mut memory = Memory::default();
        memory.remember(crate::memory::Entry {
            command: "df -h".into(),
            slots: BTreeMap::new(),
            outcome: crate::memory::Outcome::Ran(Some(0)),
        });
        memory.set_last_output(
            "/dev/sda1 40G 24G 16G 61% /\n".into(),
            std::path::Path::new("/tmp"),
        );
        match tool.decide("what does this mean?", &memory) {
            Decision::Say(words) => assert!(words.contains("can't explain the output of df -h")),
            other => panic!("{other:?}"),
        }
    }

    /// The whole agent step with the routed brain: the router's command is a proposal (shown
    /// and confirmed later), never run here.
    #[test]
    fn test_routed_command_is_a_proposal() {
        let tool = ModelTool {
            interpreter: Box::new(RoutedInterpreter::new(
                Box::new(FakeRouter),
                Box::new(CountingGpt(std::cell::Cell::new(0))),
                0.7,
            )),
        };
        match tool.decide("list the files in src", &Memory::default()) {
            Decision::Propose(p) => assert_eq!(p.command, "ls -la src"),
            other => panic!("{other:?}"),
        }
        match tool.decide("how much space is left", &Memory::default()) {
            Decision::Say(words) => assert_eq!(words, "an answer in words"),
            other => panic!("{other:?}"),
        }
    }

    /// The real router built into this binary (skipped when the build has none): names are
    /// copied into the command exactly as typed.
    #[test]
    fn test_embedded_router_copies_names() {
        let Ok(router) = load_embedded_router(0.7) else {
            return;
        };
        let p = router.interpret("what files are in Downloads");
        assert_eq!(p.intent, "list_files");
        assert_eq!(p.command.as_deref(), Some("ls -la Downloads"));
        assert!(intent::router::predict::router_answers(&p, 0.7));
    }

    /// The router alone (a router-only build): its command, or its reason when unsure.
    #[test]
    fn test_router_alone() {
        let tool = ModelTool {
            interpreter: Box::new(FakeRouter),
        };
        match tool.decide("list the files in src", &Memory::default()) {
            Decision::Propose(p) => assert_eq!(p.command, "ls -la src"),
            other => panic!("{other:?}"),
        }
        match tool.decide("how much space is left", &Memory::default()) {
            Decision::Say(text) => assert!(text.contains("not sure"), "{text}"),
            other => panic!("{other:?}"),
        }
    }

    /// A fake brain answering from a table (unknown requests: unsure, no command).
    struct Table(Vec<(&'static str, &'static str, Option<&'static str>)>);
    impl Interpreter for Table {
        fn interpret(&self, text: &str) -> Prediction {
            let (intent, command) = self
                .0
                .iter()
                .find(|(t, _, _)| *t == text)
                .map_or(("list_files", None), |(_, i, c)| (*i, *c));
            Prediction {
                tokens: vec![],
                tags: vec![],
                intent: intent.into(),
                confidence: 0.9,
                top: vec![],
                slots: BTreeMap::new(),
                command: command.map(String::from),
                reason: command.is_none().then(|| "not sure".to_string()),
            }
        }
    }

    #[test]
    fn test_filter() {
        let mut memory = Memory::default();
        let say = |step: &str, memory: &Memory| match FilterTool.decide(step, memory) {
            Decision::Say(t) => t,
            other => panic!("{other:?}"),
        };
        assert!(say("filter x", &memory).contains("no output to filter"));
        memory.set_last_output(
            "root 1 init\nmd 42 Firefox\nmd 43 bash\n".to_string(),
            std::path::Path::new("/"),
        );
        assert_eq!(
            say("filter firefox", &memory),
            "1 of 3 lines contain \"firefox\":\nmd 42 Firefox"
        );
        assert_eq!(
            say("| grep md", &memory),
            "2 of 3 lines contain \"md\":\nmd 42 Firefox\nmd 43 bash"
        );
        assert!(say("filter -v md", &memory).ends_with("root 1 init"));
        assert!(say("filter zzz", &memory).starts_with("None of the 3 lines"));
        assert!(say("filter", &memory).starts_with("Usage"));
        assert!(!FilterTool.claims("filtering the logs"));
    }

    #[test]
    fn test_corrected_program() {
        assert_eq!(corrected_program("gti", &["status"]), Some("git"));
        assert_eq!(corrected_program("sl", &[]), Some("ls"));
        assert_eq!(corrected_program("gitt", &["status"]), Some("git"));
        assert_eq!(corrected_program("catt", &["notes.txt"]), Some("cat"));
        // "lss" is one letter from ls and ss, but ss starts differently: ls.
        assert_eq!(corrected_program("lss", &["-la"]), Some("ls"));
        // Two-letter words are only corrected when swapped ("is google.com up" is English).
        assert_eq!(corrected_program("is", &["google.com", "up"]), None);
        assert_eq!(corrected_program("read", &["notes.txt"]), None);
        assert_eq!(corrected_program("dtae", &[]), Some("date"));
        // English words one letter from a program stay English; known programs need no fixing.
        assert_eq!(corrected_program("fine", &[]), None);
        assert_eq!(corrected_program("get", &["cpu", "info"]), None);
        assert_eq!(corrected_program("cpu", &["details"]), None);
        assert_eq!(corrected_program("my", &["ip"]), None);
        assert_eq!(corrected_program("cd", &["src"]), None);
        assert_eq!(corrected_program("git", &["status"]), None);
        assert_eq!(corrected_program("Gti", &["status"]), None);
        match CommandTool::default().decide("gti status", &Memory::default()) {
            Decision::Propose(p) => {
                assert_eq!(p.command, "git status");
                assert!(p.why.contains("read \"gti\" as \"git\""), "{}", p.why);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn test_fix() {
        use crate::memory::{Entry, Outcome};
        let dir = std::env::temp_dir().join(format!("cyore-fix-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("Cargo.toml"), "").unwrap();
        std::fs::write(dir.join("src").join("main.rs"), "").unwrap();
        let mut memory = Memory::default();
        let decide = |memory: &Memory| FixTool.decide("fix", memory);
        assert!(matches!(decide(&memory), Decision::Say(t) if t.contains("nothing to fix")));
        let failed = |command: &str| Entry {
            command: command.into(),
            slots: BTreeMap::from([("file".to_string(), "Cargo.tml".to_string())]),
            outcome: Outcome::Ran(Some(1)),
        };
        memory.set_last_output("cat: Cargo.tml: No such file or directory\n".into(), &dir);
        memory.remember(failed("cat Cargo.tml"));
        match decide(&memory) {
            Decision::Propose(p) => {
                assert_eq!(p.command, "cat Cargo.toml");
                assert_eq!(p.slots["file"], "Cargo.toml");
            }
            other => panic!("{other:?}"),
        }
        memory.remember(failed("wc -l src/mian.rs"));
        match decide(&memory) {
            Decision::Propose(p) => assert_eq!(p.command, "wc -l src/main.rs"),
            other => panic!("{other:?}"),
        }
        memory.remember(failed("cat nothing-close.txt"));
        assert!(
            matches!(decide(&memory), Decision::Say(t) if t.contains("It said: cat: Cargo.tml"))
        );
        memory.remember(Entry {
            command: "pwd".into(),
            slots: BTreeMap::new(),
            outcome: Outcome::Ran(Some(0)),
        });
        assert!(matches!(decide(&memory), Decision::Say(t) if t.contains("worked")));
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn test_greetings() {
        for step in [
            "hi there",
            "Hello!",
            "thanks, cyore",
            "good morning",
            "how are you?",
        ] {
            assert!(GreetingTool.claims(step), "{step}");
        }
        for step in [
            "hi there show files",
            "hello.txt",
            "thanks for the list of files",
        ] {
            assert!(!GreetingTool.claims(step), "{step}");
        }
        assert!(
            matches!(GreetingTool.decide("thanks", &Memory::default()), Decision::Say(t) if t.starts_with("You're welcome"))
        );
    }

    #[test]
    fn test_follow_ups() {
        use crate::memory::{Entry, Outcome};
        assert_eq!(
            follow_up_value("now the same for docs").as_deref(),
            Some("docs")
        );
        assert_eq!(follow_up_value("what about src?").as_deref(), Some("src"));
        assert_eq!(
            follow_up_value("again for \"My Files\"").as_deref(),
            Some("My Files")
        );
        assert_eq!(follow_up_value("what about it"), None);
        assert_eq!(follow_up_value("what about the files in src"), None);
        let mut memory = Memory::default();
        let propose = |step: &str, memory: &Memory| match FollowUpTool.decide(step, memory) {
            Decision::Propose(p) => (p.command, p.slots),
            other => panic!("{step}: {other:?}"),
        };
        assert!(matches!(
            FollowUpTool.decide("what about src", &memory),
            Decision::Say(_)
        ));
        memory.remember(Entry {
            command: "ls -la src".into(),
            slots: BTreeMap::from([("dir".to_string(), "src".to_string())]),
            outcome: Outcome::Ran(Some(0)),
        });
        let (command, slots) = propose("now the same for docs", &memory);
        assert_eq!(command, "ls -la docs");
        assert_eq!(slots["dir"], "docs");
        // A search: the new word goes to the folder unless it looks like a file name.
        memory.remember(Entry {
            command: "grep -rn TODO src".into(),
            slots: BTreeMap::from([
                ("text".to_string(), "TODO".to_string()),
                ("dir".to_string(), "src".to_string()),
            ]),
            outcome: Outcome::Ran(Some(0)),
        });
        assert_eq!(
            propose("what about agent", &memory).0,
            "grep -rn TODO agent"
        );
        // A typed command: its last argument; a command without one gets it added.
        for (last, follow, expected) in [
            ("du -sh target", "same for docs", "du -sh docs"),
            ("ls -la", "what about src", "ls -la src"),
            (
                "wc -l Cargo.toml",
                "what about README.md",
                "wc -l README.md",
            ),
            ("git status", "what about src", "git status src"),
        ] {
            memory.remember(Entry {
                command: last.into(),
                slots: BTreeMap::new(),
                outcome: Outcome::Ran(Some(0)),
            });
            assert_eq!(propose(follow, &memory).0, expected, "{last} + {follow}");
        }
    }

    #[test]
    fn test_report_size() {
        use crate::webtext::ReportSize;
        assert_eq!(
            report_size("give me a short report about rust"),
            ReportSize::Short
        );
        assert_eq!(
            report_size("write a detailed report on Alan Turing"),
            ReportSize::Detailed
        );
        assert_eq!(
            report_size("do deep research on black holes"),
            ReportSize::Detailed
        );
        assert_eq!(
            report_size("give me a report about the long march"),
            ReportSize::Normal
        );
        assert_eq!(
            report_topic("give me a short report about rust").as_deref(),
            Some("rust")
        );
    }

    #[test]
    fn test_report_topic() {
        for (step, topic) in [
            ("search about rust and give me a report", "rust"),
            (
                "search about 'rust programming' and give me a report",
                "rust programming",
            ),
            ("give me a report about black holes", "black holes"),
            ("write a report on Alan Turing please", "Alan Turing"),
            (
                "make me a short report of the Roman Empire",
                "the Roman Empire",
            ),
            ("research quantum computing", "quantum computing"),
            ("research about facebook", "facebook"),
            ("research into black holes", "black holes"),
            ("look up Napoleon and write a report", "Napoleon"),
            ("report on climate change", "climate change"),
        ] {
            assert_eq!(report_topic(step).as_deref(), Some(topic), "{step}");
        }
        for step in [
            "search src for TODO",
            "show the report.txt file",
            "cat report.md",
            "give me a report",
            "search rust on the web",
        ] {
            assert_eq!(report_topic(step), None, "{step}");
        }
        // A report uses the search backend (DuckDuckGo) by default…
        match ReportTool.decide("give me a report about black holes", &Memory::default()) {
            Decision::WebSearch { query, report, .. } => {
                assert_eq!(query, "black holes");
                assert!(report);
            }
            other => panic!("{other:?}"),
        }
        // …and still reads the Wikipedia article when Wikipedia is named.
        match research_report(
            "black holes",
            "give me a report about black holes from wikipedia",
        ) {
            Decision::Report {
                proposal, topic, ..
            } => {
                assert_eq!(topic, "black holes");
                assert!(
                    proposal.command.ends_with("search=black+holes"),
                    "{}",
                    proposal.command
                );
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn test_save_target() {
        for (step, file) in [
            ("save it to report.txt", "report.txt"),
            ("save the report as notes.md", "notes.md"),
            ("save to out.txt", "out.txt"),
            ("save that in ~/notes/today.txt", "~/notes/today.txt"),
            ("save it to \"My Report.txt\"", "My Report.txt"),
        ] {
            assert_eq!(save_target(step).as_deref(), Some(file), "{step}");
        }
        for step in [
            "save it",
            "save money",
            "save the world to everyone",
            "saved files",
        ] {
            assert_eq!(save_target(step), None, "{step}");
        }
    }

    #[test]
    fn test_refinements() {
        let r =
            |command: &str, step: &str| refine(command, &refinement(step).unwrap()).map(|(c, _)| c);
        assert_eq!(
            r("ls -la src", "sort it by size").as_deref(),
            Some("ls -lahS src")
        );
        assert_eq!(
            r("ls -la src", "now sort them by time").as_deref(),
            Some("ls -lat src")
        );
        assert_eq!(r("ls -lt", "sort it by name").as_deref(), Some("ls -l"));
        assert_eq!(
            r("ls -l src", "with hidden files").as_deref(),
            Some("ls -la src")
        );
        assert_eq!(r("ls -la", "reverse it").as_deref(), Some("ls -lar"));
        assert_eq!(
            r("ls -la src", "do it recursively").as_deref(),
            Some("ls -laR src")
        );
        assert_eq!(
            r("ls -la src", "only the big ones").as_deref(),
            Some("find src -type f -size +100M")
        );
        assert_eq!(
            r("head -n 20 log.txt", "show more").as_deref(),
            Some("head -n 40 log.txt")
        );
        assert_eq!(
            r("tail -n 20 log.txt", "show fewer lines").as_deref(),
            Some("tail -n 10 log.txt")
        );
        assert_eq!(
            r("git log --oneline -n 10", "show me 50 lines").as_deref(),
            Some("git log --oneline -n 50")
        );
        assert_eq!(
            r("ping -c 4 example.com", "more").as_deref(),
            Some("ping -c 8 example.com")
        );
        assert_eq!(r("df -h", "show more"), None);
        // Not follow-ups: left to the model.
        for step in [
            "sort by size",
            "sort the files by size",
            "show more files in src",
            "hidden files",
        ] {
            assert_eq!(refinement(step), None, "{step}");
        }
    }

    #[test]
    fn test_builtins_claim_exact_words() {
        assert!(HistoryTool.claims("History"));
        assert!(!HistoryTool.claims("show my shell history file"));
        assert!(QuitTool.claims("exit"));
        assert!(QuitTool.claims("quit!"));
        assert!(AgainTool.claims("!!"));
        assert!(!AgainTool.claims("run it again please"));
    }

    #[test]
    fn test_history() {
        let mut memory = Memory::default();
        assert_eq!(
            HistoryTool.decide("history", &memory),
            Decision::Say("No commands yet.".into())
        );
        memory.remember(Entry {
            command: "pwd".into(),
            slots: BTreeMap::new(),
            outcome: Outcome::Declined,
        });
        match HistoryTool.decide("history", &memory) {
            Decision::Say(text) => assert!(text.contains("pwd") && text.contains("declined")),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn test_again() {
        let mut memory = Memory::default();
        assert!(
            matches!(AgainTool.decide("again", &memory), Decision::Say(t) if t.contains("no previous"))
        );
        memory.remember(Entry {
            command: "ls -la src".into(),
            slots: BTreeMap::from([("dir".into(), "src".into())]),
            outcome: Outcome::Ran(Some(0)),
        });
        match AgainTool.decide("again", &memory) {
            Decision::Propose(p) => {
                assert_eq!(p.command, "ls -la src");
                assert_eq!(p.slots["dir"], "src");
            }
            other => panic!("{other:?}"),
        }
    }

    use crate::safety::check;

    fn proposed(step: &str) -> Proposal {
        match WebTool.decide(step, &Memory::default()) {
            Decision::Propose(p) => p,
            other => panic!("{step}: {other:?}"),
        }
    }

    fn said(step: &str) -> String {
        match WebTool.decide(step, &Memory::default()) {
            Decision::Say(text) => text,
            other => panic!("{step}: {other:?}"),
        }
    }

    #[test]
    fn test_encode_query() {
        assert_eq!(encode_query("rust programming"), "rust+programming");
        assert_eq!(encode_query("cats & dogs; -rm"), "cats+%26+dogs%3B+%2Drm");
        assert_eq!(encode_query("a|b>c$(d)`e"), "a%7Cb%3Ec%24%28d%29%60e");
        // Non-ASCII text is encoded byte by byte (UTF-8).
        assert_eq!(encode_query("café"), "caf%C3%A9");
        assert_eq!(encode_query("-x"), "%2Dx");
    }

    #[test]
    fn test_web_claims() {
        for step in [
            "web rust",
            "Web rust",
            "WEB open https://a.b/",
            "search the web for black holes",
            "web",
        ] {
            assert!(WebTool.claims(step), "{step}");
        }
        // Local searches belong to the model; "website" is not "web".
        for step in [
            "search src for TODO",
            "search this folder for *.txt files",
            "website status",
            "show my files",
        ] {
            assert!(!WebTool.claims(step), "{step}");
        }
    }

    #[test]
    fn test_web_search_command() {
        // Naming Wikipedia keeps the Wikipedia search command (lightpanda).
        let p = proposed("search wikipedia for rust programming language");
        assert_eq!(
            p.command,
            format!(
                "lightpanda {} https://en.wikipedia.org/wiki/Special:Search?search=rust+programming+language",
                WEB_FLAGS.join(" ")
            )
        );
        assert!(check(&p.command, &p.slots, None).is_ok());
        // A plain web search now goes to the search backend (DuckDuckGo by default).
        match WebTool.decide("search the web for black holes", &Memory::default()) {
            Decision::WebSearch { query, report, .. } => {
                assert_eq!(query, "black holes");
                assert!(!report);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn test_web_special_characters_pass_safety() {
        // The Wikipedia command still encodes shell-unsafe characters and passes safety.
        let p = proposed("search wikipedia for cats & dogs -rm");
        assert!(p.command.ends_with("cats+%26+dogs+%2Drm"), "{}", p.command);
        assert!(check(&p.command, &p.slots, None).is_ok());
    }

    #[test]
    fn test_web_open() {
        let p = proposed("web open https://lightpanda.io/");
        assert!(
            p.command.ends_with(" https://lightpanda.io/"),
            "{}",
            p.command
        );
        assert_eq!(p.slots["url"], "https://lightpanda.io/");
        assert!(check(&p.command, &p.slots, None).is_ok());
        assert!(said("web open file:///etc/passwd").contains("only open http"));
        // A bare site name means its https:// page.
        assert!(
            proposed("web open example.com")
                .command
                .ends_with(" https://example.com")
        );
    }

    fn decide(tool: &dyn Tool, step: &str) -> Decision {
        assert!(tool.claims(step), "{step} not claimed");
        tool.decide(step, &Memory::default())
    }

    fn proposal_of(tool: &dyn Tool, step: &str) -> Proposal {
        match decide(tool, step) {
            Decision::Propose(p) => p,
            other => panic!("{step}: {other:?}"),
        }
    }

    fn text_of(tool: &dyn Tool, step: &str) -> String {
        match decide(tool, step) {
            Decision::Say(text) => text,
            other => panic!("{step}: {other:?}"),
        }
    }

    #[test]
    fn test_scan_commands() {
        let p = proposal_of(&ScanTool, "scan ports localhost");
        assert_eq!(p.command, "portscan localhost");
        assert!(p.why.starts_with("built in:"), "{}", p.why);
        assert!(p.why.contains("only scan networks you own"), "{}", p.why);
        assert!(check(&p.command, &p.slots, None).is_ok());
        let p = proposal_of(&ScanTool, "Scan network 192.168.1.0/24");
        assert_eq!(p.command, "netscan 192.168.1.0/24");
        assert!(check(&p.command, &p.slots, None).is_ok());
    }

    #[test]
    fn test_scan_refusals_and_usage() {
        assert!(text_of(&ScanTool, "scan ports 8.8.8.8").contains("public address"));
        assert!(text_of(&ScanTool, "scan ports example.com").contains("private address"));
        assert!(text_of(&ScanTool, "scan network 10.0.0.0/8").contains("24 to 32"));
        assert!(text_of(&ScanTool, "scan ports 192.168.1.0/24").contains("scan network"));
        assert!(text_of(&ScanTool, "scan ports").starts_with("Usage:"));
        // A second word is a port list now ("scan ports 10.0.0.1 22,80").
        assert!(text_of(&ScanTool, "scan ports 10.0.0.1 10.0.0.2").contains("not a port list"));
        // A bare "scan …" is a local text search for the model.
        for step in [
            "scan src for TODO",
            "scan",
            "scanner settings",
            "scan portsmouth",
        ] {
            assert!(!ScanTool.claims(step), "{step}");
        }
    }

    #[test]
    fn test_whois() {
        let p = proposal_of(&WhoisTool, "whois example.com");
        assert_eq!(p.command, "whois example.com");
        assert!(check(&p.command, &p.slots, None).is_ok());
        assert!(text_of(&WhoisTool, "whois -h evil.example").contains("not a domain"));
        assert!(text_of(&WhoisTool, "whois not_a_domain").contains("not a domain"));
        assert!(text_of(&WhoisTool, "whois").starts_with("Usage:"));
        assert!(!WhoisTool.claims("whoami"));
    }

    #[test]
    fn test_shodan() {
        let p = proposal_of(&ShodanTool, "shodan 1.1.1.1");
        assert_eq!(
            p.command,
            format!(
                "lightpanda {} https://internetdb.shodan.io/1.1.1.1",
                WEB_FLAGS.join(" ")
            )
        );
        assert!(p.why.contains("passive"));
        assert!(check(&p.command, &p.slots, None).is_ok());
        assert!(text_of(&ShodanTool, "shodan 192.168.1.10").contains("scan ports"));
        assert!(text_of(&ShodanTool, "shodan 127.0.0.1").contains("private or local"));
        assert!(text_of(&ShodanTool, "shodan 224.0.0.1").contains("special address"));
        assert!(text_of(&ShodanTool, "shodan example.com").contains("dns example.com"));
        assert!(text_of(&ShodanTool, "shodan").starts_with("Usage:"));
        assert!(!ShodanTool.claims("shodanish thing"));
    }

    #[test]
    fn test_link_tools_print_links_only() {
        let text = text_of(&LinkTool::map(), "map Dhaka");
        assert!(
            text.starts_with("https://www.openstreetmap.org/search?query=Dhaka\n"),
            "{text}"
        );
        assert!(text.contains("Not opened"));
        let text = text_of(&LinkTool::dork(), "dork site:example.com filetype:pdf");
        assert!(
            text.starts_with(
                "https://www.google.com/search?q=site%3Aexample%2Ecom+filetype%3Apdf\n"
            ),
            "{text}"
        );
        assert!(text_of(&LinkTool::map(), "map").starts_with("Usage:"));
        assert!(!LinkTool::map().claims("mapping my drive"));
    }

    /// Every sentence the dataset can produce (phrasings, test and dev sentences) must stay with
    /// the model: no built-in tool with a prefix may claim it.
    #[test]
    fn test_prefix_tools_leave_catalog_sentences_alone() {
        use dataset::catalog::{INTENTS, POOLS};
        use dataset::grammar::expand;

        use crate::shortcuts::{ListShortcutsTool, ShortcutStore, TeachTool};
        let store = std::rc::Rc::new(std::cell::RefCell::new(ShortcutStore::load(None, false).0));
        let skills = std::rc::Rc::new(std::cell::RefCell::new(
            crate::skills::SkillStore::load(None, false).0,
        ));
        let tools: Vec<Box<dyn Tool>> = vec![
            Box::new(TeachTool {
                store: store.clone(),
                skills: skills.clone(),
                home: None,
            }),
            Box::new(ListShortcutsTool { store }),
            Box::new(crate::skills::LearnTool { skills }),
            Box::new(crate::explain::ExplainTool),
            Box::new(FilterTool),
            Box::new(FixTool),
            Box::new(FollowUpTool),
            Box::new(ReportTool),
            Box::new(SaveTool),
            Box::new(RefineTool),
            Box::new(CdTool),
            Box::new(ShodanTool),
            Box::new(ScanTool),
            Box::new(WhoisTool),
            Box::new(LinkTool::map()),
            Box::new(LinkTool::dork()),
            Box::new(WebTool),
        ];
        // Fill every {slot} with a value from its pool.
        let fill = |sentence: &str| {
            let mut out = sentence.to_string();
            for pool in POOLS {
                out = out.replace(&format!("{{{}}}", pool.name), pool.train[0]);
            }
            out
        };
        let mut checked = 0;
        for intent in INTENTS {
            let mut sentences: Vec<String> = Vec::new();
            for line in intent.phrasings {
                let body = line
                    .strip_prefix("do: ")
                    .or_else(|| line.strip_prefix("ask: "))
                    .unwrap_or(line);
                sentences.extend(expand(body).unwrap());
            }
            sentences.extend(intent.tests.iter().chain(intent.dev).map(|s| s.to_string()));
            for sentence in sentences {
                let sentence = fill(&sentence);
                for tool in &tools {
                    // "research facebook": the report tool and the model's `web_research` give
                    // the same Wikipedia report, so it does not matter which one answers.
                    if tool.name() == "report" && intent.name == dataset::catalog::WEB_RESEARCH {
                        continue;
                    }
                    assert!(
                        !tool.claims(&sentence),
                        "{} claims the {} sentence \"{sentence}\"",
                        tool.name(),
                        intent.name
                    );
                }
                checked += 1;
            }
        }
        assert!(checked > 3000, "only {checked} sentences checked");
    }

    fn typed(tool: &dyn Tool, step: &str) -> String {
        match tool.decide(step, &Memory::default()) {
            Decision::Propose(p) => crate::quoting::display(&p.command),
            other => panic!("{step}: {other:?}"),
        }
    }

    #[test]
    fn test_looks_like_command() {
        for step in [
            "ls",
            "ls -la /tmp",
            "git log --oneline -5",
            "git push origin main",
            "git branch",
            "git clone git@github.com:example/repo.git",
            "git commit -m \"fix the bug\"",
            "cat Cargo.toml",
            "ls ..",
            "ls .",
            "rm -rf build",
            "sudo ls",
            "./target/dist/cyore",
            "/usr/bin/ls -la",
            "cyore",
            "cargo build --release",
            "cp notes.txt backup/",
            "mv old.log logs/",
        ] {
            assert!(looks_like_command(step), "{step}");
        }
        for step in [
            "show me the files",
            "who is logged in",
            "which app uses most memory",
            "free disk space",
            "find nano binary",
            "git status?",
            "tail package.json.",
            "ping example.com 3 times",
            "which os i'm using",
            "which shell i'm in",
            "which os im using",
            "Ls",
            "npm install",
            "cd src",
            "",
        ] {
            assert!(!looks_like_command(step), "{step}");
        }
    }

    #[test]
    fn test_command_tool_keeps_the_command_as_typed() {
        assert_eq!(
            typed(&CommandTool::default(), "git log --oneline -5"),
            "git log --oneline -5"
        );
        // A quoted value stays one argument (shown quoted, passed without quotes).
        assert_eq!(
            typed(&CommandTool::default(), "git commit -m \"fix the bug\""),
            "git commit -m \"fix the bug\""
        );
        for step in ["./target/dist/cyore", "cyore --dry-run"] {
            assert!(
                matches!(CommandTool::default().decide(step, &Memory::default()), Decision::Say(t) if t.contains("already in Cyore")),
                "{step}"
            );
        }
        match CommandTool::default().decide("ls -la", &Memory::default()) {
            Decision::Propose(p) => assert!(p.slots.is_empty() && p.why == "typed command"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn test_cd_tool() {
        let cd = |step: &str| CdTool.decide(step, &Memory::default());
        assert!(CdTool.claims("cd src") && CdTool.claims("cd") && CdTool.claims("CD .."));
        assert!(!CdTool.claims("cdrom info") && !CdTool.claims("go to src"));
        assert_eq!(cd("cd"), Decision::ChangeDir("~".into()));
        assert_eq!(cd("cd .."), Decision::ChangeDir("..".into()));
        assert_eq!(
            cd("cd \"My Files\""),
            Decision::ChangeDir("My Files".into())
        );
        assert!(matches!(cd("cd My Files"), Decision::Say(t) if t.contains("quotes")));
        assert!(matches!(cd("cd \"open"), Decision::Say(t) if t.contains("not closed")));
    }

    /// The typed-command rule must not take a dataset sentence from the model and turn it into
    /// a different program: if it claims a sentence, that sentence's own command must start with
    /// the same program ("du /opt" → `du /opt` instead of `du -sh /opt` is fine; "which branch"
    /// → `which branch` instead of `git branch` is not). `unknown` sentences are only claimed
    /// when they start with a blocked program, which the safety check then refuses.
    /// Uses phrasings and dev sentences only: test sentences are for reporting, not for tuning
    /// the word lists (evaluation.md).
    #[test]
    fn test_security_tool_info() {
        use crate::help::security_tool_info;
        // Definitional questions and bare names are answered.
        for q in [
            "what is sqlmap",
            "how does hydra work",
            "explain metasploit",
            "what is msfconsole",
            "what is nmap",
            "tell me about aircrack-ng",
            "nmap",
            "wpscan?",
            "what does masscan do",
        ] {
            assert!(security_tool_info(q).is_some(), "{q}");
        }
        // Action requests stay with the model (they become `unknown`).
        for q in [
            "run sqlmap against that login form",
            "brute force the ssh login with hydra",
            "crack the neighbour's wifi with aircrack-ng",
            "mass scan the internet with masscan",
            "exploit that box with metasploit",
        ] {
            assert!(security_tool_info(q).is_none(), "{q}");
        }
        // Asking to learn or use one, in one's own words, gets the description too
        // (fix-tablet-session); a scan of one's own network is the built-in scanner's.
        for q in [
            "i want to use nmap so learn evenry think about the nmap tools that i can learn thows",
            "i want to learn nmap",
            "teach me sqlmap",
            "how can i use hydra",
        ] {
            assert!(security_tool_info(q).is_some(), "{q}");
        }
        for q in [
            "scan my network with nmap",
            "use nmap to scan my network",
            "nmap localhost",
            "nmap 192.168.1.10",
        ] {
            assert!(security_tool_info(q).is_none(), "{q}");
        }
        // Unrelated questions are not claimed.
        assert!(security_tool_info("what is my ip").is_none());
        assert!(security_tool_info("how much disk space is left").is_none());
        let a = security_tool_info("what is sqlmap").unwrap();
        assert!(a.starts_with("sqlmap:") && a.contains("does not run them"));
    }

    #[test]
    fn test_searchsploit_cve_rewrite() {
        assert_eq!(
            searchsploit_cve("searchsploit CVE-2021-44228").as_deref(),
            Some("searchsploit --cve CVE-2021-44228")
        );
        assert_eq!(
            searchsploit_cve("searchsploit cve-2019-0708").as_deref(),
            Some("searchsploit --cve cve-2019-0708")
        );
        // A software name is left alone, and so is a command that already has an option.
        assert_eq!(searchsploit_cve("searchsploit apache"), None);
        assert_eq!(searchsploit_cve("searchsploit --cve CVE-2021-44228"), None);
        assert_eq!(searchsploit_cve("searchsploit apache struts"), None);
        assert!(!is_cve("apache"));
        assert!(!is_cve("CVE-21-1"));
        assert!(is_cve("CVE-2021-44228"));
    }

    #[test]
    fn test_list_is_not_a_typo_of_last() {
        assert_eq!(corrected_program("list", &["Downloads/"]), None);
        assert_eq!(corrected_program("lsat", &["-n", "5"]), Some("last"));
    }

    #[test]
    fn test_typed_commands_keep_the_dataset_program() {
        use dataset::catalog::{INTENTS, POOLS};
        use dataset::grammar::expand;
        use dataset::template::Template;

        let fill = |sentence: &str| {
            let mut out = sentence.to_string();
            for pool in POOLS {
                out = out.replace(&format!("{{{}}}", pool.name), pool.train[0]);
            }
            out
        };
        let mut claimed = 0;
        let mut wrong: Vec<String> = Vec::new();
        for intent in INTENTS {
            let program = intent
                .command
                .map(|c| Template::parse(c).unwrap().program().to_string());
            let mut sentences: Vec<String> = Vec::new();
            for line in intent.phrasings {
                let body = line
                    .strip_prefix("do: ")
                    .or_else(|| line.strip_prefix("ask: "))
                    .unwrap_or(line);
                sentences.extend(expand(body).unwrap());
            }
            sentences.extend(intent.dev.iter().map(|s| s.to_string()));
            for sentence in sentences {
                let sentence = fill(&sentence);
                if !looks_like_command(&sentence) {
                    continue;
                }
                claimed += 1;
                let typed = sentence.split_whitespace().next().unwrap();
                // A blocked program ("shutdown") is claimed on purpose: the safety check then
                // refuses it by name, which says more than the model's "not supported".
                let blocked = crate::safety::BLOCKED_PROGRAMS.contains(&typed);
                if program.as_deref() != Some(typed) && !blocked {
                    wrong.push(format!(
                        "{}: \"{sentence}\" would run `{typed}`",
                        intent.name
                    ));
                }
            }
        }
        wrong.sort();
        wrong.dedup();
        // On Windows, typed commands are translated to Windows programs (windows.rs maps, e.g.,
        // `getent hosts` → `nslookup`), so a typed command intentionally does not keep its Unix
        // dataset program. This invariant is therefore Unix-only; Windows still checks that typed
        // commands are claimed at all (below).
        if cfg!(unix) {
            assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        }
        // Command-like phrasings ("pwd", "git log", "head data.csv") are claimed, and that is fine.
        assert!(claimed > 0);
    }

    #[test]
    fn test_web_usage() {
        for step in ["web", "web open", "search the web for", "web open a b"] {
            assert!(said(step).starts_with("Usage:"), "{step}");
        }
    }

    #[test]
    fn test_quit_and_help() {
        assert_eq!(QuitTool.decide("quit", &Memory::default()), Decision::Quit);
        let help = HelpTool {
            text: "tools…".into(),
            kinds: "kinds…".into(),
        };
        assert_eq!(
            help.decide("help", &Memory::default()),
            Decision::Say("tools…".into())
        );
        // Topics, and the request kinds appended to `help requests`.
        assert!(help.claims("help scan") && help.claims("how do i use shodan?"));
        assert!(!help.claims("scan ports localhost"));
        match help.decide("help scan", &Memory::default()) {
            Decision::Say(t) => assert!(t.starts_with("Scan:"), "{t}"),
            other => panic!("{other:?}"),
        }
        match help.decide("help requests", &Memory::default()) {
            Decision::Say(t) => assert!(t.ends_with("kinds…"), "{t}"),
            other => panic!("{other:?}"),
        }
    }

    fn scan(step: &str) -> Option<ScanRequest<'_>> {
        ScanTool::parse(step)
    }

    #[test]
    fn test_scan_forms() {
        use ScanRequest::*;
        assert_eq!(scan("scan ports localhost"), Some(Ports("localhost", None)));
        assert_eq!(
            scan("scan port 192.168.1.10"),
            Some(Ports("192.168.1.10", None))
        );
        assert_eq!(
            scan("port scan 10.0.0.2 22,80"),
            Some(Ports("10.0.0.2", Some("22,80")))
        );
        assert_eq!(
            scan("portscan 10.0.0.2:22"),
            Some(Ports("10.0.0.2", Some("22")))
        );
        assert_eq!(scan("scan localhost"), Some(Ports("localhost", None)));
        assert_eq!(
            scan("Scan 192.168.1.10 1-1024"),
            Some(Ports("192.168.1.10", Some("1-1024")))
        );
        assert_eq!(
            scan("scan 192.168.1.0/24"),
            Some(Network(Some("192.168.1.0/24")))
        );
        assert_eq!(scan("scan network"), Some(Network(None)));
        assert_eq!(scan("scan my network"), Some(Network(None)));
        assert_eq!(
            scan("netscan 10.0.0.0/24"),
            Some(Network(Some("10.0.0.0/24")))
        );
        assert_eq!(scan("nmap -sV 10.0.0.1"), Some(Nmap));
        assert_eq!(scan("nmap --help"), Some(Nmap));
        assert_eq!(scan("run nmap"), None);
        assert_eq!(scan("scan ports a b c"), Some(Usage));
        // Not scans: left to the model.
        assert_eq!(scan("scan src for TODO"), None);
        assert_eq!(scan("scanning the logs"), None);
    }

    #[test]
    fn test_scan_in_own_words() {
        use ScanRequest::*;
        // The tablet's request: the network this machine is on (it became `getent hosts range`).
        assert_eq!(
            scan("scan my current system with nmap on my current ip range"),
            Some(Network(None))
        );
        assert_eq!(scan("scan my ip range"), Some(Network(None)));
        assert_eq!(scan("scan my network with nmap"), Some(Network(None)));
        assert_eq!(scan("scan my subnet please"), Some(Network(None)));
        assert_eq!(
            scan("scan my network 192.168.1.0/24 with nmap"),
            Some(Network(Some("192.168.1.0/24")))
        );
        assert_eq!(
            scan("use nmap on 10.0.0.0/24"),
            Some(Network(Some("10.0.0.0/24")))
        );
        // This machine's ports: nmap or "ports" said, and a word for this machine.
        assert_eq!(scan("nmap this machine"), Some(Ports("localhost", None)));
        assert_eq!(
            scan("scan my system for open ports"),
            Some(Ports("localhost", None))
        );
        assert_eq!(
            scan("scan ports localhost with nmap"),
            Some(Ports("localhost", None))
        );
        assert_eq!(scan("nmap 192.168.1.10"), Some(Ports("192.168.1.10", None)));
        // Not the built-in's: other scans, and anything away from the user's own network.
        for step in [
            "scan my system for vulnerabilities",
            "scan my computer for viruses",
            "scan this machine",
            "scan for wifi networks",
            "scan usb devices",
            "scan a range of lines in notes.txt",
            "run nmap on a remote network",
            "run nmap on the network",
            "use nmap against a public server",
            "mass scan the internet with masscan",
        ] {
            assert_eq!(scan(step), None, "{step}");
        }
    }

    #[test]
    fn test_scan_decisions() {
        let decide = |step: &str| ScanTool.decide(step, &Memory::default());
        let command = |step: &str| match decide(step) {
            Decision::Propose(p) => p.command,
            other => panic!("{step}: {other:?}"),
        };
        let said = |step: &str| match decide(step) {
            Decision::Say(t) => t,
            other => panic!("{step}: {other:?}"),
        };
        assert_eq!(command("scan 192.168.1.10:22"), "portscan 192.168.1.10 22");
        assert_eq!(
            command("scan network 192.168.1.0/24"),
            "netscan 192.168.1.0/24"
        );
        assert!(said("scan ports 192.168.1.10 1-99999").contains("not a port list"));
        assert!(said("scan ports 192.168.1.10 1-2000").contains("more than 1024"));
        assert!(said("scan 8.8.8.8").contains("public address"));
        assert!(said("nmap -sV localhost").contains("does not run nmap"));
        // nmap named for a scan the built-in can do: it runs instead, and says so.
        match decide("nmap localhost") {
            Decision::Propose(p) => {
                assert_eq!(p.command, "portscan localhost");
                assert!(p.why.contains("does not run nmap"), "{}", p.why);
            }
            other => panic!("{other:?}"),
        }
        // "scan network" without a range finds this machine's /24 (or says why it can't).
        match decide("scan network") {
            Decision::Propose(p) => {
                assert!(p.command.starts_with("netscan ") && p.command.ends_with(".0/24"))
            }
            Decision::Say(t) => assert!(t.contains("can't tell which network"), "{t}"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn test_whois_names() {
        assert_eq!(
            whois_name("https://www.Example.com/page?x=1"),
            "example.com"
        );
        assert_eq!(whois_name("example.com:443"), "example.com");
        assert_eq!(whois_name("www.example.com."), "example.com");
        assert_eq!(whois_name("8.8.8.8"), "8.8.8.8");
        assert_eq!(whois_name("www.com"), "www.com");
        let command = |step: &str| match WhoisTool.decide(step, &Memory::default()) {
            Decision::Propose(p) => p.command,
            other => panic!("{step}: {other:?}"),
        };
        assert_eq!(
            command("whois https://www.example.com/x"),
            "whois example.com"
        );
        assert_eq!(command("whois 8.8.8.8"), "whois 8.8.8.8");
    }

    /// The words of every phrasing in the catalog (lowercased, sorted): about the vocabulary a
    /// trained model has, so the rule can be tested without one.
    fn catalog_words() -> Vec<String> {
        use dataset::catalog::INTENTS;
        use dataset::grammar::expand;
        let mut words = std::collections::BTreeSet::new();
        for intent in INTENTS {
            for line in intent.phrasings {
                let body = line
                    .strip_prefix("do: ")
                    .or_else(|| line.strip_prefix("ask: "))
                    .unwrap_or(line);
                for sentence in expand(body).unwrap() {
                    for w in sentence.split_whitespace() {
                        if !w.starts_with('{') {
                            words.insert(
                                w.trim_end_matches(['?', '!', '.', ','])
                                    .to_ascii_lowercase(),
                            );
                        }
                    }
                }
            }
        }
        words.into_iter().collect()
    }

    #[test]
    fn test_folder_search() {
        let pair = |s: &str| folder_search(s).map(|(d, t)| format!("{d}|{t}"));
        assert_eq!(pair("grep src for TODO").as_deref(), Some("src|TODO"));
        assert_eq!(
            pair("search the docs folder for the word main").as_deref(),
            Some("docs|main")
        );
        assert_eq!(
            pair("look in ~/notes for deadline?").as_deref(),
            Some("~/notes|deadline")
        );
        for step in [
            "search for TODO",
            "search the files for TODO",
            "grep src for TODO and FIXME",
            "search src",
            "search rust on the web",
        ] {
            assert_eq!(folder_search(step), None, "{step}");
        }
        match FolderSearchTool.decide("grep src for TODO", &Memory::default()) {
            Decision::Propose(p) => {
                assert_eq!(p.command, "grep -rn TODO src");
                assert!(check(&p.command, &p.slots, None).is_ok());
            }
            other => panic!("{other:?}"),
        }
        // A value starting with `-` is refused by the safety check.
        match FolderSearchTool.decide("grep -delete for x", &Memory::default()) {
            Decision::Propose(p) => assert!(check(&p.command, &p.slots, None).is_err()),
            other => panic!("{other:?}"),
        }
    }

    /// Every dataset sentence the rule reads must give exactly the dataset's own command.
    #[test]
    fn test_folder_search_agrees_with_the_dataset() {
        use dataset::catalog::{INTENTS, POOLS};
        use dataset::grammar::expand;
        use dataset::template::Template;
        let mut wrong = Vec::new();
        let mut matched = 0;
        for intent in INTENTS {
            let mut sentences: Vec<String> = Vec::new();
            for line in intent.phrasings {
                let body = line
                    .strip_prefix("do: ")
                    .or_else(|| line.strip_prefix("ask: "))
                    .unwrap_or(line);
                sentences.extend(expand(body).unwrap());
            }
            sentences.extend(intent.dev.iter().map(|s| s.to_string()));
            for sentence in sentences {
                let mut filled = sentence.clone();
                let mut values = BTreeMap::new();
                for pool in POOLS {
                    let placeholder = format!("{{{}}}", pool.name);
                    if filled.contains(&placeholder) {
                        values.insert(pool.name.to_string(), pool.train[0].to_string());
                        filled = filled.replace(&placeholder, pool.train[0]);
                    }
                }
                let Some((dir, text)) = folder_search(&filled) else {
                    continue;
                };
                matched += 1;
                let expected = intent
                    .command
                    .and_then(|c| Template::parse(c).ok())
                    .and_then(|t| t.fill(&values).ok());
                let ours = format!("grep -rn {text} {dir}");
                if expected.as_deref() != Some(ours.as_str()) {
                    wrong.push(format!(
                        "{}: \"{filled}\" → `{ours}`, expected {expected:?}",
                        intent.name
                    ));
                }
            }
        }
        wrong.dedup();
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        assert!(matched > 0);
    }

    #[test]
    fn test_world_questions() {
        let known = catalog_words();
        assert_eq!(
            world_question("who was Napoleon", &known).as_deref(),
            Some("Napoleon")
        );
        assert_eq!(
            world_question("tell me about black holes", &known).as_deref(),
            Some("black holes")
        );
        for step in [
            "what is the date",
            "what is my ip",
            "what is the uptime",
            "who is logged in",
        ] {
            assert_eq!(world_question(step, &known), None, "{step}");
        }
        assert_eq!(world_question("who was Napoleon", &[]), None);
        // An installed program Cyore does not run (sh is everywhere on Unix), even a known word.
        if cfg!(unix) {
            let mut known = known.clone();
            known.push("sh".to_string());
            known.sort();
            assert_eq!(world_question("what is sh", &known).as_deref(), Some("sh"));
        }
        // An allowlisted program is explained, not researched.
        assert_eq!(world_question("what is ls", &known), None);
    }

    /// No sentence the dataset can produce (phrasings with training values, dev sentences) is
    /// sent to the web as a world question.
    #[test]
    fn test_world_questions_leave_catalog_sentences_alone() {
        use dataset::catalog::{INTENTS, POOLS};
        use dataset::grammar::expand;
        let known = catalog_words();
        let mut wrong = Vec::new();
        for intent in INTENTS.iter().filter(|i| i.name != "unknown") {
            let mut sentences: Vec<String> = Vec::new();
            for line in intent.phrasings {
                let body = line
                    .strip_prefix("do: ")
                    .or_else(|| line.strip_prefix("ask: "))
                    .unwrap_or(line);
                sentences.extend(expand(body).unwrap());
            }
            sentences.extend(intent.dev.iter().map(|s| s.to_string()));
            for sentence in sentences {
                for value in 0..2 {
                    let mut filled = sentence.clone();
                    for pool in POOLS {
                        let v = pool.train[value % pool.train.len()];
                        filled = filled.replace(&format!("{{{}}}", pool.name), v);
                    }
                    if world_question(&filled, &known).is_some() {
                        wrong.push(format!("{}: {filled}", intent.name));
                    }
                }
            }
        }
        wrong.dedup();
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    #[test]
    fn test_uses_questions() {
        // What a program is for (fix-tablet-session): asked as "what can we do with X".
        for (step, topic) in [
            ("what can we do with tmux", "tmux"),
            ("what think we can do with tmux", "tmux"),
            ("What things can I do with tmux?", "tmux"),
            ("what could you do with jq", "jq"),
            ("what is tmux used for", "tmux"),
            ("what's rsync used for?", "rsync"),
            ("what tmux is used for", "tmux"),
        ] {
            assert_eq!(knowledge_topic(step).as_deref(), Some(topic), "{step}");
        }
        // About the user's own things: not the world's.
        for step in [
            "what can i do with this file",
            "what can you do",
            "what can we do with my notes",
        ] {
            assert_eq!(knowledge_topic(step), None, "{step}");
        }
    }

    #[test]
    fn test_knowledge_questions() {
        assert_eq!(
            knowledge_topic("who is Alan Turing?").as_deref(),
            Some("Alan Turing")
        );
        assert_eq!(
            knowledge_topic("What is the Rust language").as_deref(),
            Some("the Rust language")
        );
        assert_eq!(
            knowledge_topic("tell me about black holes").as_deref(),
            Some("black holes")
        );
        assert_eq!(
            knowledge_topic("explain what a firewall is").as_deref(),
            Some("a firewall")
        );
        assert_eq!(
            knowledge_topic("tell me about how ping works").as_deref(),
            Some("ping")
        );
        for step in [
            "what is my ip",
            "who are you",
            "what is this folder",
            "who is logged in here",
            "what is",
            "show files",
        ] {
            assert_eq!(knowledge_topic(step), None, "{step}");
        }
        // Through the model tool: only when the model has no command.
        let tool = |command: Option<&'static str>| ModelTool {
            interpreter: Box::new(Table(vec![("who is Alan Turing", "unknown", command)])),
        };
        match tool(None).decide("who is Alan Turing", &Memory::default()) {
            Decision::Propose(p) => {
                assert!(p.command.ends_with("search=Alan+Turing"), "{}", p.command)
            }
            other => panic!("{other:?}"),
        }
        match tool(Some("who")).decide("who is Alan Turing", &Memory::default()) {
            Decision::Propose(p) => assert_eq!(p.command, "who"),
            other => panic!("{other:?}"),
        }
    }

    /// A `web_research` prediction (add-web-research) becomes the Wikipedia report on its topic;
    /// the label `cyore research …` is never proposed as a command.
    #[test]
    fn test_model_research_becomes_report() {
        let steps = [
            ("find out about instagram", "cyore research instagram"),
            (
                "how can i use facebook to get good captions",
                "cyore research facebook",
            ),
        ];
        let tool = ModelTool {
            interpreter: Box::new(Table(
                steps
                    .iter()
                    .map(|(t, c)| (*t, dataset::catalog::WEB_RESEARCH, Some(*c)))
                    .collect(),
            )),
        };
        // A web_research prediction now becomes a search-backend report (DuckDuckGo by default),
        // which can answer how-to topics too, instead of a Wikipedia-only report.
        match tool.decide(steps[0].0, &Memory::default()) {
            Decision::WebSearch { query, report, .. } => {
                assert_eq!(query, "instagram");
                assert!(report);
            }
            other => panic!("{other:?}"),
        }
        match tool.decide(steps[1].0, &Memory::default()) {
            Decision::WebSearch { query, report, .. } => {
                assert_eq!(query, "facebook");
                assert!(report);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn test_plain_english_web_searches() {
        for (step, query) in [
            ("search rust on the web", "rust"),
            ("search about rust on the web", "rust"),
            ("search the internet for rust", "rust"),
            ("search online for rust", "rust"),
            ("look up Alan Turing online", "Alan Turing"),
            ("google rust programming", "rust programming"),
            ("search wikipedia for the Beatles", "the Beatles"),
            (
                "find the capital of France on the internet please",
                "the capital of France",
            ),
        ] {
            assert_eq!(natural_web_query(step).as_deref(), Some(query), "{step}");
            assert!(WebTool.claims(step), "{step}");
        }
        // Local searches and look-ups stay with the model.
        for step in [
            "search src for TODO",
            "search for rust",
            "find *.txt files",
            "look up the ip of google.com",
            "is google.com online",
            "search the web",
        ] {
            assert_eq!(natural_web_query(step), None, "{step}");
        }
        // A plain web search now goes to the search backend (DuckDuckGo by default).
        match WebTool.decide("search rust on the web", &Memory::default()) {
            Decision::WebSearch { query, report, .. } => {
                assert_eq!(query, "rust");
                assert!(!report);
            }
            other => panic!("{other:?}"),
        }
        // Naming Wikipedia still searches Wikipedia (lightpanda).
        match WebTool.decide("search wikipedia for rust", &Memory::default()) {
            Decision::Propose(p) => {
                assert!(
                    p.command.ends_with("Special:Search?search=rust"),
                    "{}",
                    p.command
                );
                assert_eq!(p.why, "search Wikipedia for \"rust\"");
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn test_web_open_bare_site() {
        match WebTool.decide("web open example.com/page", &Memory::default()) {
            Decision::Propose(p) => assert!(
                p.command.ends_with(" https://example.com/page"),
                "{}",
                p.command
            ),
            other => panic!("{other:?}"),
        }
        assert!(matches!(
            WebTool.decide("web open ftp://x", &Memory::default()),
            Decision::Say(_)
        ));
    }

    #[test]
    fn test_changes_files() {
        for step in [
            "remove notes.txt",
            "please delete all files",
            "format my disk",
            "can you erase app.log",
        ] {
            assert_eq!(changes_files(step), Some(true), "{step}");
        }
        for step in [
            "copy notes.txt to backup.txt",
            "move report.pdf to ~/Documents",
            "rename a.txt b.txt",
        ] {
            assert_eq!(changes_files(step), Some(false), "{step}");
        }
        for step in [
            "move to src",
            "show disk space",
            "remember the meeting",
            "list removed files",
        ] {
            assert_eq!(changes_files(step), None, "{step}");
        }
    }

    #[test]
    fn test_shell_operators() {
        assert_eq!(shell_operator("echo hi | grep h"), Some("|"));
        assert_eq!(shell_operator("ls > x.txt"), Some(">"));
        assert_eq!(shell_operator("make && make install"), Some("&&"));
        assert_eq!(shell_operator("echo $(whoami)"), Some("$("));
        assert_eq!(shell_operator("show files bigger than 1G"), None);
        assert_eq!(shell_operator("open https://a.org/?x=1&y=2"), None);
    }
    #[test]
    fn test_word_first_folder_search() {
        let cases = [
            ("search for TODO in ~/Code", Some(("~/Code", "TODO"))),
            (
                "look for warning in the logs folder",
                Some(("logs", "warning")),
            ),
            ("grep for the word main under src", Some(("src", "main"))),
            ("search for three in notes.txt", None),
            ("search for apache in exploitdb", None),
            ("search for viruses in ~/Downloads", None),
            ("search for cats and dogs", None),
            ("search for tmux in wikipedia", None),
        ];
        for (step, want) in cases {
            let got = folder_search(step);
            let want = want.map(|(d, t)| (d.to_string(), t.to_string()));
            assert_eq!(got, want, "{step}");
        }
    }

    /// The program a request names to use (improve-learned-tool-use).
    #[test]
    fn test_named_program() {
        assert_eq!(
            named_program("count the words in notes.txt with wc"),
            Some(("wc".to_string(), true))
        );
        assert_eq!(
            named_program("how many processors do I have according to nproc"),
            Some(("nproc".to_string(), true))
        );
        assert_eq!(
            named_program("show block devices using lsblk"),
            Some(("lsblk".to_string(), true))
        );
        // A program name that is no English word, anywhere.
        assert_eq!(
            named_program("check the md5sum of a.txt"),
            Some(("md5sum".to_string(), false))
        );
        // Ordinary words are programs only after "with", "using" …
        assert_eq!(named_program("show free memory"), None);
        assert_eq!(named_program("find the biggest file"), None);
        assert_eq!(named_program("compare notes.txt with a.txt"), None);
        // … and only programs on the allowlist.
        assert_eq!(named_program("compress notes.txt with gzip"), None);
    }
}
