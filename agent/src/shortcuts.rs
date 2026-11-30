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

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

use crate::memory::Memory;
use crate::safety::check;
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
];
/// Prefixes that tools own; a shortcut phrase may not start with one.
pub const RESERVED_PREFIXES: &[&str] = &[
    "cd",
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
];

const TEACH_USAGE: &str = "Usage: \"teach <phrase> = <command>\", e.g. teach deploy site = git push origin main. \"forget <phrase>\" removes one; \"shortcuts\" lists them.";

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
fn reserved(phrase: &str) -> Option<String> {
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
pub struct TeachTool {
    pub store: SharedStore,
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
        // The same check every command gets before it may run.
        if let Err(refusal) = check(command, &BTreeMap::new(), self.home.as_deref()) {
            return format!("Not saved: {refusal}.");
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
        self.store.borrow().get(step).is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        match self.store.borrow().get(step) {
            Some(command) => Decision::Propose(Proposal {
                command: command.clone(),
                slots: BTreeMap::new(),
                why: format!("your shortcut \"{}\"", normalise(step)),
            }),
            None => Decision::Say("That shortcut no longer exists.".to_string()),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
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

    #[test]
    fn test_cd_is_reserved() {
        let (teach, _, _) = tools(None, false);
        assert!(say(&teach, "teach cd = ls").starts_with("Not saved"));
        assert!(say(&teach, "teach cd src = ls").starts_with("Not saved"));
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
