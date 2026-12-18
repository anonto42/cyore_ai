// Learned tools (add-learn-tool): "learn ssh", then "teach ssh version = ssh -V".
//
// Cyore's model cannot write commands for a program it was never trained on, and Cyore must not
// widen its own allowlist. So the owner teaches it: `learn <tool>` starts learning (after reading
// about the tool on Wikipedia), and each `teach <phrase> = <command>` for that tool saves one
// **form**, an exact command shape. From then on:
//   - a request matching the phrase proposes the command (shown, run only after "y"), and
//   - the safety check (`safety::check_with`) lets the program run in exactly those forms and no
//     other, after every other rule. Programs that can run other code (shells, interpreters,
//     sudo, package managers, …) can never be learned (`safety::NEVER_LEARN`).
// The forms are saved in `skills.txt` (next to `shortcuts.txt`), whose format and parser are
// shared with the dataset generator (`dataset::learned`): `make release` trains the next model on
// them, so it understands more ways of asking.
//
// Two tools share one store: `LearnTool` (learn / learned / unlearn) and `SkillTool` (claims a
// step that matches a learned phrase). `teach` itself is `shortcuts::TeachTool`, which saves into
// this store when the command's program is a tool being learned.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

use dataset::learned::{LearnedTool, parse, render};

use crate::memory::Memory;
use crate::safety::{check_with, learned_form_problem, not_learnable};
use crate::tools::{Decision, Proposal, Tool, after_prefix, is_word};

/// The learned tools, optionally backed by a file.
pub struct SkillStore {
    tools: Vec<LearnedTool>,
    /// Where to save; `None` keeps them in memory only (tests, no home directory).
    file: Option<PathBuf>,
    /// False in dry-run mode: learned for the session, never written.
    save: bool,
}

pub type SharedSkills = Rc<RefCell<SkillStore>>;

impl SkillStore {
    /// Load `file` if it exists. Returns the store and a warning for each line it skipped.
    pub fn load(file: Option<PathBuf>, save: bool) -> (Self, Vec<String>) {
        let text = file
            .as_ref()
            .and_then(|f| fs::read_to_string(f).ok())
            .unwrap_or_default();
        let (tools, warnings) = parse(&text);
        (SkillStore { tools, file, save }, warnings)
    }

    pub fn tools(&self) -> &[LearnedTool] {
        &self.tools
    }

    pub fn is_learning(&self, name: &str) -> bool {
        self.tools.iter().any(|t| t.name == name)
    }

    /// Every taught command, for the safety check.
    pub fn forms(&self) -> Vec<String> {
        self.tools
            .iter()
            .flat_map(|t| t.forms.iter().map(|(_, command)| command.clone()))
            .collect()
    }

    /// The learned form a request uses, if any: (tool, phrase, filled command, values).
    /// A learned command typed as it is (`tmux list-sessions`, no `{value}` in it) is its own
    /// phrase: learned tools are not on the allowlist, so typing them is not otherwise read as a
    /// command (add-self-learning).
    pub fn lookup(&self, step: &str) -> Option<(String, String, String, BTreeMap<String, String>)> {
        self.tools.iter().find_map(|tool| {
            let map: BTreeMap<String, String> = tool.forms.iter().cloned().collect();
            crate::shortcuts::lookup_in(&map, step)
                .map(|(phrase, command, values)| (tool.name.clone(), phrase, command, values))
                .or_else(|| {
                    let typed = step.split_whitespace().collect::<Vec<_>>().join(" ");
                    tool.forms
                        .iter()
                        .find(|(_, command)| *command == typed && !command.contains('{'))
                        .map(|(_, command)| {
                            (
                                tool.name.clone(),
                                command.clone(),
                                command.clone(),
                                BTreeMap::new(),
                            )
                        })
                })
                // The learned command typed with its values (`jq -r .name data.json` for
                // `jq -r {text} {file}`, add-option-learning).
                .or_else(|| {
                    tool.forms.iter().find_map(|(_, command)| {
                        let values = typed_values(step, command)?;
                        let filled = crate::shortcuts::fill(command, &values);
                        Some((tool.name.clone(), command.clone(), filled, values))
                    })
                })
        })
    }

    /// The learned command a request in other words asks for ("show my tmux sessions" →
    /// `tmux list-sessions`, add-device-knowledge), with no retraining: the request must name a
    /// learned tool, and its words (verbs read through `SYNONYMS`) must fit one form's phrase
    /// better than any other. Forms with `{values}` are left to their exact phrases.
    pub fn closest(&self, step: &str) -> Closest {
        if crate::device::asks_about(step) {
            return Closest::None;
        }
        // An option makes it a typed command: it runs as typed or not at all, never as the
        // nearest phrase (add-scenarios: `tmux send-keys -t work ls` became `tmux ls`).
        if step
            .split_whitespace()
            .any(|w| w.len() > 1 && w.starts_with('-'))
        {
            return Closest::None;
        }
        let words: Vec<String> = crate::device::content_words(step)
            .iter()
            .map(|w| synonym(w))
            .collect();
        let mut best: Vec<Candidate> = Vec::new();
        for tool in &self.tools {
            if !words.contains(&tool.name) {
                continue;
            }
            // Every word of the tool's phrases: one of them in a request asks for that form.
            let vocabulary: Vec<String> = tool
                .forms
                .iter()
                .flat_map(|(phrase, _)| phrase.split_whitespace())
                .filter(|w| crate::shortcuts::placeholder_word(w).is_none())
                .flat_map(crate::device::content_words)
                .map(|w| synonym(&w))
                .collect();
            for (phrase, command) in &tool.forms {
                // A form with values takes them from the request's other words
                // (add-option-learning): "jq raw output .name in data.json".
                let values = if command.contains('{') {
                    match request_values(step, phrase, &tool.name, &vocabulary) {
                        Some(values) => values,
                        None => continue,
                    }
                } else {
                    BTreeMap::new()
                };
                let fixed: Vec<&str> = phrase
                    .split_whitespace()
                    .filter(|w| crate::shortcuts::placeholder_word(w).is_none())
                    .collect();
                let mut wanted: Vec<String> = crate::device::content_words(&fixed.join(" "))
                    .iter()
                    .filter(|w| **w != tool.name)
                    .map(|w| synonym(w))
                    .collect();
                // Each word once: "create a new window" is not two "new"s (add-tool-flow: it
                // beat `tmux new window {text}` for "create a new tmux window in work").
                wanted.sort();
                wanted.dedup();
                let hits = wanted.iter().filter(|w| words.contains(w)).count();
                // Among equal hits, the phrase with fewer words left unmatched wins: "start a
                // new tmux session" fits `tmux new session` (all matched) over `tmux new window`.
                if hits == 0 {
                    continue;
                }
                let missed = wanted.len() - hits;
                // Each command scores with its best phrase (its words, short name or
                // description).
                let entry = (hits, missed, phrase.clone(), command.clone(), values);
                match best.iter_mut().find(|b| b.3 == *command) {
                    Some(seen) if score(&entry) > score(seen) => {
                        *seen = entry;
                    }
                    Some(_) => {}
                    None => best.push(entry),
                }
            }
        }
        // Best first; among equal fits, the form that uses the request's values wins ("show
        // the tmux windows in work" → `tmux list-windows -t work`, not `tmux list-windows`).
        best.sort_by_key(|b| std::cmp::Reverse(score(b)));
        let one = |b: &Candidate| {
            Closest::One(b.2.clone(), crate::shortcuts::fill(&b.3, &b.4), b.4.clone())
        };
        match best.as_slice() {
            [] => Closest::None,
            [only] => one(only),
            [first, second, ..] if score(first) != score(second) => one(first),
            [first, ..] => Closest::Several(
                best.iter()
                    .take_while(|b| score(b) == score(first))
                    .take(5)
                    .map(|b| b.3.clone())
                    .collect(),
            ),
        }
    }

    pub fn saves(&self) -> bool {
        self.save && self.file.is_some()
    }

    /// The learned tool a step starts with when none of its forms fits (`tmux kill-server`):
    /// said plainly instead of "I don't know the words" (add-scenarios).
    pub fn unlearned(&self, step: &str) -> Option<String> {
        let mut words = step.split_whitespace();
        let first = words.next()?;
        // Only what looks typed (`kill-server`, `-t`): "ssh settings" is left to the model.
        if !words.any(|w| w.contains('-')) {
            return None;
        }
        self.tools
            .iter()
            .find(|t| t.name == first && !t.forms.is_empty())
            .map(|t| t.name.clone())
    }

    /// Start learning `name`. False if it was already being learned.
    pub fn start(&mut self, name: &str) -> Result<bool, String> {
        if self.is_learning(name) {
            return Ok(false);
        }
        self.tools.push(LearnedTool {
            name: name.to_string(),
            forms: Vec::new(),
        });
        self.persist().map(|_| true)
    }

    /// Save a form for `name` (a tool being learned); a phrase taught again gets the new command.
    pub fn add_form(&mut self, name: &str, phrase: &str, command: &str) -> Result<(), String> {
        let Some(tool) = self.tools.iter_mut().find(|t| t.name == name) else {
            return Err(format!("I am not learning {name}"));
        };
        tool.forms.retain(|(p, _)| p != phrase);
        tool.forms.push((phrase.to_string(), command.to_string()));
        self.persist()
    }

    /// Save several forms for `name` at once (the commands found in its manual), writing the file
    /// once. A phrase taught again gets the new command.
    pub fn add_forms(&mut self, name: &str, forms: &[(String, String)]) -> Result<(), String> {
        let Some(tool) = self.tools.iter_mut().find(|t| t.name == name) else {
            return Err(format!("I am not learning {name}"));
        };
        for (phrase, command) in forms {
            tool.forms.retain(|(p, _)| p != phrase);
            tool.forms.push((phrase.clone(), command.clone()));
        }
        self.persist()
    }

    /// Forget `name` and all its forms. False if it was not learned.
    pub fn remove(&mut self, name: &str) -> Result<bool, String> {
        let before = self.tools.len();
        self.tools.retain(|t| t.name != name);
        if self.tools.len() == before {
            return Ok(false);
        }
        self.persist().map(|_| true)
    }

    /// Write the file atomically (temporary file, then rename), as shortcuts do.
    fn persist(&self) -> Result<(), String> {
        let (Some(file), true) = (&self.file, self.save) else {
            return Ok(());
        };
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir)
                .map_err(|e| format!("could not create {}: {e}", dir.display()))?;
        }
        let temp = file.with_extension("tmp");
        fs::write(&temp, render(&self.tools))
            .and_then(|_| fs::rename(&temp, file))
            .map_err(|e| format!("could not save {}: {e}", file.display()))
    }
}

/// What `SkillStore::closest` found.
#[derive(Debug, PartialEq)]
pub enum Closest {
    None,
    /// (phrase, command with its values filled in, the values)
    One(String, String, BTreeMap<String, String>),
    /// Commands that fit equally well.
    Several(Vec<String>),
}

/// A learned form `closest` considers: (words matched, words missed, phrase, command as
/// learned, values from the request).
type Candidate = (usize, usize, String, String, BTreeMap<String, String>);

/// How well a candidate fits, higher is better: phrase words matched, then fewer left
/// unmatched, then more of the request's values used.
fn score(c: &Candidate) -> (usize, std::cmp::Reverse<usize>, usize) {
    (c.0, std::cmp::Reverse(c.1), c.4.len())
}

/// The values a request gives a learned phrase with places (`jq raw output {text} in {file}`):
/// its words that are not the tool, not the phrase's own words (or words that ask for the same
/// action) and not small words ("in", "the"), in order. Their number must be the number of
/// places; if there are more, only words that look like values (with `.`, `/`, `~` or a digit,
/// or quoted) are used. `None` if they do not fit, or if the request uses a word of another of
/// the tool's phrases (`vocabulary`): "jq raw output …" never fits `jq raw input`.
fn request_values(
    step: &str,
    phrase: &str,
    tool: &str,
    vocabulary: &[String],
) -> Option<BTreeMap<String, String>> {
    let names: Vec<&str> = phrase
        .split_whitespace()
        .filter_map(crate::shortcuts::placeholder_word)
        .collect();
    let fixed: Vec<String> = phrase
        .split_whitespace()
        .filter(|w| crate::shortcuts::placeholder_word(w).is_none())
        .flat_map(crate::device::content_words)
        .map(|w| synonym(&w))
        .collect();
    let quoted = crate::quoting::extract(step).ok()?;
    let mut left: Vec<(String, bool)> = Vec::new();
    let mut after_name = false;
    for word in quoted.text.split_whitespace() {
        let real = quoted.values.iter().find(|(stand_in, _)| stand_in == word);
        if let Some((_, value)) = real {
            left.push((value.clone(), true));
            continue;
        }
        // The word after "named" or "called" is the value, even a small one ("named a").
        if std::mem::take(&mut after_name) {
            left.push((
                word.trim_end_matches(['?', '!', ',', '.']).to_string(),
                true,
            ));
            continue;
        }
        if matches!(word.to_ascii_lowercase().as_str(), "named" | "called") {
            after_name = true;
            continue;
        }
        let word = word.trim_end_matches(['?', '!', ',']);
        let word = if word.len() > 1 {
            word.trim_end_matches('.')
        } else {
            word
        };
        let content = crate::device::content_words(word);
        let ordinary = word.chars().all(|c| c.is_ascii_alphabetic() || c == '-');
        let ours = content
            .iter()
            .all(|w| *w == tool || fixed.contains(&synonym(w)));
        if word.is_empty() || (ordinary && (content.is_empty() || ours)) {
            continue; // a small word, the tool, or one of the phrase's words
        }
        if ordinary && content.iter().any(|w| vocabulary.contains(&synonym(w))) {
            return None; // it asks for another of the tool's forms
        }
        let looks_like_value =
            word.contains(['.', '/', '~']) || word.chars().any(|c| c.is_ascii_digit());
        left.push((word.to_string(), looks_like_value));
    }
    if left.len() != names.len() {
        left.retain(|(_, value)| *value);
    }
    (left.len() == names.len() && !names.is_empty()).then(|| {
        names
            .iter()
            .map(|n| n.to_string())
            .zip(left.into_iter().map(|(w, _)| w))
            .collect()
    })
}

/// The values of a learned command typed as it is (`jq -r .name data.json` for
/// `jq -r {text} {file}`): the fixed words must be equal, each place takes one word.
fn typed_values(step: &str, command: &str) -> Option<BTreeMap<String, String>> {
    if !command.contains('{') {
        return None;
    }
    let quoted = crate::quoting::extract(step).ok()?;
    let typed: Vec<&str> = quoted.text.split_whitespace().collect();
    let pattern: Vec<&str> = command.split_whitespace().collect();
    if typed.len() != pattern.len() {
        return None;
    }
    let mut values = BTreeMap::new();
    for (p, w) in pattern.iter().zip(&typed) {
        match crate::shortcuts::placeholder_word(p) {
            Some(name) => {
                let real = quoted
                    .values
                    .iter()
                    .find(|(stand_in, _)| stand_in == w)
                    .map_or(w.to_string(), |(_, v)| v.clone());
                values.insert(name.to_string(), real);
            }
            None if p == w => {}
            None => return None,
        }
    }
    Some(values)
}

/// Words that ask for the same action, read as the word a manual uses ("show" → "list").
const SYNONYMS: &[(&str, &[&str])] = &[
    (
        "list",
        &["show", "display", "see", "view", "get", "print", "what"],
    ),
    ("new", &["create", "make", "open", "start", "add"]),
    ("select", &["go", "switch", "focus", "choose", "pick"]),
    ("split", &["divide"]),
    ("next", &["following"]),
    // "does the session work exist" → `has-session` (tmux, and others' "has" checks).
    ("has", &["exist", "exists"]),
    ("previous", &["prior", "back"]),
];

fn synonym(word: &str) -> String {
    SYNONYMS
        .iter()
        .find(|(_, words)| words.contains(&word))
        .map_or(word, |(to, _)| to)
        .to_string()
}

/// "1 form", "3 forms".
pub fn count_forms(n: usize) -> String {
    if n == 1 {
        "1 form".to_string()
    } else {
        format!("{n} forms")
    }
}

/// Where `program` is installed, from `PATH`.
pub(crate) fn installed_at(program: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).find_map(|dir| program_in(&dir, program))
}

/// `program` in `dir` when it is one: any file was taken for a program before, so a `README.md`
/// that happens to sit in a PATH folder made "what's README.md" a question about a program
/// (found by the Windows release tests). On Unix a program is an executable file.
#[cfg(unix)]
fn program_in(dir: &std::path::Path, program: &str) -> Option<PathBuf> {
    use std::os::unix::fs::PermissionsExt;
    let candidate = dir.join(program);
    let meta = std::fs::metadata(&candidate).ok()?;
    (meta.is_file() && meta.permissions().mode() & 0o111 != 0).then_some(candidate)
}

/// On Windows a program is the name with an executable extension (`jq.exe`), as the shell finds
/// it; a bare `jq` file is not one.
#[cfg(not(unix))]
fn program_in(dir: &std::path::Path, program: &str) -> Option<PathBuf> {
    ["exe", "com", "cmd", "bat"]
        .iter()
        .map(|ext| dir.join(format!("{program}.{ext}")))
        .find(|candidate| candidate.is_file())
}

/// The tool in "learn ssh", "learn the tool ssh", "learn tool ssh", "learn to use ssh", "learn
/// how to use ssh": exactly one word after the lead-in, so "learn about facebook" (a research
/// request) is not claimed. "learn about the tmux commands", "learn all tmux commands": the
/// tool's commands, from its manual (add-self-learning).
fn learn_target(step: &str) -> Option<Learning> {
    let rest = after_prefix(step.trim(), "learn")?;
    let rest = rest.trim().trim_end_matches(['?', '!', '.']);
    let words: Vec<&str> = rest.split_whitespace().collect();
    if let [lead @ .., name, "commands" | "subcommands"] = words.as_slice() {
        let lead_in = matches!(
            lead,
            [] | ["the"] | ["about"] | ["about", "the"] | ["all"] | ["all", "the"] | ["all", "of"]
        );
        return (lead_in && plain_name(name)).then(|| Learning {
            name: name.to_string(),
            commands_only: true,
        });
    }
    let name = match words.as_slice() {
        [name] => *name,
        ["tool" | "to", name] => *name,
        ["the", "tool", name] | ["to", "use", name] | ["how", "to", "use", name] => *name,
        _ => return None,
    };
    plain_name(name).then(|| Learning {
        name: name.to_string(),
        commands_only: false,
    })
}

/// "do you know tmux", "can you use tmux", "have you learned tmux", "do you know how to use
/// tmux": the program asked about (add-tool-flow). Only a plain name; the tool decides whether
/// it is one (installed or learned).
pub(crate) fn know_target(step: &str) -> Option<String> {
    let lower = step.trim().trim_end_matches(['?', '!', '.']).to_lowercase();
    let rest = [
        "do you know how to use ",
        "do you know about ",
        "do you know ",
        "can you use ",
        "can you run ",
        "can you work with ",
        "have you learned ",
        "have you learnt ",
        "are you able to use ",
        "do you understand ",
        "you know ",
    ]
    .iter()
    .find_map(|p| lower.strip_prefix(p))?;
    let name = rest.trim();
    let plain = !name.is_empty()
        && !name.contains(char::is_whitespace)
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        && plain_name(name);
    plain.then(|| name.to_string())
}

/// A word that can be a tool's name here, not a word of a sentence ("learn about", "learn more").
fn plain_name(name: &str) -> bool {
    !matches!(name, "about" | "more" | "how" | "the" | "all")
}

/// What `learn …` asks for.
#[derive(Debug, PartialEq)]
struct Learning {
    name: String,
    /// "learn the tmux commands": read its manual only, no Wikipedia report first.
    commands_only: bool,
}

/// The forms to save from what a manual offers: each command found (`tmux list-sessions`),
/// asked with its words (`tmux list sessions`) or its short name (`tmux ls`). Each command must
/// pass the same checks as a form taught by hand (`learned_form_problem`, then the full safety
/// check with the form allowed); a phrase Cyore keeps for itself is left out.
pub fn manual_forms(
    tool: &str,
    found: &[crate::manual::Found],
    home: Option<&str>,
    existing: &[String],
) -> Vec<(String, String)> {
    let mut forms = Vec::new();
    for f in found {
        let command = crate::manual::command(tool, f);
        if learned_form_problem(&command).is_some() {
            continue;
        }
        let mut allowed = existing.to_vec();
        allowed.push(command.clone());
        // A form with values (`grep -i {pattern} {file}`) is checked as it would run, with a
        // plain value in each place.
        let mut sample = BTreeMap::new();
        let mut filled = command.clone();
        for word in command.split_whitespace() {
            if let Some(name) = word.strip_prefix('{').and_then(|w| w.strip_suffix('}')) {
                sample.insert(name.to_string(), "example".to_string());
                filled = filled.replace(word, "example");
            }
        }
        if check_with(&filled, &sample, home, &allowed).is_err() {
            continue;
        }
        let mut phrases = vec![crate::manual::phrase(tool, f)];
        if let Some(alias) = &f.alias {
            phrases.push(format!("{tool} {alias}"));
        }
        // What the manual says it does, as one more phrase (add-device-knowledge): more words
        // for `closest` to match ("which clients are attached to tmux"), and training sentences.
        // (Not for a form with values: the phrase must name them to fill them in.)
        // Nor for an option: `version` and `ignore case` say it better than a long sentence.
        let option = f.sub.starts_with('-');
        if let Some(described) =
            described(tool, &f.summary).filter(|_| !command.contains('{') && !option)
        {
            phrases.push(described);
        }
        for phrase in phrases {
            let phrase = crate::shortcuts::normalise(&phrase);
            if crate::shortcuts::reserved(&phrase).is_none()
                && !forms.iter().any(|(p, _)| *p == phrase)
            {
                forms.push((phrase, command.clone()));
            }
        }
    }
    forms
}

/// A manual's one-sentence summary as a phrase: "tmux list all sessions managed by the
/// server". Plain lowercase words only (no `=`, `{` or punctuation that the skills file or a
/// placeholder would read), at most 12; a conditional ("If -a is given, …") is not a description.
fn described(tool: &str, summary: &str) -> Option<String> {
    let words: Vec<String> = summary
        .split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| !c.is_ascii_alphanumeric())
                .to_ascii_lowercase()
        })
        .filter(|w| !w.is_empty() && w.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
        .take(12)
        .collect();
    let conditional = matches!(
        words.first().map(String::as_str),
        Some("if" | "when" | "with")
    );
    (words.len() >= 2 && !conditional).then(|| format!("{tool} {}", words.join(" ")))
}

/// How to teach a tool, shown after `learn <tool>` when its manual gave no commands.
pub(crate) fn teaching_hint(name: &str) -> String {
    // The example is the one form nearly every program has; its real options are in its
    // manual, not invented here (the old examples, `--version` and `--info`, were wrong for
    // tmux: found in the add-tool-flow test).
    format!(
        "I'm ready to learn {name}. Say `learn {name}` again to read its manual, or teach me the
ways you use it, one at a time (its options: man {name}, or {name} --help), for example:
  teach {name} help = {name} --help
  teach <what you say> {{file}} = {name} <its options> {{file}}
Each command is checked when you teach it, and shown with y every time it runs; {name} may run
only in the forms you teach. A {{name}} in the phrase is a value you say each time: use the
dataset's names (file, dir, host, text, pattern, program, process) so the next `make release`
trains the model on it. `learned` lists what I know; `unlearn {name}` forgets it."
    )
}

/// `learn <tool>`, `learned`, `unlearn <tool>`.
pub struct LearnTool {
    pub skills: SharedSkills,
}

impl LearnTool {
    fn learn(&self, name: &str, commands_only: bool) -> Decision {
        if let Some(why) = not_learnable(name) {
            return Decision::Say(format!("I can't learn {name}: {why}."));
        }
        let mut skills = self.skills.borrow_mut();
        let saves = skills.saves();
        let started = match skills.start(name) {
            Ok(started) => started,
            Err(e) => return Decision::Say(format!("I couldn't start learning {name}: {e}.")),
        };
        drop(skills);
        let path = installed_at(name);
        let installed = match &path {
            Some(path) => format!("{name} is installed at {}.", path.display()),
            None => format!(
                "{name} is not installed on this computer: you can teach it now, but its commands will fail until you install it."
            ),
        };
        let session = if saves {
            ""
        } else {
            " (for this session only: nothing is saved in a dry run)"
        };
        let again = if started {
            String::new()
        } else {
            format!(" I was already learning {name}; new forms are added to the ones I know.")
        };
        let note = format!("{installed}{again}{session}");
        // Read about it first at its official site (shown, needs y: add-official-sources),
        // unless only its commands were asked for; then read its manual (shown, needs y) if it is
        // installed (add-self-learning).
        let research = (!commands_only).then(|| Box::new(crate::tools::tool_research(name)));
        Decision::Learn {
            tool: name.to_string(),
            research,
            read_manual: path.is_some(),
            note,
            then: None,
        }
    }

    /// The program in "do you know tmux", if Cyore has learned it or it is installed here.
    fn asked_about(&self, step: &str) -> Option<String> {
        let name = know_target(step)?;
        let learned = self.skills.borrow().tools().iter().any(|t| t.name == name);
        (learned || installed_at(&name).is_some()).then_some(name)
    }

    /// "do you know tmux": yes with a few of its commands, or "not yet" and the learn flow
    /// (research at its official site, then its manual, each shown and confirmed).
    fn do_you_know(&self, name: &str) -> Decision {
        let skills = self.skills.borrow();
        if let Some(tool) = skills
            .tools()
            .iter()
            .find(|t| t.name == name && !t.forms.is_empty())
        {
            // Count and show commands, not phrases: a command has several phrases (its words,
            // its short name, its description).
            let mut commands: Vec<&String> = Vec::new();
            let mut examples: Vec<String> = Vec::new();
            for (phrase, command) in &tool.forms {
                if !commands.contains(&command) {
                    commands.push(command);
                    if examples.len() < 4 {
                        examples.push(format!("  {phrase}  →  {command}"));
                    }
                }
            }
            let count = match commands.len() {
                1 => "1 command".to_string(),
                n => format!("{n} commands"),
            };
            return Decision::Say(format!(
                "Yes: I have learned {name} ({count}). For example:\n{}\nSay one in your own words; `learned` lists them all.",
                examples.join("\n")
            ));
        }
        drop(skills);
        if let Some(why) = not_learnable(name) {
            return Decision::Say(format!("{name} is not one I learn: {why}."));
        }
        match self.learn(name, false) {
            Decision::Learn {
                tool,
                research,
                read_manual,
                note,
                then,
            } => Decision::Learn {
                tool,
                research,
                read_manual,
                note: format!(
                    "Not yet, but I can learn it: I read about it first, then its manual. {note}"
                ),
                then,
            },
            other => other,
        }
    }

    fn list(&self) -> String {
        let skills = self.skills.borrow();
        if skills.tools().is_empty() {
            return "I haven't learned any tools yet. Type `learn <tool>` to start, e.g. learn ssh."
                .to_string();
        }
        let mut lines = Vec::new();
        for tool in skills.tools() {
            lines.push(format!(
                "{} ({})",
                tool.name,
                crate::skills::count_forms(tool.forms.len())
            ));
            for (phrase, command) in &tool.forms {
                lines.push(format!("  {phrase}  →  {command}"));
            }
        }
        lines.join("\n")
    }

    fn unlearn(&self, name: &str) -> String {
        match self.skills.borrow_mut().remove(name) {
            Ok(true) => format!("Forgot {name} and all its forms."),
            Ok(false) => format!("I haven't learned {name}."),
            Err(e) => format!("Forgot {name} for this session, but {e}."),
        }
    }
}

impl Tool for LearnTool {
    fn name(&self) -> &str {
        "learn"
    }
    fn help(&self) -> &str {
        "learn <tool>: read about a new tool, then teach me its commands (learned, unlearn <tool>)"
    }
    fn claims(&self, step: &str) -> bool {
        learn_target(step).is_some()
            || self.asked_about(step).is_some()
            || is_word(step, &["learned", "learned tools"])
            || after_prefix(step.trim(), "unlearn").is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        if let Some(learning) = learn_target(step) {
            return self.learn(&learning.name, learning.commands_only);
        }
        if let Some(name) = self.asked_about(step) {
            return self.do_you_know(&name);
        }
        if let Some(rest) = after_prefix(step.trim(), "unlearn") {
            return Decision::Say(self.unlearn(rest.trim()));
        }
        Decision::Say(self.list())
    }
}

/// Claims a step that matches a learned phrase and proposes its command.
pub struct SkillTool {
    pub skills: SharedSkills,
}

impl Tool for SkillTool {
    fn name(&self) -> &str {
        "skill"
    }
    fn help(&self) -> &str {
        "<a learned phrase>: run a learned tool's command (you confirm it)"
    }
    fn claims(&self, step: &str) -> bool {
        let skills = self.skills.borrow();
        skills.lookup(step).is_some()
            || skills.closest(step) != Closest::None
            || skills.unlearned(step).is_some()
    }
    /// Sure when one learned form fits (add-multi-task): "start a session named dev, create
    /// a window in dev" fits several, so it may be split into tasks.
    fn sure(&self, step: &str) -> bool {
        let skills = self.skills.borrow();
        skills.lookup(step).is_some() || matches!(skills.closest(step), Closest::One(..))
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        let skills = self.skills.borrow();
        if let Some((tool, phrase, command, slots)) = skills.lookup(step) {
            return Decision::Propose(Proposal {
                command,
                slots,
                why: format!("learned {tool}: \"{phrase}\""),
            });
        }
        match skills.closest(step) {
            Closest::One(phrase, command, slots) => Decision::Propose(Proposal {
                command,
                slots,
                why: format!("learned: closest to \"{phrase}\""),
            }),
            Closest::Several(commands) => Decision::Say(format!(
                "Which one do you mean? {} (type it, or say it in other words).",
                commands
                    .iter()
                    .map(|c| format!("`{c}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
            Closest::None => Decision::Say(match skills.unlearned(step) {
                Some(tool) => format!(
                    "`{step}` is not one of the {tool} commands I learned, so I won't run it. `learned` lists them; to add it, teach it: teach <your phrase> = {step}"
                ),
                None => "That is not a learned phrase.".to_string(),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file in a PATH folder is a program only when it can run (an executable on Unix, a
    /// `.exe`/`.cmd`/… on Windows): never a README.
    #[test]
    fn test_program_in_needs_a_program() {
        let dir = std::env::temp_dir().join(format!("cyore-program-in-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("readme.md"), "not a program").unwrap();
        assert_eq!(program_in(&dir, "readme.md"), None);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let tool = dir.join("mytool");
            std::fs::write(&tool, "#!/bin/sh\n").unwrap();
            assert_eq!(program_in(&dir, "mytool"), None, "not executable yet");
            std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).unwrap();
            assert_eq!(program_in(&dir, "mytool"), Some(tool));
        }
        #[cfg(not(unix))]
        {
            std::fs::write(dir.join("mytool.exe"), "").unwrap();
            assert_eq!(program_in(&dir, "mytool"), Some(dir.join("mytool.exe")));
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    fn store() -> SharedSkills {
        Rc::new(RefCell::new(SkillStore::load(None, false).0))
    }

    #[test]
    fn test_learn_target() {
        for (step, name, commands_only) in [
            ("learn ssh", "ssh", false),
            ("learn the tool tree", "tree", false),
            ("learn to use jq", "jq", false),
            ("learn tool ssh", "ssh", false),
            ("learn how to use tmux", "tmux", false),
            ("learn about the tmux commands", "tmux", true),
            ("learn the tmux commands", "tmux", true),
            ("learn all tmux commands.", "tmux", true),
            ("learn tmux subcommands", "tmux", true),
        ] {
            let expected = Learning {
                name: name.to_string(),
                commands_only,
            };
            assert_eq!(learn_target(step), Some(expected), "{step}");
        }
        for step in [
            "learn about facebook",
            "learn more about rust",
            "learn",
            "learned",
            "learn about the commands",
            "learn more about tmux commands",
            "learn how to write commands",
        ] {
            assert_eq!(learn_target(step), None, "{step}");
        }
    }

    #[test]
    fn test_learn_refuses_never_learnable() {
        let skills = store();
        let tool = LearnTool {
            skills: skills.clone(),
        };
        match tool.decide("learn bash", &Memory::default()) {
            Decision::Say(text) => assert!(text.contains("can never be learned"), "{text}"),
            other => panic!("{other:?}"),
        }
        assert!(!skills.borrow().is_learning("bash"));
    }

    #[test]
    fn test_learn_reads_then_hints() {
        let skills = store();
        let tool = LearnTool {
            skills: skills.clone(),
        };
        match tool.decide("learn ssh", &Memory::default()) {
            Decision::Learn { tool, research, .. } => {
                assert_eq!(tool, "ssh");
                // Its official site (where its package names one), else a web search for it;
                // never Wikipedia (add-official-sources).
                let Decision::ReadTool { tool, first } = *research.unwrap() else {
                    panic!("not ReadTool")
                };
                assert_eq!(tool, "ssh");
                match *first {
                    Decision::Report { proposal, .. } => {
                        assert!(
                            !proposal.command.contains("wikipedia"),
                            "{}",
                            proposal.command
                        );
                    }
                    Decision::WebSearch { query, .. } => assert_eq!(query, "ssh official site"),
                    other => panic!("{other:?}"),
                }
            }
            other => panic!("{other:?}"),
        }
        // Only its commands: no reading about it first.
        match tool.decide("learn the ssh commands", &Memory::default()) {
            Decision::Learn { research, .. } => assert!(research.is_none()),
            other => panic!("{other:?}"),
        }
        assert!(skills.borrow().is_learning("ssh"));
        match tool.decide("learned", &Memory::default()) {
            Decision::Say(text) => assert!(text.contains("ssh (0 forms)"), "{text}"),
            other => panic!("{other:?}"),
        }
        match tool.decide("unlearn ssh", &Memory::default()) {
            Decision::Say(text) => assert!(text.contains("Forgot ssh")),
            other => panic!("{other:?}"),
        }
        assert!(!skills.borrow().is_learning("ssh"));
    }

    #[test]
    fn test_described() {
        assert_eq!(
            described("tmux", "List all clients attached to the server.").as_deref(),
            Some("tmux list all clients attached to the server")
        );
        assert_eq!(described("tmux", "If -a is given, list all panes."), None);
        assert_eq!(
            described("x", "Set {a} = b, then (c).").as_deref(),
            Some("x set a b then c")
        );
        assert_eq!(described("x", "Go."), None);
    }

    #[test]
    fn test_closest_form() {
        let skills = store();
        skills.borrow_mut().start("tmux").unwrap();
        let forms: Vec<(String, String)> = [
            ("tmux list sessions", "tmux list-sessions"),
            ("tmux ls", "tmux list-sessions"),
            ("tmux list windows", "tmux list-windows"),
            ("tmux new session", "tmux new-session"),
            ("tmux new window", "tmux new-window"),
            ("tmux next window", "tmux next-window"),
            ("tmux list clients", "tmux list-clients"),
            (
                "tmux list all clients attached to the server",
                "tmux list-clients",
            ),
            ("tmux switch client", "tmux switch-client"),
            ("tmux attach {text}", "tmux attach -t {text}"),
        ]
        .iter()
        .map(|(p, c)| (p.to_string(), c.to_string()))
        .collect();
        skills.borrow_mut().add_forms("tmux", &forms).unwrap();
        let skills = skills.borrow();
        let one = |step: &str| match skills.closest(step) {
            Closest::One(_, command, _) => command,
            other => panic!("{step}: {other:?}"),
        };
        assert_eq!(one("show my tmux sessions"), "tmux list-sessions");
        assert_eq!(one("start a new tmux session"), "tmux new-session");
        assert_eq!(one("open another tmux window"), "tmux new-window");
        assert_eq!(one("go to the next tmux window"), "tmux next-window");
        // A description phrase counts too.
        assert_eq!(
            one("which clients are attached to tmux"),
            "tmux list-clients"
        );
        // Fits two equally: ask which.
        assert_eq!(
            skills.closest("tmux windows"),
            Closest::Several(vec![
                "tmux list-windows".to_string(),
                "tmux new-window".to_string(),
                "tmux next-window".to_string()
            ])
        );
        // No tool named, a question, or nothing in common: not claimed.
        assert_eq!(skills.closest("show my sessions"), Closest::None);
        assert_eq!(skills.closest("what is tmux"), Closest::None);
        assert_eq!(skills.closest("tmux banana"), Closest::None);
    }

    #[test]
    fn test_manual_forms_are_checked() {
        let found = |sub: &str, alias: Option<&str>| crate::manual::Found {
            sub: sub.to_string(),
            words: sub.replace('-', " "),
            args: sub.to_string(),
            alias: alias.map(str::to_string),
            summary: "Does something.".to_string(),
        };
        let forms = manual_forms(
            "tmux",
            &[
                found("list-sessions", Some("ls")),
                found("new-window", None),
            ],
            None,
            &[],
        );
        assert_eq!(
            forms,
            [
                (
                    "tmux list sessions".to_string(),
                    "tmux list-sessions".to_string()
                ),
                ("tmux ls".to_string(), "tmux list-sessions".to_string()),
                (
                    "tmux does something".to_string(),
                    "tmux list-sessions".to_string()
                ),
                // The same description again is not a second phrase: a phrase means one command.
                ("tmux new window".to_string(), "tmux new-window".to_string()),
            ]
        );
        // A program that can never be learned gets nothing from its manual.
        assert!(manual_forms("bash", &[found("history", None)], None, &[]).is_empty());
        // Nor does one Cyore already knows (it is on the allowlist).
        assert!(manual_forms("git", &[found("status", None)], None, &[]).is_empty());
    }

    #[test]
    fn test_skill_tool_uses_forms() {
        let skills = store();
        skills.borrow_mut().start("ssh").unwrap();
        skills
            .borrow_mut()
            .add_form("ssh", "ssh settings for {host}", "ssh -G {host}")
            .unwrap();
        let tool = SkillTool {
            skills: skills.clone(),
        };
        assert!(tool.claims("ssh settings for myserver"));
        assert!(!tool.claims("ssh settings"));
        match tool.decide("ssh settings for myserver", &Memory::default()) {
            Decision::Propose(p) => {
                assert_eq!(p.command, "ssh -G myserver");
                assert_eq!(p.slots.get("host").map(String::as_str), Some("myserver"));
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(skills.borrow().forms(), ["ssh -G {host}"]);
    }

    #[test]
    fn test_store_saves_and_loads() {
        let dir = std::env::temp_dir().join(format!("cyore-skills-{}", std::process::id()));
        let file = dir.join("skills.txt");
        let (mut s, _) = SkillStore::load(Some(file.clone()), true);
        s.start("ssh").unwrap();
        s.add_form("ssh", "ssh version", "ssh -V").unwrap();
        let (loaded, warnings) = SkillStore::load(Some(file), true);
        assert!(warnings.is_empty());
        assert_eq!(loaded.forms(), ["ssh -V"]);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn test_forms_with_values() {
        let skills = store();
        {
            let mut s = skills.borrow_mut();
            s.start("jq").unwrap();
            s.add_forms(
                "jq",
                &[
                    (
                        "jq raw output {text} in {file}".into(),
                        "jq -r {text} {file}".into(),
                    ),
                    (
                        "jq raw input {text} in {file}".into(),
                        "jq -R {text} {file}".into(),
                    ),
                    (
                        "jq compact output {text} in {file}".into(),
                        "jq -c {text} {file}".into(),
                    ),
                    ("jq version".into(), "jq -V".into()),
                ],
            )
            .unwrap();
        }
        let s = skills.borrow();
        let values = |pairs: &[(&str, &str)]| -> BTreeMap<String, String> {
            pairs
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect()
        };
        // In other words: the values are the request's other words, in order.
        assert_eq!(
            s.closest("jq raw output of .name in data.json"),
            Closest::One(
                "jq raw output {text} in {file}".into(),
                "jq -r .name data.json".into(),
                values(&[("text", ".name"), ("file", "data.json")])
            )
        );
        assert_eq!(
            s.closest("show the compact output of . for ~/x/data.json with jq"),
            Closest::One(
                "jq compact output {text} in {file}".into(),
                "jq -c . ~/x/data.json".into(),
                values(&[("text", "."), ("file", "~/x/data.json")])
            )
        );
        // Too few values: not this form.
        assert_eq!(s.closest("jq raw output data.json"), Closest::None);
        // The learned command typed with its values.
        let (_, _, command, slots) = s.lookup("jq -r .name data.json").expect("typed");
        assert_eq!(command, "jq -r .name data.json");
        assert_eq!(slots, values(&[("text", ".name"), ("file", "data.json")]));
        assert!(s.lookup("jq -x .name data.json").is_none());
        // And it is still checked: a value read as an option is refused.
        let forms = s.forms();
        let refused = crate::safety::check_with(
            "jq -r --arg data.json",
            &values(&[("text", "--arg"), ("file", "data.json")]),
            None,
            &forms,
        );
        assert!(refused.is_err());
    }

    #[test]
    fn test_know_target() {
        for (step, name) in [
            ("do you know tmux", "tmux"),
            ("Do you know about tmux?", "tmux"),
            ("can you use jq", "jq"),
            ("have you learned tmux", "tmux"),
            ("do you know how to use tmux", "tmux"),
        ] {
            assert_eq!(know_target(step).as_deref(), Some(name), "{step}");
        }
        for step in [
            "do you know the time",
            "do you know what time it is",
            "can you use it all",
        ] {
            assert_eq!(know_target(step), None, "{step}");
        }
    }

    #[test]
    fn test_no_dataset_sentence_asks_about_a_tool() {
        use dataset::catalog::INTENTS;
        use dataset::grammar::expand;
        let mut wrong = Vec::new();
        for intent in INTENTS {
            let mut sentences: Vec<String> = intent.dev.iter().map(|s| s.to_string()).collect();
            for line in intent.phrasings {
                let body = line
                    .strip_prefix("do: ")
                    .or_else(|| line.strip_prefix("ask: "))
                    .unwrap_or(line);
                sentences.extend(expand(body).unwrap());
            }
            for sentence in sentences.iter().filter(|s| !s.contains('{')) {
                if let Some(name) = know_target(sentence) {
                    wrong.push(format!("{}: {sentence} → {name}", intent.name));
                }
            }
        }
        wrong.dedup();
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}
