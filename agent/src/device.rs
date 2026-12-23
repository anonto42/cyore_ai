// What is installed on this computer (add-device-knowledge).
//
// "learn all the commands on this device" runs one command, `man -s 1,8 -k .` (shown, needs y),
// which lists every installed manual with its one-line purpose ("tmux (1) - terminal
// multiplexer"). The programs that are really on PATH are kept in `device.txt`, so Cyore knows
// what each tool here is for: "which tool can convert images" searches it, and a request that
// names an installed tool Cyore has not learned yet gets an offer to learn it from its manual.
//
// Nothing here runs a program: the agent runs `man`, this module only reads text and files.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use crate::memory::Memory;
use crate::skills::SharedSkills;
use crate::tools::{Decision, Tool, after_prefix};

pub type SharedDevice = Rc<RefCell<DeviceIndex>>;

/// The installed programs and what each is for, in name order.
#[derive(Debug, Default)]
pub struct DeviceIndex {
    tools: BTreeMap<String, String>,
    file: Option<PathBuf>,
    save: bool,
}

impl DeviceIndex {
    /// Load `file` if it exists. `save` = false keeps changes in memory (a dry run).
    pub fn load(file: Option<PathBuf>, save: bool) -> Self {
        let tools = file
            .as_ref()
            .and_then(|f| fs::read_to_string(f).ok())
            .map(|text| parse_file(&text))
            .unwrap_or_default();
        DeviceIndex { tools, file, save }
    }

    pub fn len(&self) -> usize {
        self.tools.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tools.is_empty()
    }

    pub fn saves(&self) -> bool {
        self.save && self.file.is_some()
    }

    /// What `name` is for, if it is in the list.
    pub fn purpose(&self, name: &str) -> Option<&str> {
        self.tools.get(name).map(String::as_str)
    }

    /// Replace the list with `tools`, and write the file (temporary file, then rename).
    pub fn replace(&mut self, tools: BTreeMap<String, String>) -> Result<(), String> {
        self.tools = tools;
        let (Some(file), true) = (&self.file, self.save) else {
            return Ok(());
        };
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir)
                .map_err(|e| format!("could not create {}: {e}", dir.display()))?;
        }
        let mut text = String::from(
            "# The programs installed on this computer and what each is for (cyore: learn all the\n\
             # commands on this device). Written by Cyore; read-only knowledge, it allows nothing.\n",
        );
        for (name, purpose) in &self.tools {
            text.push_str(&format!("{name} = {purpose}\n"));
        }
        let temp = file.with_extension("tmp");
        fs::write(&temp, text)
            .and_then(|_| fs::rename(&temp, file))
            .map_err(|e| format!("could not save {}: {e}", file.display()))
    }

    /// The tools whose name or purpose best fits `query` ("convert images"), best first, at
    /// most `limit`. A rare word counts more than a common one ("json" in a few purposes beats
    /// "read" in hundreds: inverse document frequency).
    pub fn search(&self, query: &str, limit: usize) -> Vec<(&str, &str)> {
        let wanted = content_words(query);
        if wanted.is_empty() {
            return Vec::new();
        }
        let purposes: Vec<(&str, &str, Vec<String>)> = self
            .tools
            .iter()
            .map(|(name, purpose)| (name.as_str(), purpose.as_str(), content_words(purpose)))
            .collect();
        let total = purposes.len() as f64;
        let weight = |word: &String| {
            let with = purposes.iter().filter(|(_, _, w)| w.contains(word)).count() as f64;
            ((total + 1.0) / (with + 1.0)).ln() + 1.0
        };
        let weights: Vec<f64> = wanted.iter().map(weight).collect();
        let mut scored: Vec<(f64, &str, &str)> = purposes
            .iter()
            .filter_map(|(name, purpose, words)| {
                let mut score: f64 = wanted
                    .iter()
                    .zip(&weights)
                    .filter(|(w, _)| words.contains(w))
                    .map(|(_, weight)| weight)
                    .sum();
                // A tool's name counts as one more word of its purpose, weighted like the rest:
                // "feh" (a rare word) puts feh first, "file" (common) barely helps `file`.
                score += wanted
                    .iter()
                    .zip(&weights)
                    .filter(|(w, _)| w.as_str() == *name)
                    .map(|(_, weight)| weight)
                    .sum::<f64>();
                (score > 0.0).then_some((score, *name, *purpose))
            })
            .collect();
        // Best score first; among equals, the shorter (more focused) purpose, then the name.
        scored.sort_by(|a, b| {
            b.0.total_cmp(&a.0)
                .then(a.2.len().cmp(&b.2.len()))
                .then(a.1.cmp(b.1))
        });
        scored
            .into_iter()
            .take(limit)
            .map(|(_, name, purpose)| (name, purpose))
            .collect()
    }
}

/// Where a program officially lives on the web, from the package that installed it
/// (add-official-sources): its `Homepage:` (dpkg: Debian, Ubuntu) or `%URL%` (pacman: Arch). The
/// package managers' own records on disk are read, as `packages` does: no program is started and
/// nothing is contacted. `root` is `/` except in tests.
#[derive(Debug, Clone, PartialEq)]
pub struct Homepage {
    pub package: String,
    pub url: String,
}

pub fn official_homepage(tool: &str, root: &Path) -> Option<Homepage> {
    if !dataset::learned::is_tool_name(tool) {
        return None;
    }
    dpkg_homepage(tool, root)
        .or_else(|| pacman_homepage(tool, root))
        .filter(|h| plain_web_url(&h.url))
}

/// Where a program can be installed (with and without the merged /usr).
const BIN_DIRS: &[&str] = &["/usr/bin", "/bin", "/usr/sbin", "/sbin", "/usr/local/bin"];

/// The programs the dpkg package `package` installs (`ripgrep` → `rg`, `fd-find` → `fdfind`,
/// `bat` → `batcat`), from its file list under `root`; empty when there is no such package.
/// One or two small files are read: no search of every package (improve-learned-tool-use:
/// "search for hello with ripgrep" names `rg`).
pub fn package_programs(package: &str, root: &Path) -> Vec<String> {
    if !dataset::learned::is_tool_name(package) {
        return Vec::new();
    }
    let info = root.join("var/lib/dpkg/info");
    let arch = match std::env::consts::ARCH {
        "x86_64" => "amd64",
        "aarch64" => "arm64",
        "x86" => "i386",
        other => other,
    };
    let list = [format!("{package}.list"), format!("{package}:{arch}.list")]
        .iter()
        .find_map(|name| fs::read_to_string(info.join(name)).ok());
    let Some(list) = list else {
        return Vec::new();
    };
    list.lines()
        .filter_map(|line| {
            let (dir, name) = line.rsplit_once('/')?;
            BIN_DIRS.contains(&dir).then(|| name.to_string())
        })
        .filter(|name| dataset::learned::is_tool_name(name))
        .collect()
}

fn dpkg_homepage(tool: &str, root: &Path) -> Option<Homepage> {
    let info = root.join("var/lib/dpkg/info");
    let paths: Vec<String> = BIN_DIRS.iter().map(|d| format!("{d}/{tool}")).collect();
    let owns = |list: &Path| {
        fs::read_to_string(list)
            .map(|text| text.lines().any(|l| paths.iter().any(|p| p == l)))
            .unwrap_or(false)
    };
    // The package is usually named after the program: look there first, then everywhere.
    let package = fs::read_dir(&info)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "list"))
        .map(|p| {
            let stem = p
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            let name = stem.split(':').next().unwrap_or_default().to_string();
            (name != tool, name, p)
        })
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .find(|(_, _, list)| owns(list))
        .map(|(_, name, _)| name)?;
    let status = fs::read_to_string(root.join("var/lib/dpkg/status")).ok()?;
    status.split("\n\n").find_map(|entry| {
        let field = |name: &str| {
            entry
                .lines()
                .find_map(|l| l.strip_prefix(name))
                .map(|v| v.trim().to_string())
        };
        (field("Package:")? == package).then_some(())?;
        Some(Homepage {
            package: package.clone(),
            url: field("Homepage:")?,
        })
    })
}

fn pacman_homepage(tool: &str, root: &Path) -> Option<Homepage> {
    let local = root.join("var/lib/pacman/local");
    let paths: Vec<String> = BIN_DIRS
        .iter()
        .map(|d| format!("{}/{tool}", d.trim_start_matches('/')))
        .collect();
    fs::read_dir(local).ok()?.flatten().find_map(|entry| {
        let dir = entry.path();
        let files = fs::read_to_string(dir.join("files")).ok()?;
        files
            .lines()
            .any(|l| paths.iter().any(|p| p == l))
            .then_some(())?;
        let desc = fs::read_to_string(dir.join("desc")).ok()?;
        let mut lines = desc.lines();
        let value = |key: &str, lines: &mut std::str::Lines| {
            lines.by_ref().find(|l| *l == key)?;
            lines.next().map(str::to_string)
        };
        let package = value("%NAME%", &mut desc.lines())?;
        Some(Homepage {
            package,
            url: value("%URL%", &mut lines)?,
        })
    })
}

/// One plain http(s) address, nothing a check would refuse (no spaces, quotes or shell syntax).
fn plain_web_url(url: &str) -> bool {
    (url.starts_with("https://") || url.starts_with("http://"))
        && url.len() < 300
        && url
            .chars()
            .all(|c| c.is_ascii_graphic() && !"\"'`$;|&<>()\\{}".contains(c))
}

/// `name = purpose` lines; `#` comments and anything else are skipped.
fn parse_file(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .filter_map(|l| l.split_once(" = "))
        .map(|(name, purpose)| (name.trim().to_string(), purpose.trim().to_string()))
        .filter(|(name, purpose)| dataset::learned::is_tool_name(name) && !purpose.is_empty())
        .collect()
}

/// The programs in `man -k` output (`tmux (1) - terminal multiplexer`, `gzip, gunzip (1) -
/// compress …`) for which `installed` is true, with their purpose. The first description of a
/// name wins (section 1 comes before 8).
pub fn parse_apropos(text: &str, installed: impl Fn(&str) -> bool) -> BTreeMap<String, String> {
    let mut tools = BTreeMap::new();
    for line in text.lines() {
        let Some((names, purpose)) = line.split_once(" - ") else {
            continue;
        };
        let Some((names, _section)) = names.trim().rsplit_once(" (") else {
            continue;
        };
        let purpose = purpose.trim();
        for name in names.split(", ").map(str::trim) {
            if dataset::learned::is_tool_name(name)
                && !purpose.is_empty()
                && !tools.contains_key(name)
                && installed(name)
            {
                tools.insert(name.to_string(), purpose.to_string());
            }
        }
    }
    tools
}

/// Words that carry no meaning for matching.
const STOP_WORDS: &[&str] = &[
    "a", "an", "the", "and", "or", "of", "to", "for", "in", "on", "with", "from", "by", "at", "as",
    "is", "are", "be", "it", "its", "this", "that", "these", "my", "me", "i", "you", "your", "can",
    "could", "should", "would", "will", "do", "does", "use", "using", "tool", "tools", "program",
    "programs", "app", "command", "commands", "which", "what", "there", "any", "some", "all",
    "please", "want", "need", "how", "into", "about", "other", "etc", "between",
];

/// The meaningful words of `text`, lowercase, plurals made singular ("images" → "image"), stop
/// words left out. Shared by the tool search and the learned-form matcher (skills.rs).
pub fn content_words(text: &str) -> Vec<String> {
    text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '+'))
        .map(|w| w.trim_matches('-').to_ascii_lowercase())
        .filter(|w| !w.is_empty() && !STOP_WORDS.contains(&w.as_str()))
        .map(|w| singular(&w))
        .collect()
}

/// "sessions" → "session", "processes" → "process", "files" → "file"; short words and "-ss"
/// words are kept ("ls", "access").
fn singular(word: &str) -> String {
    if word.len() > 4 && word.ends_with("sses") {
        return word[..word.len() - 2].to_string();
    }
    if word.len() > 3 && word.ends_with('s') && !word.ends_with("ss") {
        return word[..word.len() - 1].to_string();
    }
    word.to_string()
}

/// Does `step` ask to learn every tool on this computer ("learn all the commands on this
/// device", "learn the tools installed on my computer")?
pub fn asks_learn_device(step: &str) -> bool {
    let Some(rest) = after_prefix(step.trim(), "learn") else {
        return false;
    };
    let words: Vec<String> = rest
        .split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| !c.is_ascii_alphanumeric())
                .to_ascii_lowercase()
        })
        .collect();
    let has = |set: &[&str]| words.iter().any(|w| set.contains(&w.as_str()));
    has(&[
        "device",
        "computer",
        "system",
        "machine",
        "pc",
        "laptop",
        "installed",
        "here",
    ]) && has(&[
        "commands",
        "command",
        "tools",
        "tool",
        "programs",
        "program",
        "everything",
        "all",
        "every",
        "apps",
    ])
}

/// The need in "which tool can convert images", "is there a program to resize photos", "what
/// command should I use for json": `convert images`. Not a question about Cyore's own tools
/// ("which tools can you run"): those are its help.
pub fn tool_question(step: &str) -> Option<String> {
    let lower = step
        .trim()
        .trim_end_matches(['?', '!', '.'])
        .to_ascii_lowercase();
    let words: Vec<&str> = lower.split_whitespace().collect();
    if words
        .iter()
        .any(|w| matches!(*w, "you" | "your" | "cyore" | "yourself"))
    {
        return None;
    }
    let lead = [
        "which tool ",
        "which program ",
        "which command ",
        "which app ",
        "what tool ",
        "what program ",
        "what command ",
        "what app ",
        "is there a tool ",
        "is there a program ",
        "is there a command ",
        "is there an app ",
        "find a tool ",
        "find me a tool ",
        "find a program ",
    ];
    let rest = lead.iter().find_map(|l| lower.strip_prefix(l))?;
    // "which tool can convert images": the words after the helper verb.
    let rest = rest
        .split_whitespace()
        .skip_while(|w| {
            matches!(
                *w,
                "can"
                    | "could"
                    | "should"
                    | "would"
                    | "will"
                    | "do"
                    | "does"
                    | "i"
                    | "to"
                    | "for"
                    | "that"
                    | "which"
                    | "use"
                    | "is"
                    | "here"
                    | "installed"
                    | "lets"
                    | "me"
            )
        })
        .collect::<Vec<_>>()
        .join(" ");
    (!content_words(&rest).is_empty()).then_some(rest)
}

/// "learn all the commands on this device" and "which tool can …".
pub struct DeviceTool {
    pub device: SharedDevice,
    pub skills: SharedSkills,
}

impl DeviceTool {
    fn answer(&self, need: &str) -> String {
        let device = self.device.borrow();
        if device.is_empty() {
            return "I don't know the tools on this computer yet. Type `learn all the commands on this device` first: I read the one-line description of every installed manual (one command, shown first)."
                .to_string();
        }
        let found = device.search(need, 6);
        if found.is_empty() {
            return format!(
                "None of the {} programs installed here says it can {need}.",
                device.len()
            );
        }
        let skills = self.skills.borrow();
        let mut lines = vec![format!("Installed here, for \"{need}\":")];
        for (name, purpose) in found {
            let status = status_of(name, &skills);
            lines.push(format!("  {name} — {purpose}  ({status})"));
        }
        lines.join("\n")
    }
}

/// What Cyore can do with an installed program right now.
fn status_of(name: &str, skills: &crate::skills::SkillStore) -> String {
    use crate::safety::{ALLOWLIST, BUILTINS, not_learnable};
    if ALLOWLIST.contains(&name) || BUILTINS.contains(&name) {
        "I can run it: ask in plain words".to_string()
    } else if skills
        .tools()
        .iter()
        .any(|t| t.name == name && !t.forms.is_empty())
    {
        "learned".to_string()
    } else if not_learnable(name).is_some() {
        "never run by Cyore".to_string()
    } else {
        format!("not learned yet: learn {name}")
    }
}

impl Tool for DeviceTool {
    fn name(&self) -> &str {
        "device"
    }
    fn help(&self) -> &str {
        "learn all the commands on this device: what every installed tool is for; which tool can <do something>"
    }
    fn claims(&self, step: &str) -> bool {
        // Before the list exists, "which tool …" keeps its old answer (the help on Cyore's tools).
        asks_learn_device(step)
            || (!self.device.borrow().is_empty() && tool_question(step).is_some())
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        if asks_learn_device(step) {
            return Decision::LearnDevice;
        }
        match tool_question(step) {
            Some(need) => Decision::Say(self.answer(&need)),
            None => Decision::Say("Ask: which tool can <do something>?".to_string()),
        }
    }
}

/// A request that names a program installed here that Cyore has not learned ("show my tmux
/// sessions"): instead of letting the model guess (it proposed `last -n 20` for that), offer to
/// learn the program from its manual, then answer the request. A question about the program
/// ("what is tmux") is left to research.
pub struct OfferLearnTool {
    pub skills: SharedSkills,
    /// The router's words and the catalog's: a program named like an ordinary word ("watch",
    /// "top", "free") is not taken as a tool name.
    pub known_words: HashSet<String>,
    pub enabled: bool,
}

/// Every word in the catalog's phrasings (lowercase), so "top processes" or "free memory" is
/// never read as naming the programs `top` or `free`.
pub fn catalog_words() -> HashSet<String> {
    dataset::catalog::catalog()
        .intents
        .iter()
        .flat_map(|i| i.phrasings.iter().chain(i.tests).chain(i.dev))
        .flat_map(|p| {
            p.split(|c: char| !c.is_ascii_alphanumeric())
                .map(str::to_ascii_lowercase)
                .collect::<Vec<_>>()
        })
        .filter(|w| !w.is_empty())
        .collect()
}

impl OfferLearnTool {
    fn program_in(&self, step: &str) -> Option<String> {
        // "learn everything about tmux" starts like a question, but asks to learn the program it
        // names (fix-tablet-session), so it is looked at here too.
        if !self.enabled || (asks_about(step) && !learning_request(step)) {
            return None;
        }
        let skills = self.skills.borrow();
        // A request that names a learned tool is that tool's: "join the lines of a.txt with
        // paste" is paste's, not an offer to learn join.
        if skills.named_tool(step).is_some() {
            return None;
        }
        let words: Vec<String> = step
            .split_whitespace()
            .map(|w| {
                w.trim_matches(|c: char| !(c.is_ascii_alphanumeric() || "._+-".contains(c)))
                    .to_ascii_lowercase()
            })
            .collect();
        // The program after "with", "using", "via" or "use" first: "convert notes.txt … with
        // iconv" is about iconv, not ImageMagick's convert.
        let named = words
            .windows(2)
            .filter(|pair| matches!(pair[0].as_str(), "with" | "using" | "via" | "use"))
            .map(|pair| pair[1].clone());
        named.chain(words.iter().cloned()).find(|w| {
            dataset::learned::is_tool_name(w)
                && w.len() > 1
                && !self.known_words.contains(w)
                && crate::safety::not_learnable(w).is_none()
                && !skills.is_learning(w)
                && crate::skills::installed_at(w).is_some()
        })
    }
}

/// "i want to learn tmux", "learn evenry think about tmux", "teach me tmux": a sentence that asks
/// Cyore to learn a program, in the user's own words. Exact forms (`learn tmux`) are the learn
/// tool's; with these, a named installed program starts the same flow (fix-tablet-session).
pub fn learning_request(step: &str) -> bool {
    step.split_whitespace().any(|w| {
        matches!(
            w.trim_matches(|c: char| !c.is_ascii_alphanumeric())
                .to_ascii_lowercase()
                .as_str(),
            "learn" | "learning" | "teach" | "teaching"
        )
    })
}

/// "what is tmux", "tell me about rsync", "research jq": a question about a thing, for research.
pub fn asks_about(step: &str) -> bool {
    let lower = step.trim().to_ascii_lowercase();
    [
        "what is ",
        "what's ",
        "what are ",
        "who ",
        "tell me about ",
        "explain ",
        "research ",
        "define ",
        "meaning of ",
        "web ",
        "learn ",
        "teach ",
        "unlearn ",
        "forget ",
        "help",
    ]
    .iter()
    .any(|p| lower.starts_with(p))
}

impl Tool for OfferLearnTool {
    fn name(&self) -> &str {
        "offer-learn"
    }
    fn help(&self) -> &str {
        "<a request naming an installed tool I don't know>: I offer to learn it from its manual"
    }
    fn claims(&self, step: &str) -> bool {
        self.program_in(step).is_some()
    }
    fn decide(&self, step: &str, memory: &Memory) -> Decision {
        match self.program_in(step) {
            // Asked to learn it: exactly what `learn tmux` does (research, then its manual).
            Some(tool) if learning_request(step) => crate::skills::LearnTool {
                skills: self.skills.clone(),
            }
            .decide(&format!("learn {tool}"), memory),
            Some(tool) => Decision::Learn {
                note: format!(
                    "{tool} is installed here, but I haven't learned its commands yet. I can read its manual to learn them, then do what you asked."
                ),
                tool,
                research: None,
                read_manual: true,
                then: Some(step.to_string()),
            },
            None => Decision::Say("I don't know that tool.".to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_apropos() {
        let text = "\
tmux (1)             - terminal multiplexer
gzip, gunzip (1)     - compress or expand files
convert (1)          - convert between image formats as well as resize an image
notinstalled (1)     - something
tmux (8)             - a second description is ignored
broken line without a dash
";
        let tools = parse_apropos(text, |name| name != "notinstalled");
        assert_eq!(
            tools.keys().map(String::as_str).collect::<Vec<_>>(),
            ["convert", "gunzip", "gzip", "tmux"]
        );
        assert_eq!(tools["tmux"], "terminal multiplexer");
        assert_eq!(tools["gunzip"], "compress or expand files");
    }

    #[test]
    fn test_search() {
        let mut index = DeviceIndex::default();
        index
            .replace(parse_apropos(
                "convert (1) - convert between image formats as well as resize an image\n\
                 jq (1) - Command-line JSON processor\n\
                 tmux (1) - terminal multiplexer\n\
                 feh (1) - image viewer and cataloguer\n\
                 file (1) - determine file type\n\
                 gzip (1) - compress or expand files\n\
                 ls (1) - list directory contents\n\
                 cat (1) - concatenate files and print on the standard output\n",
                |_| true,
            ))
            .unwrap();
        let names = |q: &str| {
            index
                .search(q, 3)
                .iter()
                .map(|(n, _)| *n)
                .collect::<Vec<_>>()
        };
        assert_eq!(names("convert images")[0], "convert");
        assert_eq!(names("view an image"), ["feh", "convert"]);
        assert_eq!(names("read json"), ["jq"]);
        // A rare word beats a common one that happens to be a tool's name.
        assert_eq!(names("compress files")[0], "gzip");
        // A tool named in the query comes first.
        assert_eq!(names("feh images")[0], "feh");
        assert!(names("bake a cake").is_empty());
    }

    #[test]
    fn test_file_round_trip() {
        let dir = std::env::temp_dir().join(format!("cyore-device-{}", std::process::id()));
        let file = dir.join("device.txt");
        let mut index = DeviceIndex::load(Some(file.clone()), true);
        assert!(index.is_empty());
        index
            .replace(parse_apropos("tmux (1) - terminal multiplexer\n", |_| true))
            .unwrap();
        let again = DeviceIndex::load(Some(file), true);
        assert_eq!(again.purpose("tmux"), Some("terminal multiplexer"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn test_requests() {
        for step in [
            "learn all the commands on this device",
            "learn every tool installed on my computer",
            "learn everything on this system",
        ] {
            assert!(asks_learn_device(step), "{step}");
        }
        for step in [
            "learn tmux",
            "learn the tmux commands",
            "learn about this computer",
        ] {
            assert!(!asks_learn_device(step), "{step}");
        }
        assert_eq!(
            tool_question("which tool can convert images?").as_deref(),
            Some("convert images")
        );
        assert_eq!(
            tool_question("is there a program to resize photos").as_deref(),
            Some("resize photos")
        );
        assert_eq!(tool_question("which tools can you run"), None);
        assert_eq!(tool_question("which tool"), None);
        assert!(asks_about("what is tmux"));
        assert!(!asks_about("show my tmux sessions"));
    }

    #[test]
    fn test_ordinary_words_are_not_tools() {
        let words = catalog_words();
        for w in ["top", "free", "find", "show", "files"] {
            assert!(words.contains(w), "{w}");
        }
        assert!(!words.contains("tmux"));
        let tool = OfferLearnTool {
            skills: Rc::new(RefCell::new(crate::skills::SkillStore::load(None, false).0)),
            known_words: words,
            enabled: true,
        };
        // `sh` is installed everywhere on Unix, but never learnable; `top` is a catalog word.
        assert!(!tool.claims("show the top processes"));
        assert!(!tool.claims("run sh"));
        assert!(!tool.claims("what is tmux"));
        // A sentence asking to learn is looked at (fix-tablet-session), but it still needs an
        // installed program that is not an ordinary word.
        assert!(learning_request("i want to learn tmux"));
        assert!(learning_request("Teach me jq!"));
        assert!(!learning_request("show my tmux sessions"));
        assert!(!tool.claims("learn about facebook"));
        assert!(!tool.claims("i want to learn sh"));
        assert!(!tool.claims("learn how to find big files"));
    }

    #[test]
    fn test_official_homepage() {
        let root = std::env::temp_dir().join(format!("cyore-homepage-{}", std::process::id()));
        let info = root.join("var/lib/dpkg/info");
        fs::create_dir_all(&info).unwrap();
        fs::write(info.join("tmux.list"), "/.\n/usr\n/usr/bin/tmux\n").unwrap();
        // dpkg's multiarch list name; `:` cannot be in a Windows file name (and dpkg is Linux).
        if cfg!(unix) {
            fs::write(info.join("jq:amd64.list"), "/usr/bin/jq\n").unwrap();
        }
        fs::write(info.join("other.list"), "/usr/bin/other\n").unwrap();
        fs::write(
            root.join("var/lib/dpkg/status"),
            "Package: tmux\nStatus: install ok installed\nHomepage: https://tmux.github.io/\n\n\
             Package: jq\nHomepage: https://jqlang.github.io/jq/\n\n\
             Package: other\nHomepage: https://bad.example/$(x)\n",
        )
        .unwrap();
        let pacman = root.join("var/lib/pacman/local/htop-3.3.0-1");
        fs::create_dir_all(&pacman).unwrap();
        fs::write(pacman.join("files"), "%FILES%\nusr/bin/htop\n").unwrap();
        fs::write(
            pacman.join("desc"),
            "%NAME%\nhtop\n\n%URL%\nhttps://htop.dev/\n",
        )
        .unwrap();
        let url = |tool: &str| official_homepage(tool, &root).map(|h| h.url);
        assert_eq!(url("tmux").as_deref(), Some("https://tmux.github.io/"));
        if cfg!(unix) {
            assert_eq!(url("jq").as_deref(), Some("https://jqlang.github.io/jq/"));
        }
        assert_eq!(url("htop").as_deref(), Some("https://htop.dev/"));
        // A homepage a check would refuse, an unknown program, a path: none.
        assert_eq!(url("other"), None);
        assert_eq!(url("nothing"), None);
        assert_eq!(url("../tmux"), None);
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn test_content_words() {
        assert_eq!(
            content_words("Show my tmux sessions, please!"),
            ["show", "tmux", "session"]
        );
        assert_eq!(content_words("processes and ls"), ["process", "ls"]);
    }

    #[test]
    fn test_package_programs() {
        let root = std::env::temp_dir().join(format!("cyore-pkg-{}", std::process::id()));
        let info = root.join("var/lib/dpkg/info");
        std::fs::create_dir_all(&info).unwrap();
        std::fs::write(
            info.join("ripgrep.list"),
            "/.\n/usr\n/usr/bin\n/usr/bin/rg\n/usr/share/man/man1/rg.1.gz\n",
        )
        .unwrap();
        assert_eq!(package_programs("ripgrep", &root), ["rg"]);
        assert!(package_programs("nothing-here", &root).is_empty());
        assert!(package_programs("../etc", &root).is_empty());
        std::fs::remove_dir_all(&root).unwrap();
    }
}
