// User shortcuts (add-teach-shortcuts): "teach deploy site = git push origin main".
//
// The model only knows its 50 commands and misreads some phrasings; a shortcut is an exact,
// reliable mapping for the user's own frequent commands. It does not weaken any rule:
//   - a command is only saved if `safety::check` accepts it at teach time, and
//   - it is checked again every time it is used, because the agent checks every proposal, so a
//     hand-edited shortcuts file cannot get anything past the safety layer.
// Using a shortcut is a normal proposal: shown, and run only after "y".
//
// Three tools share one store: `TeachTool` (teach / forget), `ListShortcutsTool` (shortcuts)
// and `ShortcutTool` (claims a step that equals a saved phrase).
//
// Values (add-shortcut-values): a phrase may contain `{name}` placeholders, each standing for one
// word of the request: `teach backup {file} = cp {file} backup/`, then `backup notes.txt`
// proposes `cp -n -v notes.txt backup/`. A quoted value may have spaces (`backup "My Notes.txt"`).
// Each value becomes a slot, so the safety check refuses one that starts with `-`, exactly like
// values the model fills in.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

use crate::memory::Memory;
use crate::safety::{check_with, learned_form_problem, not_learnable};
use crate::tools::{Decision, Proposal, Tool, after_prefix, is_word};

/// Whole steps that built-in tools own; a shortcut may not take them over.
pub const RESERVED_WORDS: &[&str] = &[
    "help",
    "history",
    "again",
    "repeat",
    "!!",
    "quit",
    "exit",
    "bye",
    "shortcuts",
    "cd",
    "fix",
    "fix it",
    "fix that",
    "fix this",
    "hi",
    "hello",
    "thanks",
    "learned",
];
/// Prefixes that tools own; a shortcut phrase may not start with one.
pub const RESERVED_PREFIXES: &[&str] = &[
    "research",
    "save",
    "cd",
    "explain",
    "filter",
    "| grep",
    "teach",
    "forget",
    "web",
    "search the web for",
    "scan ports",
    "scan network",
    "whois",
    "shodan",
    "map",
    "dork",
    "learn",
    "unlearn",
    "remember",
    "recall",
    "graph",
    "session",
    "sessions",
];

const TEACH_USAGE: &str = "Usage: \"teach <phrase> = <command>\", e.g. teach deploy site = git push origin main, or with a value: teach backup {file} = cp {file} backup/. \"forget <phrase>\" removes one; \"shortcuts\" lists them.";

/// The `{name}` placeholders of a phrase or command, in order. `None` if a brace is not part of
/// a well-formed placeholder (lowercase letters and `_`).
pub(crate) fn placeholders(text: &str) -> Option<Vec<String>> {
    let mut names = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find(['{', '}']) {
        if rest[open..].starts_with('}') {
            return None;
        }
        let close = rest[open..].find('}')? + open;
        let name = &rest[open + 1..close];
        if name.is_empty() || !name.chars().all(|c| c.is_ascii_lowercase() || c == '_') {
            return None;
        }
        names.push(name.to_string());
        rest = &rest[close + 1..];
    }
    Some(names)
}

/// Is `word` exactly one placeholder (`{file}`)? Its name if so.
pub(crate) fn placeholder_word(word: &str) -> Option<&str> {
    word.strip_prefix('{')?.strip_suffix('}')
}

/// Why a phrase/command pair with placeholders cannot be saved, if it cannot: every placeholder
/// in the phrase is a whole word and appears once, the phrase has at least one fixed word (so it
/// cannot swallow every request), and the command uses only the phrase's placeholders.
pub(crate) fn placeholder_problem(phrase: &str, command: &str) -> Option<String> {
    let in_phrase = placeholders(phrase)?;
    let Some(in_command) = placeholders(command) else {
        return Some("a `{` or `}` in the command is not a {name} placeholder".to_string());
    };
    if in_phrase.is_empty() && in_command.is_empty() {
        return None;
    }
    let words: Vec<&str> = phrase.split_whitespace().collect();
    if words
        .iter()
        .any(|w| w.contains('{') && placeholder_word(w).is_none())
    {
        return Some("a placeholder in the phrase must be a whole word, like {file}".to_string());
    }
    if words.iter().all(|w| placeholder_word(w).is_some()) {
        return Some(
            "the phrase needs at least one fixed word besides its placeholders".to_string(),
        );
    }
    let mut seen = std::collections::BTreeSet::new();
    if let Some(twice) = in_phrase.iter().find(|n| !seen.insert(n.as_str())) {
        return Some(format!("{{{twice}}} appears twice in the phrase"));
    }
    in_command
        .iter()
        .find(|n| !in_phrase.contains(n))
        .map(|n| format!("the command uses {{{n}}}, which the phrase does not have"))
}

/// A harmless value for a place, to check a form before it is saved. Some kinds have a shape
/// (safety.rs): a number, a web address, a DNS record type.
pub(crate) fn sample_value(name: &str) -> &'static str {
    match name {
        n if n.starts_with("count") => "1",
        "url" => "https://example.com",
        "record" => "MX",
        _ => "sample",
    }
}

/// Fill a command's placeholders. Spaces inside a value become `ARG_SPACE`, so the safety check
/// keeps the value one argument.
pub(crate) fn fill(command: &str, values: &BTreeMap<String, String>) -> String {
    let mut out = command.to_string();
    for (name, value) in values {
        out = out.replace(
            &format!("{{{name}}}"),
            &value.replace(' ', &crate::safety::ARG_SPACE.to_string()),
        );
    }
    out
}

/// The form phrases are stored and compared in: lowercase, single spaces, no trailing `?!.`.
pub fn normalise(phrase: &str) -> String {
    phrase
        .trim()
        .trim_end_matches(['?', '!', '.'])
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Why `phrase` (normalised) may not be a shortcut, if it may not.
pub(crate) fn reserved(phrase: &str) -> Option<String> {
    if is_word(phrase, RESERVED_WORDS) {
        return Some(format!("\"{phrase}\" is a built-in command"));
    }
    RESERVED_PREFIXES
        .iter()
        .find(|prefix| after_prefix(phrase, prefix).is_some())
        .map(|prefix| format!("phrases starting with \"{prefix}\" belong to a built-in tool"))
}

/// Saved shortcuts, phrase → command, optionally backed by a file.
pub struct ShortcutStore {
    map: BTreeMap<String, String>,
    /// Where to save; `None` keeps shortcuts in memory only (tests, no home directory).
    file: Option<PathBuf>,
    /// False in dry-run mode: shortcuts work for the session but are never written.
    save: bool,
}

pub type SharedStore = Rc<RefCell<ShortcutStore>>;

impl ShortcutStore {
    /// Load `file` if it exists. Returns the store and a warning for each line it skipped.
    pub fn load(file: Option<PathBuf>, save: bool) -> (Self, Vec<String>) {
        let text = file
            .as_ref()
            .and_then(|f| fs::read_to_string(f).ok())
            .unwrap_or_default();
        let (map, warnings) = parse(&text);
        (ShortcutStore { map, file, save }, warnings)
    }

    pub fn get(&self, phrase: &str) -> Option<&String> {
        self.map.get(&normalise(phrase))
    }

    /// The shortcut a request uses, if any: (phrase, filled command, values). An exact phrase
    /// wins; otherwise the phrase with placeholders that fits word for word, the one with the
    /// most fixed words first.
    pub fn lookup(&self, step: &str) -> Option<(String, String, BTreeMap<String, String>)> {
        lookup_in(&self.map, step)
    }

    pub fn entries(&self) -> impl Iterator<Item = (&String, &String)> {
        self.map.iter()
    }

    pub fn saves(&self) -> bool {
        self.save && self.file.is_some()
    }

    fn insert(&mut self, phrase: String, command: String) -> Result<(), String> {
        self.map.insert(phrase, command);
        self.persist()
    }

    fn remove(&mut self, phrase: &str) -> Result<bool, String> {
        let removed = self.map.remove(phrase).is_some();
        if removed {
            self.persist()?;
        }
        Ok(removed)
    }

    /// Write every shortcut, one `phrase = command` per line. Atomic: write a temporary file
    /// next to it, then rename, so a crash never leaves a half-written file.
    fn persist(&self) -> Result<(), String> {
        let (Some(file), true) = (&self.file, self.save) else {
            return Ok(());
        };
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir)
                .map_err(|e| format!("could not create {}: {e}", dir.display()))?;
        }
        let mut text = String::from("# Cyore shortcuts: phrase = command (see `teach` in cyore)\n");
        for (phrase, command) in &self.map {
            text.push_str(&format!("{phrase} = {command}\n"));
        }
        let temp = file.with_extension("tmp");
        fs::write(&temp, text)
            .and_then(|_| fs::rename(&temp, file))
            .map_err(|e| format!("could not save {}: {e}", file.display()))
    }
}

/// The phrase in `map` a request uses, if any: (phrase, filled command, values). An exact phrase
/// wins; otherwise the phrase with placeholders that fits word for word, the one with the most
/// fixed words first. Shared by shortcuts and learned tools (skills.rs).
pub(crate) fn lookup_in(
    map: &BTreeMap<String, String>,
    step: &str,
) -> Option<(String, String, BTreeMap<String, String>)> {
    if let Some(command) = map.get(&normalise(step)) {
        return Some((normalise(step), command.clone(), BTreeMap::new()));
    }
    // Quoted values ("My Notes.txt") are one word while matching.
    let quoted = crate::quoting::extract(step).ok()?;
    let text = quoted.text.trim().trim_end_matches(['?', '!', '.']);
    let words: Vec<&str> = text.split_whitespace().collect();
    let real = |word: &str| {
        quoted
            .values
            .iter()
            .find(|(stand_in, _)| stand_in == word)
            .map_or(word.to_string(), |(_, value)| value.clone())
    };
    let mut best: Option<(usize, &String, &String, BTreeMap<String, String>)> = None;
    for (phrase, command) in map {
        let pattern: Vec<&str> = phrase.split_whitespace().collect();
        if pattern.len() != words.len() || !phrase.contains('{') {
            continue;
        }
        let mut values = BTreeMap::new();
        let fits = pattern
            .iter()
            .zip(&words)
            .all(|(p, w)| match placeholder_word(p) {
                Some(name) => {
                    values.insert(name.to_string(), real(w));
                    true
                }
                None => p.eq_ignore_ascii_case(w),
            });
        let fixed = pattern
            .iter()
            .filter(|p| placeholder_word(p).is_none())
            .count();
        if fits && best.as_ref().is_none_or(|(f, ..)| fixed > *f) {
            best = Some((fixed, phrase, command, values));
        }
    }
    best.map(|(_, phrase, command, values)| (phrase.clone(), fill(command, &values), values))
}

/// Parse the file format. Blank lines and `#` comments are ignored; other lines without
/// `phrase = command` are skipped with a warning.
fn parse(text: &str) -> (BTreeMap<String, String>, Vec<String>) {
    let mut map = BTreeMap::new();
    let mut warnings = Vec::new();
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match line.split_once('=') {
            Some((phrase, command))
                if !normalise(phrase).is_empty() && !command.trim().is_empty() =>
            {
                map.insert(normalise(phrase), command.trim().to_string());
            }
            _ => warnings.push(format!(
                "shortcuts line {}: expected \"phrase = command\"",
                n + 1
            )),
        }
    }
    (map, warnings)
}

/// `teach <phrase> = <command>` and `forget <phrase>`.
/// How a routine is kept in the shortcuts file: `dev setup = do: start a new tmux session
/// named dev, then create a new tmux window in dev` (add-routines).
pub const ROUTINE: &str = "do: ";

/// The request a saved routine runs, if `command` is one.
pub fn routine_of(command: &str) -> Option<&str> {
    command.strip_prefix(ROUTINE).map(str::trim)
}

/// Is the right side of `teach <phrase> = …` several requests in words ("start a new tmux
/// session named dev, then create a new tmux window in dev") rather than one command? A
/// routine has steps: `then`, `;`, or ", " between requests; an explicit `do:` also counts.
///
/// A comma that is a word of its own is an argument (`cut -d , -f {count} {file}`).
fn looks_like_routine(command: &str) -> bool {
    command.starts_with(ROUTINE)
        || crate::steps::split_steps(command).len() > 1
        || command
            .match_indices(", ")
            .any(|(i, _)| i > 0 && !command[..i].ends_with(' '))
}

pub struct TeachTool {
    pub store: SharedStore,
    /// Learned tools (skills.rs): a command for a tool being learned is saved there instead.
    pub skills: crate::skills::SharedSkills,
    /// Home directory for `~` expansion in the teach-time safety check.
    pub home: Option<String>,
}

impl TeachTool {
    fn teach(&self, rest: &str) -> String {
        let Some((phrase, command)) = rest.split_once('=') else {
            return TEACH_USAGE.to_string();
        };
        let (phrase, command) = (normalise(phrase), command.trim());
        if phrase.is_empty() || command.is_empty() {
            return TEACH_USAGE.to_string();
        }
        if let Some(why) = reserved(&phrase) {
            return format!("Not saved: {why}.");
        }
        if let Some(why) = placeholder_problem(&phrase, command) {
            return format!("Not saved: {why}.");
        }
        // Several requests: a routine. Nothing is checked or run now: each step is decided,
        // checked and confirmed with y every time the routine runs (add-routines).
        if looks_like_routine(command) {
            let request = routine_of(command).unwrap_or(command).to_string();
            let mut store = self.store.borrow_mut();
            let saves = store.saves();
            let kept = if saves {
                "Saved"
            } else {
                "Learned for this session only (not saved to disk):"
            };
            return match store.insert(phrase.clone(), format!("{ROUTINE}{request}")) {
                Ok(()) => format!(
                    "{kept} routine \"{phrase}\": {request}. Say \"{phrase}\" to run it: each step is shown and needs your y."
                ),
                Err(e) => format!("Learned for this session, but {e}."),
            };
        }
        // The same check every command gets before it may run, with a harmless sample value
        // for each placeholder (the real values are checked again on every use).
        let samples: BTreeMap<String, String> = placeholders(command)
            .unwrap_or_default()
            .into_iter()
            .map(|name| {
                let value = sample_value(&name).to_string();
                (name, value)
            })
            .collect();
        let program = command.split_whitespace().next().unwrap_or_default();
        // A command for a tool being learned (`learn ssh`) is a learned form, not a shortcut.
        if self.skills.borrow().is_learning(program) {
            return self.teach_form(program, &phrase, command, &samples);
        }
        let learned = self.skills.borrow().forms();
        if let Err(refusal) = check_with(
            &fill(command, &samples),
            &samples,
            self.home.as_deref(),
            &learned,
        ) {
            // A program Cyore could learn: say how, instead of only "not on the allowlist".
            let hint = if not_learnable(program).is_none() {
                format!(" To teach me {program}, type `learn {program}` first")
            } else {
                String::new()
            };
            return format!("Not saved: {refusal}.{hint}");
        }
        let mut store = self.store.borrow_mut();
        let saves = store.saves();
        match store.insert(phrase.clone(), command.to_string()) {
            Ok(()) if saves => format!(
                "Saved: \"{phrase}\" → `{command}`. Type the phrase to use it (you still confirm with y)."
            ),
            Ok(()) => format!(
                "Learned for this session only (not saved to disk): \"{phrase}\" → `{command}`."
            ),
            Err(e) => format!("Learned for this session, but {e}."),
        }
    }

    /// Save a form for a tool being learned, after the safety check with this form allowed
    /// (so every other rule still applies: shell syntax, option injection, never-learnable
    /// programs, remote commands).
    fn teach_form(
        &self,
        program: &str,
        phrase: &str,
        command: &str,
        samples: &BTreeMap<String, String>,
    ) -> String {
        if let Some(why) = learned_form_problem(command) {
            return format!("Not saved: {why}.");
        }
        let mut forms = self.skills.borrow().forms();
        forms.push(command.to_string());
        if let Err(refusal) = check_with(
            &fill(command, samples),
            samples,
            self.home.as_deref(),
            &forms,
        ) {
            return format!("Not saved: {refusal}.");
        }
        // Only values named after a dataset pool can become training sentences.
        let untrainable: Vec<String> = placeholders(phrase)
            .unwrap_or_default()
            .into_iter()
            .filter(|name| !dataset::catalog::POOLS.iter().any(|p| p.name == name))
            .map(|name| format!("{{{name}}}"))
            .collect();
        let note = if untrainable.is_empty() {
            " The next `make release` trains the model on it.".to_string()
        } else {
            format!(
                " It works now, but {} is not one of the dataset's names (file, dir, host, text, pattern, program, process), so it won't be used for training.",
                untrainable.join(", ")
            )
        };
        let mut skills = self.skills.borrow_mut();
        let saves = skills.saves();
        match skills.add_form(program, phrase, command) {
            Ok(()) if saves => format!(
                "Learned for {program}: \"{phrase}\" → `{command}`. Type the phrase to use it (you still confirm with y).{note}"
            ),
            Ok(()) => format!(
                "Learned for {program}, for this session only (not saved to disk): \"{phrase}\" → `{command}`."
            ),
            Err(e) => format!("Learned for this session, but {e}."),
        }
    }

    fn forget(&self, rest: &str) -> String {
        let phrase = normalise(rest);
        if phrase.is_empty() {
            return TEACH_USAGE.to_string();
        }
        match self.store.borrow_mut().remove(&phrase) {
            Ok(true) => format!("Forgot \"{phrase}\"."),
            Ok(false) => format!("There is no shortcut \"{phrase}\"."),
            Err(e) => format!("Forgot \"{phrase}\" for this session, but {e}."),
        }
    }
}

impl Tool for TeachTool {
    fn name(&self) -> &str {
        "teach"
    }
    fn help(&self) -> &str {
        "teach <phrase> = <command> / forget <phrase>: your own shortcuts (still checked and confirmed)"
    }
    fn claims(&self, step: &str) -> bool {
        let step = step.trim();
        // "teach me tmux" asks Cyore to learn tmux, not for a shortcut (fix-tablet-session):
        // with no `=`, it is left to the learn tools.
        if let Some(rest) = after_prefix(step, "teach")
            && !rest.contains('=')
            && let ["me" | "us" | "yourself" | "myself", _, ..] =
                rest.split_whitespace().collect::<Vec<_>>().as_slice()
        {
            return false;
        }
        after_prefix(step, "teach").is_some() || after_prefix(step, "forget").is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        let step = step.trim();
        Decision::Say(match after_prefix(step, "teach") {
            Some(rest) => self.teach(rest),
            None => self.forget(after_prefix(step, "forget").unwrap_or_default()),
        })
    }
}

/// `shortcuts`: list them.
pub struct ListShortcutsTool {
    pub store: SharedStore,
}

impl Tool for ListShortcutsTool {
    fn name(&self) -> &str {
        "shortcuts"
    }
    fn help(&self) -> &str {
        "shortcuts: list your shortcuts"
    }
    fn claims(&self, step: &str) -> bool {
        is_word(step, &["shortcuts"])
    }
    fn decide(&self, _: &str, _: &Memory) -> Decision {
        let store = self.store.borrow();
        let lines: Vec<String> = store
            .entries()
            .map(|(phrase, command)| format!("  {phrase}  →  {command}"))
            .collect();
        Decision::Say(if lines.is_empty() {
            format!("No shortcuts yet. {TEACH_USAGE}")
        } else {
            lines.join("\n")
        })
    }
}

/// Claims a step that is exactly a saved phrase and proposes its command.
pub struct ShortcutTool {
    pub store: SharedStore,
}

impl Tool for ShortcutTool {
    fn name(&self) -> &str {
        "shortcut"
    }
    fn help(&self) -> &str {
        "<a saved phrase>: run your shortcut's command (you confirm it)"
    }
    fn claims(&self, step: &str) -> bool {
        self.store.borrow().lookup(step).is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        match self.store.borrow().lookup(step) {
            // A routine is run by the agent as steps; it reaches here only inside a longer
            // request ("dev setup and show disk space").
            Some((phrase, command, _)) if routine_of(&command).is_some() => Decision::Say(format!(
                "\"{phrase}\" is a routine: say it on its own to run its steps."
            )),
            // The values are slots: the safety check refuses one that starts with `-`.
            Some((phrase, command, values)) => Decision::Propose(Proposal {
                command,
                slots: values,
                why: format!("your shortcut \"{phrase}\""),
            }),
            None => Decision::Say("That shortcut no longer exists.".to_string()),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::safety::check;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// A fresh file path in the system temp directory (the file itself is not created).
    pub(crate) fn temp_file() -> PathBuf {
        static N: AtomicUsize = AtomicUsize::new(0);
        std::env::temp_dir().join(format!(
            "cyore-shortcuts-test-{}-{}/shortcuts.txt",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ))
    }

    fn tools(file: Option<PathBuf>, save: bool) -> (TeachTool, ShortcutTool, SharedStore) {
        let store = Rc::new(RefCell::new(ShortcutStore::load(file, save).0));
        let teach = TeachTool {
            store: store.clone(),
            skills: std::rc::Rc::new(std::cell::RefCell::new(
                crate::skills::SkillStore::load(None, false).0,
            )),
            home: Some("/home/u".into()),
        };
        (
            teach,
            ShortcutTool {
                store: store.clone(),
            },
            store,
        )
    }

    fn say(tool: &dyn Tool, step: &str) -> String {
        assert!(tool.claims(step), "{step}");
        match tool.decide(step, &Memory::default()) {
            Decision::Say(text) => text,
            other => panic!("{other:?}"),
        }
    }

    /// A lone comma is an argument; a comma after a word still separates a routine's requests.
    #[test]
    fn test_a_lone_comma_is_not_a_routine() {
        assert!(!looks_like_routine("cut -d , -f {count} {file}"));
        assert!(looks_like_routine("who am i, show the date"));
    }

    #[test]
    fn test_cd_is_reserved() {
        let (teach, _, _) = tools(None, false);
        assert!(say(&teach, "teach cd = ls").starts_with("Not saved"));
        assert!(say(&teach, "teach cd src = ls").starts_with("Not saved"));
    }

    #[test]
    fn test_shortcuts_with_values() {
        let (teach, shortcut, _) = tools(None, false);
        assert!(say(&teach, "teach backup {file} = cp {file} backup/").contains("backup {file}"));
        assert!(
            say(&teach, "teach show log {name} = tail -n 50 logs/{name}.log").contains("show log")
        );
        let proposed = |step: &str| match shortcut.decide(step, &Memory::default()) {
            Decision::Propose(p) => p,
            other => panic!("{step}: {other:?}"),
        };
        let p = proposed("backup notes.txt");
        assert_eq!(
            p.command,
            "cp {file} backup/".replace("{file}", "notes.txt")
        );
        assert_eq!(p.slots["file"], "notes.txt");
        assert_eq!(proposed("Show Log app").command, "tail -n 50 logs/app.log");
        // A quoted value with spaces stays one argument.
        let p = proposed("backup \"My Notes.txt\"");
        let checked = check(&p.command, &p.slots, None).unwrap();
        assert_eq!(checked.args().last().map(String::as_str), Some("backup/"));
        assert!(checked.args().iter().any(|a| a == "My Notes.txt"));
        // A value starting with `-` is refused when used, like a value from the model.
        // (cp refuses `-rf` itself; tail shows the general rule for values.)
        let p = proposed("backup -rf");
        assert!(check(&p.command, &p.slots, None).is_err());
        let p = proposed("show log -x");
        assert!(
            check(&p.command, &p.slots, None)
                .unwrap_err()
                .0
                .contains("starts with `-`")
        );
        // Word counts must match; other requests are not claimed.
        assert!(!shortcut.claims("backup a b") && !shortcut.claims("backup"));
    }

    #[test]
    fn test_bad_placeholders_refused() {
        let (teach, _, _) = tools(None, false);
        for (line, why) in [
            ("teach {x} = ls {x}", "at least one fixed word"),
            ("teach copy {a} = cp {a} {b}", "does not have"),
            ("teach copy {a} {a} = cp {a} x", "twice"),
            ("teach copy x{a} = cp {a} x", "whole word"),
            ("teach copy {A} = cp {A} x", "Not saved"),
            ("teach wipe {d} = rm -rf {d}", "blocked"),
        ] {
            let said = say(&teach, line);
            assert!(
                said.starts_with("Not saved") && said.contains(why),
                "{line}: {said}"
            );
        }
    }

    #[test]
    fn test_teach_me_is_not_a_shortcut() {
        // "teach me tmux" asks Cyore to learn tmux (fix-tablet-session); a shortcut has `=`.
        let (teach, _, _) = tools(None, false);
        assert!(!teach.claims("teach me tmux"));
        assert!(!teach.claims("teach yourself how to use jq"));
        assert!(teach.claims("teach me = echo hi"));
        assert!(teach.claims("teach deploy site = git push origin main"));
        assert!(teach.claims("teach"));
    }

    #[test]
    fn test_teach_use_and_persist() {
        let file = temp_file();
        let (teach, shortcut, _) = tools(Some(file.clone()), true);
        assert!(say(&teach, "teach Deploy  Site = git push origin main").starts_with("Saved"));
        assert!(shortcut.claims("deploy site!"));
        match shortcut.decide("DEPLOY SITE", &Memory::default()) {
            Decision::Propose(p) => {
                assert_eq!(p.command, "git push origin main");
                assert!(p.why.contains("your shortcut"));
            }
            other => panic!("{other:?}"),
        }
        // A new store reads it back from the file.
        let (store, warnings) = ShortcutStore::load(Some(file.clone()), true);
        assert!(warnings.is_empty());
        assert_eq!(store.get("deploy site").unwrap(), "git push origin main");
        // Forget removes it from the file too.
        assert_eq!(say(&teach, "forget deploy site"), "Forgot \"deploy site\".");
        assert!(!shortcut.claims("deploy site"));
        assert!(
            ShortcutStore::load(Some(file), true)
                .0
                .get("deploy site")
                .is_none()
        );
    }

    #[test]
    fn test_unsafe_and_reserved_refused() {
        let (teach, _, store) = tools(None, false);
        assert!(say(&teach, "teach clean = rm -rf build").contains("`rm` is blocked"));
        assert!(say(&teach, "teach x = ls | grep a").contains("shell syntax"));
        assert!(say(&teach, "teach x = npm run build").contains("not on the allowlist"));
        assert!(say(&teach, "teach help = ls").contains("built-in command"));
        assert!(say(&teach, "teach web stuff = ls").contains("\"web\""));
        assert!(say(&teach, "teach scan ports now = ls").contains("\"scan ports\""));
        assert_eq!(store.borrow().entries().count(), 0);
        for step in [
            "teach",
            "teach = ls",
            "teach deploy =",
            "teach no equals sign",
        ] {
            assert!(say(&teach, step).starts_with("Usage:"), "{step}");
        }
    }

    #[test]
    fn test_dry_run_saves_nothing() {
        let file = temp_file();
        let (teach, shortcut, _) = tools(Some(file.clone()), false);
        assert!(say(&teach, "teach where = pwd").contains("not saved to disk"));
        assert!(shortcut.claims("where"));
        assert!(!file.exists());
    }

    #[test]
    fn test_parse_skips_bad_lines() {
        let (map, warnings) =
            parse("# comment\n\nwhere = pwd\nno equals here\n = ls\nlog = git log\n");
        assert_eq!(map.len(), 2);
        assert_eq!(map["log"], "git log");
        assert_eq!(warnings.len(), 2);
        assert!(warnings[0].contains("line 4"));
    }

    #[test]
    fn test_list() {
        let (teach, _, store) = tools(None, false);
        let list = ListShortcutsTool { store };
        assert!(say(&list, "shortcuts").starts_with("No shortcuts yet"));
        say(&teach, "teach where = pwd");
        assert!(say(&list, "shortcuts").contains("where  →  pwd"));
    }
}
