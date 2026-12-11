// Saved conversations (add-conversation-context): every finished turn is appended to a file, so
// closing Cyore (or a crash, or a power cut) loses at most the turn in progress, and `/resume` or
// `cyore --continue` can pick the conversation up again.
//
// One conversation is one file of JSON lines under ~/.config/cyore/conversations/, named after
// the second it started (`1765462000.jsonl`): one line per turn, written whole and synced to the
// disk when the turn ends. Reading skips a line that does not parse (a write cut short by a power
// cut), so one damaged turn never loses the others. The newest `KEEP` conversations are kept.
// Nothing here runs a program, and nothing leaves the machine.

use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use crate::memory::{Outcome, Turn};

/// How many conversations are kept (the oldest file goes when a new one starts).
pub const KEEP: usize = 50;

/// The default folder: $XDG_CONFIG_HOME/cyore/conversations or ~/.config/cyore/conversations.
pub fn default_dir() -> Option<PathBuf> {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(config.join("cyore").join("conversations"))
}

/// A saved conversation, as listed by `/resume`.
#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub path: PathBuf,
    /// Seconds since 1970 when it started (from its name).
    pub started: u64,
    pub turns: usize,
    /// Its first request, to recognise it by.
    pub first: String,
}

/// The conversation files and which one new turns go to.
#[derive(Debug)]
pub struct Store {
    dir: PathBuf,
    /// The current conversation's file; `None` until its first turn is saved.
    file: Option<PathBuf>,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// One turn as one JSON line.
fn encode(turn: &Turn) -> String {
    json!({
        "request": turn.request,
        "reply": turn.reply,
        "shown": turn.shown,
        "command": turn.command,
        "slots": turn.slots,
        "outcome": turn.outcome.as_ref().map(|o| o.to_string()),
        "output": turn.output,
    })
    .to_string()
}

/// A turn from one JSON line, or `None` if the line is damaged.
fn decode(line: &str) -> Option<Turn> {
    let v: Value = serde_json::from_str(line).ok()?;
    let text = |key: &str| v.get(key).and_then(Value::as_str).map(str::to_string);
    let slots: BTreeMap<String, String> = v
        .get("slots")
        .and_then(Value::as_object)
        .map(|m| {
            m.iter()
                .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string())))
                .collect()
        })
        .unwrap_or_default();
    Some(Turn {
        request: text("request")?,
        reply: text("reply").unwrap_or_default(),
        shown: text("shown").unwrap_or_default(),
        command: text("command"),
        slots,
        outcome: text("outcome").and_then(|o| Outcome::parse(&o)),
        output: text("output").unwrap_or_default(),
    })
}

/// Every readable turn of a conversation file, oldest first (damaged lines skipped).
pub fn load(path: &Path) -> io::Result<Vec<Turn>> {
    Ok(fs::read_to_string(path)?
        .lines()
        .filter_map(decode)
        .collect())
}

impl Store {
    pub fn new(dir: PathBuf) -> Self {
        Store { dir, file: None }
    }

    /// The current conversation's file, if a turn has been saved.
    pub fn current(&self) -> Option<&Path> {
        self.file.as_deref()
    }

    /// Save a finished turn: appended to the current conversation (started on its first turn),
    /// then synced, so it survives a crash or a power cut.
    pub fn append(&mut self, turn: &Turn) -> io::Result<()> {
        let started_now = self.file.is_none();
        let path = match &self.file {
            Some(path) => path.clone(),
            None => {
                fs::create_dir_all(&self.dir)?;
                // A new name even if two conversations start in the same second.
                let mut started = now();
                while self.dir.join(format!("{started}.jsonl")).exists() {
                    started += 1;
                }
                let path = self.dir.join(format!("{started}.jsonl"));
                self.file = Some(path.clone());
                path
            }
        };
        let mut file = OpenOptions::new().create(true).append(true).open(&path)?;
        file.write_all(format!("{}\n", encode(turn)).as_bytes())?;
        file.sync_data()?;
        // A new conversation now exists: the oldest beyond `KEEP` go.
        if started_now {
            self.prune()?;
        }
        Ok(())
    }

    /// The next turn starts a new conversation (`/clear`).
    pub fn start_new(&mut self) {
        self.file = None;
    }

    /// New turns go on in this saved conversation (`/resume`).
    pub fn continue_in(&mut self, path: &Path) {
        self.file = Some(path.to_path_buf());
    }

    /// The saved conversations, newest first.
    pub fn list(&self) -> Vec<Summary> {
        let Ok(entries) = fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        let mut out: Vec<Summary> = entries
            .filter_map(|e| {
                let path = e.ok()?.path();
                let started = path
                    .file_name()?
                    .to_str()?
                    .strip_suffix(".jsonl")?
                    .parse()
                    .ok()?;
                let turns = load(&path).ok()?;
                let first = turns.first()?.request.clone();
                Some(Summary {
                    path,
                    started,
                    turns: turns.len(),
                    first,
                })
            })
            .collect();
        out.sort_by_key(|c| std::cmp::Reverse(c.started));
        out
    }

    /// Keep the newest `KEEP` conversations (the current one counts).
    fn prune(&self) -> io::Result<()> {
        for old in self.list().iter().skip(KEEP) {
            if Some(old.path.as_path()) != self.current() {
                fs::remove_file(&old.path)?;
            }
        }
        Ok(())
    }
}

/// How long ago `started` was, in words: "just now", "5 min ago", "3 h ago", "2 days ago".
pub fn age(started: u64) -> String {
    let secs = now().saturating_sub(started);
    match secs {
        0..60 => "just now".to_string(),
        60..3600 => format!("{} min ago", secs / 60),
        3600..86_400 => format!("{} h ago", secs / 3600),
        _ => match secs / 86_400 {
            1 => "1 day ago".to_string(),
            days => format!("{days} days ago"),
        },
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("cyore-conv-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    fn turn(request: &str, command: Option<&str>) -> Turn {
        Turn {
            request: request.into(),
            reply: command.map_or("Hello.".into(), |c| format!("<|cmd|>{c}<|/cmd|>")),
            shown: "shown".into(),
            command: command.map(String::from),
            slots: BTreeMap::from([("dir".to_string(), "src".to_string())]),
            outcome: command.map(|_| Outcome::Ran(Some(0))),
            output: "a \"quoted\"\nline".into(),
        }
    }

    #[test]
    fn test_append_load_and_damaged_line() {
        let dir = temp_dir("append");
        let mut store = Store::new(dir.clone());
        assert!(store.list().is_empty());
        let (a, b) = (
            turn("hi", None),
            turn("show files in src", Some("ls -la src")),
        );
        store.append(&a).unwrap();
        store.append(&b).unwrap();
        let path = store.current().unwrap().to_path_buf();
        assert_eq!(load(&path).unwrap(), [a.clone(), b.clone()]);
        // A power cut in the middle of a write: the damaged line is skipped, the rest kept.
        let mut f = OpenOptions::new().append(true).open(&path).unwrap();
        f.write_all(b"{\"request\": \"cut sh").unwrap();
        assert_eq!(load(&path).unwrap(), [a.clone(), b]);
        let list = store.list();
        assert_eq!(list.len(), 1);
        assert_eq!((list[0].turns, list[0].first.as_str()), (2, "hi"));
        // `/clear`: the next turn starts another file; both are listed, newest first.
        store.start_new();
        store.append(&a).unwrap();
        assert_ne!(store.current().unwrap(), path);
        let list = store.list();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].path, store.current().unwrap());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_keeps_the_newest() {
        let dir = temp_dir("keep");
        fs::create_dir_all(&dir).unwrap();
        let line = format!("{}\n", encode(&turn("old", None)));
        for i in 0..KEEP + 3 {
            fs::write(dir.join(format!("{}.jsonl", 1000 + i)), &line).unwrap();
        }
        let mut store = Store::new(dir.clone());
        store.append(&turn("new", None)).unwrap();
        let list = store.list();
        assert_eq!(list.len(), KEEP);
        assert_eq!(list[0].first, "new");
        assert!(!dir.join("1000.jsonl").exists(), "the oldest went");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_age() {
        assert_eq!(age(now()), "just now");
        assert_eq!(age(now() - 300), "5 min ago");
        assert_eq!(age(now() - 7200), "2 h ago");
        assert_eq!(age(now() - 86_400 * 3), "3 days ago");
    }
}
