// The notebook (add-agent-memory): Cyore remembers what it finds, so you can recall it later.
//
// The owner wanted research to persist — look something up today, read it again tomorrow — and
// for it to be resource-friendly. The light answer is *memory, not learning*: the brain is frozen
// in the binary and never changes at runtime. Instead, `remember <title>` saves the last answer
// (a Wikipedia report, a listing, any command's output) to a small Markdown file under
// `~/.config/cyore/notes/`, and `recall <query>` ranks those files by plain keyword overlap and
// shows the matches. No vector database, no embedding model, no new crate: standard library only,
// kilobytes on disk, nothing generated, nothing executed.
//
// It mirrors shortcuts.rs: one store shared by two tools, atomic writes, nothing saved in a dry
// run (but notes still live for the session so `recall` works), and a bound on how much is kept.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::memory::Memory;
use crate::tools::{Decision, Tool, after_prefix};

/// Keep at most this many notes; saving a new one past the limit prunes the oldest. A bound so the
/// notebook never grows without limit on a small machine (a report is a summary of a few KB).
pub const MAX_NOTES: usize = 200;

/// One saved note.
#[derive(Debug, Clone, PartialEq)]
pub struct Note {
    pub title: String,
    /// The day it was saved, `YYYY-MM-DD`.
    pub date: String,
    /// Where the text came from, if known (a Wikipedia URL); empty otherwise.
    pub source: String,
    pub body: String,
    /// The research session it was saved under, if any (add-deeper-research); empty otherwise.
    pub session: String,
    /// The file on disk (none for an in-memory note, e.g. a dry run or tests without a folder).
    pub path: Option<PathBuf>,
    /// When it was saved, for ordering and pruning.
    pub saved_at: SystemTime,
}

pub type SharedNotes = Rc<RefCell<NoteStore>>;

pub struct NoteStore {
    /// Newest last.
    notes: Vec<Note>,
    /// Where notes are saved; `None` keeps them in memory only (tests, no home directory).
    dir: Option<PathBuf>,
    /// False in dry-run mode: notes work for the session but are never written.
    save: bool,
    /// The active research session (add-deeper-research); notes saved while it is set are tagged
    /// with it. `None` once ended or never started.
    current_session: Option<String>,
}

impl NoteStore {
    /// Load every `*.md` note in `dir` (if it exists), oldest first.
    pub fn load(dir: Option<PathBuf>, save: bool) -> Self {
        let mut notes = Vec::new();
        if let Some(dir) = &dir
            && let Ok(entries) = fs::read_dir(dir)
        {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) != Some("md") {
                    continue;
                }
                if let Ok(text) = fs::read_to_string(&path) {
                    let saved_at = entry
                        .metadata()
                        .and_then(|m| m.modified())
                        .unwrap_or(UNIX_EPOCH);
                    notes.push(parse_note(&text, path, saved_at));
                }
            }
        }
        notes.sort_by_key(|a| a.saved_at);
        NoteStore {
            notes,
            dir,
            save,
            current_session: None,
        }
    }

    /// Is a save written to disk? False in a dry run or with no folder.
    pub fn saves(&self) -> bool {
        self.save && self.dir.is_some()
    }

    pub fn is_empty(&self) -> bool {
        self.notes.is_empty()
    }

    /// Every note, newest first.
    pub fn notes(&self) -> impl Iterator<Item = &Note> {
        self.notes.iter().rev()
    }

    /// Save `body` under `title`. A note with the same title is replaced. Writes a file (and
    /// prunes the oldest past `MAX_NOTES`) only when `saves()`; otherwise the note lives for the
    /// session only. Returns an error only if writing the file failed.
    pub fn remember(&mut self, title: &str, body: &str, source: &str) -> Result<(), String> {
        let now = SystemTime::now();
        let note = Note {
            title: title.to_string(),
            date: ymd(now),
            source: source.to_string(),
            body: body.to_string(),
            session: self.current_session.clone().unwrap_or_default(),
            path: None,
            saved_at: now,
        };
        // Replace any note with the same title (delete its old file too).
        if let Some(old) = self.notes.iter().position(|n| n.title == note.title) {
            if let Some(path) = &self.notes[old].path {
                let _ = fs::remove_file(path);
            }
            self.notes.remove(old);
        }
        self.notes.push(note);
        if self.saves() {
            self.persist_last()?;
            self.prune();
        } else {
            // In memory only: still honour the bound.
            while self.notes.len() > MAX_NOTES {
                self.notes.remove(0);
            }
        }
        Ok(())
    }

    /// Other notes ranked by how much their subject overlaps `note`'s (shared meaningful words),
    /// most related first, only those above a small threshold. Powers recall's "related" line and
    /// the graph's edges (add-research-graph).
    pub fn related(&self, note: &Note) -> Vec<&Note> {
        let terms: BTreeSet<String> = content_terms(&format!("{} {}", note.title, note.body));
        if terms.is_empty() {
            return Vec::new();
        }
        let mut scored: Vec<(usize, &Note)> = self
            .notes
            .iter()
            .filter(|n| n.title != note.title)
            .map(|n| (overlap(n, &terms), n))
            .filter(|(s, _)| *s >= RELATED_MIN)
            .collect();
        scored.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.saved_at.cmp(&a.1.saved_at)));
        scored.into_iter().map(|(_, n)| n).collect()
    }

    /// Notes whose text matches `query`, best first; empty if none match.
    pub fn search(&self, query: &str) -> Vec<&Note> {
        let terms: BTreeSet<String> = tokens(query).into_iter().collect();
        if terms.is_empty() {
            return Vec::new();
        }
        let mut scored: Vec<(usize, &Note)> = self
            .notes
            .iter()
            .map(|n| (score(n, &terms), n))
            .filter(|(s, _)| *s > 0)
            .collect();
        // Best score first; ties broken by recency (newest first).
        scored.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.saved_at.cmp(&a.1.saved_at)));
        scored.into_iter().map(|(_, n)| n).collect()
    }

    /// Begin a research session: notes remembered from now on are tagged with `name`
    /// (add-deeper-research). A blank name does nothing.
    pub fn start_session(&mut self, name: &str) {
        let name = name.trim();
        if !name.is_empty() {
            self.current_session = Some(name.to_string());
        }
    }

    /// End the current session (notes remembered afterwards have none).
    pub fn end_session(&mut self) {
        self.current_session = None;
    }

    /// The active session, if any.
    pub fn current_session(&self) -> Option<&str> {
        self.current_session.as_deref()
    }

    /// The notes saved under `session`, newest first.
    pub fn session_notes(&self, session: &str) -> Vec<&Note> {
        self.notes
            .iter()
            .rev()
            .filter(|n| n.session == session)
            .collect()
    }

    /// Every session that has notes, each with how many, most notes first (ties by name).
    pub fn sessions(&self) -> Vec<(String, usize)> {
        let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
        for note in &self.notes {
            if !note.session.is_empty() {
                *counts.entry(note.session.as_str()).or_default() += 1;
            }
        }
        let mut out: Vec<(String, usize)> = counts
            .into_iter()
            .map(|(s, c)| (s.to_string(), c))
            .collect();
        out.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        out
    }

    /// Write the most recently added note to its file. Atomic: temp file then rename.
    fn persist_last(&mut self) -> Result<(), String> {
        let dir = self.dir.clone().expect("saves() checked the folder");
        fs::create_dir_all(&dir).map_err(|e| format!("could not create {}: {e}", dir.display()))?;
        let note = self.notes.last_mut().expect("just pushed a note");
        let path = dir.join(format!("{}.md", slug(&note.title)));
        let text = render_note(note);
        let temp = path.with_extension("md.tmp");
        fs::write(&temp, text)
            .and_then(|_| fs::rename(&temp, &path))
            .map_err(|e| format!("could not save {}: {e}", path.display()))?;
        note.path = Some(path);
        Ok(())
    }

    /// Drop the oldest notes (and their files) past the limit.
    fn prune(&mut self) {
        while self.notes.len() > MAX_NOTES {
            let old = self.notes.remove(0);
            if let Some(path) = old.path {
                let _ = fs::remove_file(path);
            }
        }
    }
}

/// How well a note matches the query terms: a title hit counts triple a body hit.
fn score(note: &Note, terms: &BTreeSet<String>) -> usize {
    let hit = |text: &str| {
        tokens(text)
            .into_iter()
            .filter(|t| terms.contains(t))
            .count()
    };
    hit(&note.title) * 3 + hit(&note.body)
}

/// Lowercase alphanumeric words. The whole of the matching, pure standard library.
fn tokens(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| w.to_ascii_lowercase())
        .collect()
}

/// Two notes are "related" once they share this much meaningful-word weight.
const RELATED_MIN: usize = 2;

/// Very common words that would link almost any two notes, so they are ignored when deciding what
/// is related.
const STOPWORDS: &[&str] = &[
    "the", "and", "for", "are", "was", "were", "with", "that", "this", "from", "has", "have",
    "had", "its", "it", "is", "of", "to", "in", "on", "as", "at", "by", "an", "or", "be", "a",
    "also", "which", "they", "their", "but", "not", "can", "may", "such", "these", "than", "into",
    "when", "who", "about", "other", "some", "more", "most", "one", "two", "first", "known",
    "used", "many",
];

/// The meaningful words of a text for relatedness: lowercase, at least three letters, no stopwords.
fn content_terms(text: &str) -> BTreeSet<String> {
    tokens(text)
        .into_iter()
        .filter(|w| w.len() >= 3 && !STOPWORDS.contains(&w.as_str()))
        .collect()
}

/// How many of `terms` appear in a note (title counts double), for relatedness.
fn overlap(note: &Note, terms: &BTreeSet<String>) -> usize {
    let count = |text: &str| {
        content_terms(text)
            .iter()
            .filter(|t| terms.contains(*t))
            .count()
    };
    count(&note.title) * 2 + count(&note.body)
}

/// A short, file-safe name from a title: lowercase, non-alphanumerics become `-`. Never empty.
fn slug(title: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in title.chars() {
        if c.is_ascii_alphanumeric() {
            out.extend(c.to_lowercase());
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
    }
    let trimmed = out.trim_end_matches('-');
    if trimmed.is_empty() {
        "note".to_string()
    } else {
        trimmed.to_string()
    }
}

/// A snippet of `body` around the first word that matches a term, whitespace collapsed, ~160 chars.
pub fn snippet(note: &Note, query: &str) -> String {
    let terms: BTreeSet<String> = tokens(query).into_iter().collect();
    let collapsed: String = note.body.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.is_empty() {
        return String::new();
    }
    let lower = collapsed.to_ascii_lowercase();
    // The earliest position where any term appears as a run of alphanumerics.
    let start = terms
        .iter()
        .filter_map(|t| lower.find(t.as_str()))
        .min()
        .unwrap_or(0);
    // Back up a little so the match is not glued to the left edge.
    let from = collapsed[..start]
        .char_indices()
        .rev()
        .nth(30)
        .map(|(i, _)| i)
        .unwrap_or(0);
    let mut out: String = collapsed[from..].chars().take(160).collect();
    if from > 0 {
        out.insert(0, '…');
    }
    if collapsed[from..].chars().count() > 160 {
        out.push('…');
    }
    out
}

/// Render a note to its file: a Markdown header then the body.
fn render_note(note: &Note) -> String {
    let mut text = format!("# {}\nsaved: {}\n", note.title, note.date);
    if !note.source.is_empty() {
        text.push_str(&format!("source: {}\n", note.source));
    }
    if !note.session.is_empty() {
        text.push_str(&format!("session: {}\n", note.session));
    }
    text.push('\n');
    text.push_str(note.body.trim_end());
    text.push('\n');
    text
}

/// Parse a note file written by `render_note` (tolerant of hand edits).
fn parse_note(text: &str, path: PathBuf, saved_at: SystemTime) -> Note {
    let mut title = slug_to_title(&path);
    let mut date = ymd(saved_at);
    let mut source = String::new();
    let mut session = String::new();
    let mut lines = text.lines();
    if let Some(first) = lines.next()
        && let Some(t) = first.strip_prefix("# ")
    {
        title = t.trim().to_string();
    }
    // Header lines (`key: value`) up to the first blank line.
    let mut body_lines: Vec<&str> = Vec::new();
    let mut in_body = false;
    for line in lines {
        if in_body {
            body_lines.push(line);
        } else if line.is_empty() {
            in_body = true;
        } else if let Some(v) = line.strip_prefix("saved:") {
            date = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("source:") {
            source = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("session:") {
            session = v.trim().to_string();
        } else {
            // No blank line after the header: treat the rest as body.
            in_body = true;
            body_lines.push(line);
        }
    }
    Note {
        title,
        date,
        source,
        body: body_lines.join("\n").trim().to_string(),
        session,
        path: Some(path),
        saved_at,
    }
}

/// A readable title from a file path, used only if the file has no `# title` line.
fn slug_to_title(path: &std::path::Path) -> String {
    path.file_stem()
        .and_then(|s| s.to_str())
        .map(|s| s.replace('-', " "))
        .unwrap_or_else(|| "note".to_string())
}

/// `YYYY-MM-DD` (UTC) for a time, with no date crate: the civil-date algorithm
/// (Howard Hinnant's `civil_from_days`), which converts a day count to a calendar date.
pub(crate) fn ymd(t: SystemTime) -> String {
    let secs = t
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0) as i64;
    let days = secs.div_euclid(86_400);
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097; // day of era, [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // year of era, [0, 399]
    let mut y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // day of year (Mar 1 start), [0, 365]
    let mp = (5 * doy + 2) / 153; // month, Mar=0 .. Feb=11
    let d = doy - (153 * mp + 2) / 5 + 1; // day of month, [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 }; // calendar month, [1, 12]
    if m <= 2 {
        y += 1;
    }
    format!("{y:04}-{m:02}-{d:02}")
}

const REMEMBER_USAGE: &str = "Usage: \"remember <title>\", e.g. remember rust — saves the last answer to your notebook. \"recall <title>\" finds it again.";

/// `remember <title>`: save the last answer to the notebook.
pub struct RememberTool {
    pub notes: SharedNotes,
}

impl Tool for RememberTool {
    fn name(&self) -> &str {
        "remember"
    }
    fn help(&self) -> &str {
        "remember <title>: save the last answer to your notebook (recall it later)"
    }
    fn claims(&self, step: &str) -> bool {
        after_prefix(step.trim(), "remember").is_some()
    }
    fn decide(&self, step: &str, memory: &Memory) -> Decision {
        let title = after_prefix(step.trim(), "remember")
            .unwrap_or_default()
            .trim();
        if title.is_empty() {
            return Decision::Say(REMEMBER_USAGE.to_string());
        }
        // "remember that the meeting is at 5", or a sentence with no output to save yet: the
        // sentence itself is the note (teach-more), named by its first words.
        let said = title.strip_prefix("that ").map(str::trim);
        let output = memory.last_output().trim();
        let (title, body): (String, String) = match said {
            Some(text) if !text.is_empty() => (first_words(text), text.to_string()),
            _ if output.is_empty() && title.split_whitespace().count() >= 2 => {
                (first_words(title), title.to_string())
            }
            _ if output.is_empty() => {
                return Decision::Say(
                    "There is nothing to remember yet — run a command or research something first, or write the note: remember that the meeting is at 5."
                        .to_string(),
                );
            }
            _ => (title.to_string(), output.to_string()),
        };
        let (title, body) = (title.as_str(), body.as_str());
        let mut store = self.notes.borrow_mut();
        let saves = store.saves();
        // If a research session is active, say which one the note joined (add-deeper-research).
        let in_session = store
            .current_session()
            .map(|s| format!(" (session: {s})"))
            .unwrap_or_default();
        match store.remember(title, body, "") {
            Ok(()) if saves => Decision::Say(format!(
                "Saved to memory: \"{title}\"{in_session}. Try \"recall {title}\" later."
            )),
            Ok(()) => Decision::Say(format!(
                "Noted \"{title}\"{in_session} for this session (dry run — not saved to disk)."
            )),
            Err(e) => Decision::Say(format!("Could not save that note: {e}")),
        }
    }
}

/// A note's title from its text: its first five words.
fn first_words(text: &str) -> String {
    text.split_whitespace()
        .take(5)
        .collect::<Vec<_>>()
        .join(" ")
}

/// `recall <query>`: search the notebook; `recall` alone lists it.
pub struct RecallTool {
    pub notes: SharedNotes,
}

impl Tool for RecallTool {
    fn name(&self) -> &str {
        "recall"
    }
    fn help(&self) -> &str {
        "recall <query>: search your notebook (or \"recall\" to list it)"
    }
    fn claims(&self, step: &str) -> bool {
        after_prefix(step.trim(), "recall").is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        let query = after_prefix(step.trim(), "recall")
            .unwrap_or_default()
            .trim();
        let store = self.notes.borrow();
        if query.is_empty() {
            if store.is_empty() {
                return Decision::Say(
                    "Your notebook is empty. Save an answer with \"remember <title>\".".to_string(),
                );
            }
            let lines: Vec<String> = store
                .notes()
                .map(|n| format!("  {}  ({})", n.title, n.date))
                .collect();
            return Decision::Say(format!("Your notebook:\n{}", lines.join("\n")));
        }
        let hits = store.search(query);
        if hits.is_empty() {
            let msg = if store.is_empty() {
                "Your notebook is empty. Save an answer with \"remember <title>\".".to_string()
            } else {
                format!("No notes match \"{query}\". Try \"recall\" to see them all.")
            };
            return Decision::Say(msg);
        }
        let mut out = String::new();
        for (i, note) in hits.iter().take(5).enumerate() {
            out.push_str(&format!("● {}  ({})\n", note.title, note.date));
            if !note.source.is_empty() {
                out.push_str(&format!("  source: {}\n", note.source));
            }
            let snip = snippet(note, query);
            if !snip.is_empty() {
                out.push_str(&format!("  {snip}\n"));
            }
            // For the best match, point to its related topics (add-research-graph).
            if i == 0 {
                let related: Vec<&str> = store
                    .related(note)
                    .iter()
                    .take(5)
                    .map(|n| n.title.as_str())
                    .collect();
                if !related.is_empty() {
                    out.push_str(&format!("  related: {}\n", related.join(", ")));
                }
            }
        }
        Decision::Say(out.trim_end().to_string())
    }
}

/// `graph [file]`: write the notebook as an interactive HTML graph (add-research-graph).
pub struct GraphTool {
    pub notes: SharedNotes,
}

impl Tool for GraphTool {
    fn name(&self) -> &str {
        "graph"
    }
    fn help(&self) -> &str {
        "graph [file]: write your notebook as an interactive HTML graph to open in a browser"
    }
    fn claims(&self, step: &str) -> bool {
        after_prefix(step.trim(), "graph").is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        let arg = after_prefix(step.trim(), "graph")
            .unwrap_or_default()
            .trim();
        let store = self.notes.borrow();
        if store.is_empty() {
            return Decision::Say(
                "Your notebook is empty — save something with \"remember <title>\" first."
                    .to_string(),
            );
        }
        let nodes: Vec<&Note> = store.notes().collect();
        let index: std::collections::BTreeMap<&str, usize> = nodes
            .iter()
            .enumerate()
            .map(|(i, n)| (n.title.as_str(), i))
            .collect();
        // An edge between related notes, each pair once (j > i).
        let mut edges: Vec<(usize, usize)> = Vec::new();
        for (i, note) in nodes.iter().enumerate() {
            for related in store.related(note) {
                if let Some(&j) = index.get(related.title.as_str())
                    && j > i
                {
                    edges.push((i, j));
                }
            }
        }
        let content = crate::graph::html(&nodes, &edges);
        let name = if arg.is_empty() {
            "cyore-research.html".to_string()
        } else {
            arg.to_string()
        };
        Decision::WriteFile {
            name,
            content,
            summary: format!("{} note(s), {} link(s)", nodes.len(), edges.len()),
        }
    }
}

const SESSION_USAGE: &str = "Usage: \"session start <name>\" to begin a research session (notes you remember join it), \"session end\" to finish, \"session\" to see it.";

/// `session [start <name>|end]`: group a line of research (add-deeper-research). With no argument,
/// it shows the current session and its findings, or lists every session when none is active.
pub struct SessionTool {
    pub notes: SharedNotes,
}

impl Tool for SessionTool {
    fn name(&self) -> &str {
        "session"
    }
    fn help(&self) -> &str {
        "session start <name> / session end / session: group what you remember into a research session"
    }
    fn claims(&self, step: &str) -> bool {
        after_prefix(step.trim(), "session").is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        let arg = after_prefix(step.trim(), "session")
            .unwrap_or_default()
            .trim()
            .to_string();
        let lower = arg.to_ascii_lowercase();
        // "session start <name>" / "session <name>": begin.
        if let Some(name) = after_prefix(&arg, "start").or_else(|| {
            // Bare "session <name>" (not "end") also starts it.
            (!arg.is_empty() && lower != "end" && lower != "stop" && lower != "list")
                .then_some(arg.as_str())
        }) {
            let name = name.trim();
            if name.is_empty() {
                return Decision::Say(SESSION_USAGE.to_string());
            }
            self.notes.borrow_mut().start_session(name);
            return Decision::Say(format!(
                "Research session \"{name}\" started. What you \"remember\" now joins it; \"session end\" when done."
            ));
        }
        // "session end" / "session stop": finish.
        if lower == "end" || lower == "stop" {
            let mut store = self.notes.borrow_mut();
            return match store.current_session().map(str::to_string) {
                Some(name) => {
                    store.end_session();
                    Decision::Say(format!("Research session \"{name}\" ended."))
                }
                None => Decision::Say("No research session is active.".to_string()),
            };
        }
        // "session": show the current one and its findings, or list all sessions.
        let store = self.notes.borrow();
        if let Some(name) = store.current_session() {
            let notes = store.session_notes(name);
            if notes.is_empty() {
                return Decision::Say(format!(
                    "Research session \"{name}\" is active — nothing remembered yet. Save with \"remember <title>\"."
                ));
            }
            let lines: Vec<String> = notes
                .iter()
                .map(|n| format!("  {}  ({})", n.title, n.date))
                .collect();
            return Decision::Say(format!(
                "Research session \"{name}\" — {} note(s):\n{}",
                notes.len(),
                lines.join("\n")
            ));
        }
        let sessions = store.sessions();
        if sessions.is_empty() {
            return Decision::Say(
                "No research session is active and none has notes. Start one with \"session start <name>\"."
                    .to_string(),
            );
        }
        let lines: Vec<String> = sessions
            .iter()
            .map(|(name, count)| format!("  {name}  ({count} note(s))"))
            .collect();
        Decision::Say(format!(
            "No session is active. Past sessions:\n{}\nStart one with \"session start <name>\".",
            lines.join("\n")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "cyore-notes-{tag}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn test_remember_saves_and_reloads() {
        let dir = temp_dir("roundtrip");
        {
            let mut store = NoteStore::load(Some(dir.clone()), true);
            store
                .remember("rust", "Rust is a systems programming language.", "")
                .unwrap();
            assert!(store.saves());
        }
        // A fresh store reads it back from disk.
        let store = NoteStore::load(Some(dir.clone()), true);
        let hits = store.search("rust language");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].title, "rust");
        assert!(hits[0].body.contains("systems programming"));
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_same_title_replaces() {
        let dir = temp_dir("replace");
        let mut store = NoteStore::load(Some(dir.clone()), true);
        store.remember("note", "first version", "").unwrap();
        store.remember("note", "second version", "").unwrap();
        assert_eq!(store.notes().count(), 1);
        assert!(store.search("second")[0].body.contains("second version"));
        assert!(store.search("first").is_empty());
        // Only one file on disk.
        let files = fs::read_dir(&dir).unwrap().count();
        assert_eq!(files, 1);
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_search_ranks_title_above_body() {
        let dir = temp_dir("rank");
        let mut store = NoteStore::load(Some(dir.clone()), true);
        store
            .remember("linux", "an operating system kernel", "")
            .unwrap();
        store
            .remember("history", "linux appears here only in the body", "")
            .unwrap();
        let hits = store.search("linux");
        assert_eq!(hits[0].title, "linux", "title match should rank first");
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_related_finds_shared_subject() {
        let dir = temp_dir("related");
        let mut store = NoteStore::load(Some(dir.clone()), true);
        store
            .remember(
                "rust",
                "Rust is a programming language with cargo and ownership",
                "",
            )
            .unwrap();
        store
            .remember(
                "cargo",
                "Cargo builds Rust programming projects and packages",
                "",
            )
            .unwrap();
        store
            .remember(
                "cooking",
                "pasta needs boiling water and salt and olive oil",
                "",
            )
            .unwrap();
        let rust = store.notes().find(|n| n.title == "rust").unwrap().clone();
        let related: Vec<&str> = store
            .related(&rust)
            .iter()
            .map(|n| n.title.as_str())
            .collect();
        assert_eq!(
            related,
            ["cargo"],
            "cargo shares the subject, cooking does not"
        );
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_session_tags_notes_and_persists() {
        let dir = temp_dir("session");
        {
            let mut store = NoteStore::load(Some(dir.clone()), true);
            store.start_session("kernels");
            store.remember("linux", "the kernel", "").unwrap();
            store.remember("bsd", "another kernel", "").unwrap();
            store.end_session();
            store.remember("cooking", "a recipe", "").unwrap();
            // Two notes under the session, one under none.
            assert_eq!(store.session_notes("kernels").len(), 2);
            assert_eq!(store.sessions(), [("kernels".to_string(), 2)]);
            assert!(store.current_session().is_none());
        }
        // The session tag survives a reload from disk.
        let store = NoteStore::load(Some(dir.clone()), true);
        let linux = store.notes().find(|n| n.title == "linux").unwrap();
        assert_eq!(linux.session, "kernels");
        let cooking = store.notes().find(|n| n.title == "cooking").unwrap();
        assert_eq!(cooking.session, "");
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_session_tool_start_show_end() {
        let notes = Rc::new(RefCell::new(NoteStore::load(None, false)));
        let tool = SessionTool {
            notes: notes.clone(),
        };
        let remember = RememberTool {
            notes: notes.clone(),
        };
        let mut memory = Memory::default();
        memory.set_last_output("something to save".to_string(), std::path::Path::new("."));
        // No session yet.
        match tool.decide("session", &memory) {
            Decision::Say(s) => assert!(s.contains("No research session is active"), "{s}"),
            _ => panic!("expected Say"),
        }
        // Start one, remember under it.
        let _ = tool.decide("session start kernels", &memory);
        assert_eq!(notes.borrow().current_session(), Some("kernels"));
        match remember.decide("remember linux", &memory) {
            Decision::Say(s) => assert!(s.contains("session: kernels"), "{s}"),
            _ => panic!("expected Say"),
        }
        // "session" now shows the session and its note.
        match tool.decide("session", &memory) {
            Decision::Say(s) => {
                assert!(s.contains("kernels") && s.contains("linux"), "{s}")
            }
            _ => panic!("expected Say"),
        }
        // End it; a later note has no session.
        let _ = tool.decide("session end", &memory);
        assert!(notes.borrow().current_session().is_none());
        match tool.decide("session", &memory) {
            Decision::Say(s) => assert!(s.contains("kernels") && s.contains("note(s)"), "{s}"),
            _ => panic!("expected Say"),
        }
    }

    #[test]
    fn test_dry_run_keeps_in_memory_but_writes_nothing() {
        let dir = temp_dir("dryrun");
        let mut store = NoteStore::load(Some(dir.clone()), false);
        store.remember("rust", "a language", "").unwrap();
        // Works this session…
        assert_eq!(store.search("rust").len(), 1);
        // …but nothing was written.
        assert!(!dir.exists() || fs::read_dir(&dir).unwrap().count() == 0);
    }

    #[test]
    fn test_prune_keeps_newest() {
        let dir = temp_dir("prune");
        let mut store = NoteStore::load(Some(dir.clone()), true);
        for i in 0..(MAX_NOTES + 5) {
            store.remember(&format!("note{i}"), "body", "").unwrap();
        }
        assert_eq!(store.notes().count(), MAX_NOTES);
        // The oldest were dropped, the newest kept.
        assert!(store.search(&format!("note{}", MAX_NOTES + 4)).len() == 1);
        assert!(store.search("note0").is_empty());
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_remember_tool_needs_something_to_save() {
        let notes = Rc::new(RefCell::new(NoteStore::load(None, false)));
        let tool = RememberTool {
            notes: notes.clone(),
        };
        let memory = Memory::default();
        match tool.decide("remember rust", &memory) {
            Decision::Say(s) => assert!(s.contains("nothing to remember"), "{s}"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn test_recall_tool_lists_and_searches() {
        let dir = temp_dir("tool");
        let notes = Rc::new(RefCell::new(NoteStore::load(Some(dir.clone()), true)));
        notes
            .borrow_mut()
            .remember(
                "rust",
                "a systems language",
                "https://en.wikipedia.org/wiki/Rust",
            )
            .unwrap();
        let recall = RecallTool {
            notes: notes.clone(),
        };
        let memory = Memory::default();
        match recall.decide("recall rust", &memory) {
            Decision::Say(s) => {
                assert!(s.contains("rust"), "{s}");
                assert!(s.contains("source:"), "{s}");
            }
            other => panic!("{other:?}"),
        }
        match recall.decide("recall", &memory) {
            Decision::Say(s) => assert!(s.contains("Your notebook:"), "{s}"),
            other => panic!("{other:?}"),
        }
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_ymd_known_date() {
        // 2021-01-01 00:00:00 UTC = 1609459200.
        let t = UNIX_EPOCH + std::time::Duration::from_secs(1_609_459_200);
        assert_eq!(ymd(t), "2021-01-01");
    }
}
