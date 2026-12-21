// Findings with evidence (add-findings): Cyore keeps its receipts.
//
// A note (notes.rs) is free text; a *finding* is a short claim bound to the command that proves
// it. After a command runs, `finding <description>` saves the description together with the exact
// command, how it ended, the folder it ran in, and the output it printed. Later `findings` lists
// them and `findings <n>` shows one with the evidence that justifies it. This is the one idea at
// the heart of ARTEX's autonomous pentester, shrunk to Cyore's one-machine, human-in-the-loop
// shape: memory, not learning and not autonomy. Standard library only, one small Markdown file per
// finding under `~/.config/cyore/findings/`, nothing executed and nothing sent anywhere.
//
// It mirrors notes.rs on purpose: one store shared by two tools, atomic writes, nothing saved in a
// dry run (but findings still live for the session), and a bound on how many are kept. The
// difference is the evidence: a finding carries the command and its captured output, and a status
// that a later retest loop can move without touching this file's format.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::memory::{Memory, Outcome};
use crate::notes::ymd;
use crate::tools::{Decision, Tool, after_prefix};

/// Keep at most this many findings; saving past the limit prunes the oldest. A bound so the store
/// never grows without limit on a small machine.
pub const MAX_FINDINGS: usize = 500;

/// How much captured output one finding keeps as its evidence. Enough to prove a claim (a response
/// body, a listing) without letting one finding fill the disk.
pub const MAX_EVIDENCE: usize = 16 * 1024;

/// Where a finding stands. It opens as `Open`; a later retest loop (a separate change) moves it,
/// so the states a retest can reach exist here from the start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// Saved, not retested.
    Open,
    /// A retest reproduced it.
    Reproducible,
    /// A retest showed it no longer happens.
    Fixed,
    /// A retest could not tell.
    CannotConfirm,
}

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Status::Open => "open",
            Status::Reproducible => "reproducible",
            Status::Fixed => "fixed",
            Status::CannotConfirm => "cannot confirm",
        }
    }

    /// The status from the label saved in a file (unknown labels read as `Open`).
    fn parse(text: &str) -> Status {
        match text.trim() {
            "reproducible" => Status::Reproducible,
            "fixed" => Status::Fixed,
            "cannot confirm" => Status::CannotConfirm,
            _ => Status::Open,
        }
    }
}

/// One saved finding: a claim and the evidence that proves it.
#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    /// 1-based, stable for the session; what `findings <n>` names.
    pub id: usize,
    /// The claim, as the user typed it.
    pub description: String,
    pub status: Status,
    /// The day it was saved, `YYYY-MM-DD`.
    pub date: String,
    /// The command that produced the evidence.
    pub command: String,
    /// How that command ended ("ok", "exit status 1", "timed out", …).
    pub outcome: String,
    /// The folder it ran in (empty if unknown).
    pub cwd: String,
    /// What it printed, capped at `MAX_EVIDENCE`.
    pub evidence: String,
    /// The file on disk (none for an in-memory finding: a dry run, or tests without a folder).
    pub path: Option<PathBuf>,
    /// When it was saved, for ordering and pruning.
    pub saved_at: SystemTime,
}

pub type SharedFindings = Rc<RefCell<FindingStore>>;

pub struct FindingStore {
    /// Newest last.
    findings: Vec<Finding>,
    /// Where findings are saved; `None` keeps them in memory only (tests, no home directory).
    dir: Option<PathBuf>,
    /// False in dry-run mode: findings work for the session but are never written.
    save: bool,
}

impl FindingStore {
    /// Load every `*.md` finding in `dir` (if it exists), oldest first.
    pub fn load(dir: Option<PathBuf>, save: bool) -> Self {
        let mut findings = Vec::new();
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
                    findings.push(parse_finding(&text, path, saved_at));
                }
            }
        }
        findings.sort_by_key(|f| f.saved_at);
        let mut store = FindingStore {
            findings,
            dir,
            save,
        };
        store.renumber();
        store
    }

    /// Is a save written to disk? False in a dry run or with no folder.
    pub fn saves(&self) -> bool {
        self.save && self.dir.is_some()
    }

    pub fn is_empty(&self) -> bool {
        self.findings.is_empty()
    }

    pub fn len(&self) -> usize {
        self.findings.len()
    }

    /// The findings, oldest first.
    pub fn findings(&self) -> impl Iterator<Item = &Finding> {
        self.findings.iter()
    }

    /// The finding with this id, if any.
    pub fn get(&self, id: usize) -> Option<&Finding> {
        self.findings.iter().find(|f| f.id == id)
    }

    /// Give every finding its 1-based id in order (after loading, saving or removing).
    fn renumber(&mut self) {
        for (i, f) in self.findings.iter_mut().enumerate() {
            f.id = i + 1;
        }
    }

    /// Save a finding and return its id. The evidence is capped here. On disk nothing is
    /// overwritten: each finding gets its own numbered file.
    pub fn record(
        &mut self,
        description: &str,
        command: &str,
        outcome: &str,
        cwd: &str,
        evidence: &str,
    ) -> std::io::Result<usize> {
        let mut capped = evidence.to_string();
        if capped.len() > MAX_EVIDENCE {
            // Cut on a char boundary, not mid-byte.
            let mut end = MAX_EVIDENCE;
            while !capped.is_char_boundary(end) {
                end -= 1;
            }
            capped.truncate(end);
            capped.push_str("\n… (evidence truncated)");
        }
        let saved_at = SystemTime::now();
        let mut finding = Finding {
            id: self.findings.len() + 1,
            description: description.to_string(),
            status: Status::Open,
            date: ymd(saved_at),
            command: command.to_string(),
            outcome: outcome.to_string(),
            cwd: cwd.to_string(),
            evidence: capped,
            path: None,
            saved_at,
        };
        if self.saves()
            && let Some(dir) = &self.dir
        {
            fs::create_dir_all(dir)?;
            let path = unique_path(dir, &finding.description);
            write_atomic(&path, &render(&finding))?;
            finding.path = Some(path);
        }
        self.findings.push(finding);
        self.prune();
        self.renumber();
        Ok(self.findings.last().map(|f| f.id).unwrap_or(0))
    }

    /// Change a finding's status (the retest loop; a separate change). Rewrites its file if saved.
    pub fn set_status(&mut self, id: usize, status: Status) -> std::io::Result<bool> {
        let Some(finding) = self.findings.iter_mut().find(|f| f.id == id) else {
            return Ok(false);
        };
        finding.status = status;
        if self.save
            && let Some(path) = finding.path.clone()
        {
            let rendered = render(finding);
            write_atomic(&path, &rendered)?;
        }
        Ok(true)
    }

    /// Remove the finding with this id (and its file). Returns its description, if it existed.
    pub fn forget(&mut self, id: usize) -> Option<String> {
        let pos = self.findings.iter().position(|f| f.id == id)?;
        let finding = self.findings.remove(pos);
        if let Some(path) = &finding.path {
            let _ = fs::remove_file(path);
        }
        self.renumber();
        Some(finding.description)
    }

    /// Drop the oldest findings past the limit (and their files).
    fn prune(&mut self) {
        while self.findings.len() > MAX_FINDINGS {
            let finding = self.findings.remove(0);
            if let Some(path) = &finding.path {
                let _ = fs::remove_file(path);
            }
        }
    }
}

/// `arg` as a subcommand `word` followed by the rest ("forget 1" with word "forget" → "1"), if it
/// starts with that whole word. `None` otherwise (so `findings resolve 1` is not read as a number).
fn subcommand<'a>(arg: &'a str, word: &str) -> Option<&'a str> {
    let rest = arg.strip_prefix(word)?;
    (rest.is_empty() || rest.starts_with(char::is_whitespace)).then(|| rest.trim())
}

/// The status a retest reaches by comparing the new output to the saved evidence. The command must
/// have run: the caller handles a declined retest (status unchanged) before calling this.
///
/// Cyore keeps itself honest here. The same output is something it can see, so it says
/// `reproducible`. Different output it cannot interpret — maybe fixed, maybe just changed — so it
/// says `cannot confirm` and leaves judging a fix to the user (`findings resolve`).
pub fn verdict(evidence: &str, new_output: &str) -> Status {
    if evidence.trim() == new_output.trim() {
        Status::Reproducible
    } else {
        Status::CannotConfirm
    }
}

/// A short one-line summary of a finding for a list: id, status, description, command.
pub fn summary_line(finding: &Finding) -> String {
    let command = if finding.command.is_empty() {
        String::new()
    } else {
        format!("  ·  {}", finding.command)
    };
    format!(
        "  {}. [{}] {}{command}",
        finding.id,
        finding.status.label(),
        finding.description,
    )
}

/// A finding shown in full: the claim, then the evidence that proves it.
pub fn detail(finding: &Finding) -> String {
    let mut out = format!(
        "Finding {}: {}\n  status: {}   saved: {}\n",
        finding.id,
        finding.description,
        finding.status.label(),
        finding.date,
    );
    if !finding.command.is_empty() {
        out.push_str(&format!("  command: {}\n", finding.command));
        let outcome = if finding.outcome.is_empty() {
            "unknown"
        } else {
            &finding.outcome
        };
        out.push_str(&format!("  outcome: {outcome}"));
        if !finding.cwd.is_empty() {
            out.push_str(&format!("   in: {}", finding.cwd));
        }
        out.push('\n');
    }
    if finding.evidence.trim().is_empty() {
        out.push_str("  evidence: (the command printed nothing)");
    } else {
        out.push_str("  evidence:\n");
        for line in finding.evidence.lines() {
            out.push_str("    ");
            out.push_str(line);
            out.push('\n');
        }
        // Drop the trailing newline the loop added.
        out.pop();
    }
    out
}

/// The Markdown a finding is saved as. Round-trips through `parse_finding`.
fn render(finding: &Finding) -> String {
    format!(
        "# {description}\n\n\
         - status: {status}\n\
         - date: {date}\n\
         - command: {command}\n\
         - outcome: {outcome}\n\
         - cwd: {cwd}\n\n\
         ## Evidence\n\n\
         ```\n{evidence}\n```\n",
        description = finding.description,
        status = finding.status.label(),
        date = finding.date,
        command = finding.command,
        outcome = finding.outcome,
        cwd = finding.cwd,
        evidence = finding.evidence,
    )
}

/// Read a finding back from its Markdown. Tolerant: a missing field is empty, not an error.
fn parse_finding(text: &str, path: PathBuf, saved_at: SystemTime) -> Finding {
    let mut description = String::new();
    let mut status = Status::Open;
    let mut date = String::new();
    let mut command = String::new();
    let mut outcome = String::new();
    let mut cwd = String::new();
    let mut evidence = String::new();
    let mut in_evidence = false;
    let mut in_fence = false;
    for line in text.lines() {
        if in_evidence {
            if line.trim_start().starts_with("```") {
                // The opening fence turns capture on; the closing fence ends it.
                if in_fence {
                    break;
                }
                in_fence = true;
                continue;
            }
            if in_fence {
                if !evidence.is_empty() {
                    evidence.push('\n');
                }
                evidence.push_str(line);
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("# ") {
            description = rest.trim().to_string();
        } else if let Some(rest) = line.strip_prefix("- status:") {
            status = Status::parse(rest);
        } else if let Some(rest) = line.strip_prefix("- date:") {
            date = rest.trim().to_string();
        } else if let Some(rest) = line.strip_prefix("- command:") {
            command = rest.trim().to_string();
        } else if let Some(rest) = line.strip_prefix("- outcome:") {
            outcome = rest.trim().to_string();
        } else if let Some(rest) = line.strip_prefix("- cwd:") {
            cwd = rest.trim().to_string();
        } else if line.trim_start().starts_with("## Evidence") {
            in_evidence = true;
        }
    }
    Finding {
        id: 0,
        description,
        status,
        date,
        command,
        outcome,
        cwd,
        evidence,
        path: Some(path),
        saved_at,
    }
}

/// A fresh `finding-<slug>.md` path in `dir` that no file uses (a number is added on a clash), so
/// two findings with the same words never overwrite each other.
fn unique_path(dir: &Path, description: &str) -> PathBuf {
    let slug = slug(description);
    let mut path = dir.join(format!("finding-{slug}.md"));
    let mut n = 2;
    while path.exists() {
        path = dir.join(format!("finding-{slug}-{n}.md"));
        n += 1;
    }
    path
}

/// A file-name-safe slug from a description: lowercase words joined by `-`, at most a few.
fn slug(description: &str) -> String {
    let slug: String = description
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                ' '
            }
        })
        .collect();
    let joined = slug
        .split_whitespace()
        .take(6)
        .collect::<Vec<_>>()
        .join("-");
    if joined.is_empty() {
        "finding".to_string()
    } else {
        joined
    }
}

/// Write `contents` to `path` atomically: a temporary file in the same folder, then a rename, so a
/// reader never sees a half-written finding.
fn write_atomic(path: &Path, contents: &str) -> std::io::Result<()> {
    let tmp = path.with_extension("md.tmp");
    fs::write(&tmp, contents)?;
    fs::rename(&tmp, path)
}

// ------------------------------------------------------------------------------------------------
// Tools: `finding` saves one, `findings` lists and shows them.

/// `finding <description>`: save the last command and its output as the evidence for a claim.
pub struct FindingTool {
    pub findings: SharedFindings,
}

/// Said when there is a description but no command has run to prove it.
const NO_EVIDENCE: &str =
    "There is nothing to prove that yet — run a command first, then: finding <what you found>.";

const FINDING_USAGE: &str =
    "finding <what you found>: save it with the last command and its output as evidence.";

impl Tool for FindingTool {
    fn name(&self) -> &str {
        "finding"
    }
    fn help(&self) -> &str {
        "finding <what you found>: save it with the last command and its output as evidence"
    }
    fn claims(&self, step: &str) -> bool {
        after_prefix(step.trim(), "finding").is_some()
    }
    fn decide(&self, step: &str, memory: &Memory) -> Decision {
        let description = after_prefix(step.trim(), "finding")
            .unwrap_or_default()
            .trim();
        if description.is_empty() {
            return Decision::Say(FINDING_USAGE.to_string());
        }
        // A finding must be bound to evidence: the last command that ran. With none, there is
        // nothing to prove the claim, so (unlike `remember`, which can save a bare note) Cyore
        // saves nothing and says so.
        let Some(entry) = memory.last() else {
            return Decision::Say(NO_EVIDENCE.to_string());
        };
        // Evidence has to come from a command that actually ran. One the user declined, or that
        // never started, produced nothing to prove the claim, so it is treated as no evidence
        // (the same message as having run nothing at all).
        if matches!(entry.outcome, Outcome::Declined | Outcome::FailedToStart) {
            return Decision::Say(NO_EVIDENCE.to_string());
        }
        let outcome = entry.outcome.to_string();
        let cwd = memory
            .last_cwd()
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        let evidence = memory.last_output();
        // The command as it actually ran, slots filled in and quoted values shown with quotes
        // ("which {program}" with program=python becomes "which python"): what the user saw, and
        // what `retest` re-runs. Storing the bare template would lose the values.
        let command =
            crate::quoting::display(&crate::shortcuts::fill(&entry.command, &entry.slots));
        let mut store = self.findings.borrow_mut();
        let saves = store.saves();
        match store.record(description, &command, &outcome, &cwd, evidence) {
            Ok(id) if saves => Decision::Say(format!(
                "Finding {id} saved with its evidence ({command}). See it later with \"findings {id}\"."
            )),
            Ok(id) => Decision::Say(format!(
                "Finding {id} noted for this session (dry run — not saved to disk)."
            )),
            Err(e) => Decision::Say(format!("Could not save that finding: {e}")),
        }
    }
}

/// `findings`: list them; `findings <n>`: show one; `findings forget <n>`: remove one.
pub struct FindingsTool {
    pub findings: SharedFindings,
}

impl Tool for FindingsTool {
    fn name(&self) -> &str {
        "findings"
    }
    fn help(&self) -> &str {
        "findings: list them; findings <n>: show one; findings forget/resolve/reopen <n>; retest <n>"
    }
    fn claims(&self, step: &str) -> bool {
        after_prefix(step.trim(), "findings").is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        let arg = after_prefix(step.trim(), "findings")
            .unwrap_or_default()
            .trim();
        let store = self.findings.borrow();
        // `findings forget <n>`.
        if let Some(rest) = subcommand(arg, "forget") {
            drop(store);
            return match rest.parse::<usize>() {
                Ok(n) => {
                    let mut store = self.findings.borrow_mut();
                    match store.forget(n) {
                        Some(desc) => Decision::Say(format!("Forgot finding: \"{desc}\".")),
                        None => Decision::Say(format!("There is no finding {n}.")),
                    }
                }
                Err(_) => Decision::Say("Which finding? Try \"findings forget 1\".".to_string()),
            };
        }
        // `findings resolve <n>` / `findings reopen <n>`: the user has the last word on a fix.
        // Cyore never sets `fixed` itself (a retest can only say reproducible or cannot confirm).
        for (word, status, verb) in [
            ("resolve", Status::Fixed, "resolved"),
            ("reopen", Status::Open, "reopened"),
        ] {
            if let Some(rest) = subcommand(arg, word) {
                drop(store);
                return match rest.parse::<usize>() {
                    Ok(n) => {
                        let mut store = self.findings.borrow_mut();
                        match store.set_status(n, status) {
                            Ok(true) => {
                                Decision::Say(format!("Finding {n} {verb} ({}).", status.label()))
                            }
                            Ok(false) => Decision::Say(format!("There is no finding {n}.")),
                            Err(e) => Decision::Say(format!("Could not update finding {n}: {e}")),
                        }
                    }
                    Err(_) => Decision::Say(format!("Which finding? Try \"findings {word} 1\".")),
                };
            }
        }
        // `findings <n>`: show one in full.
        if !arg.is_empty() {
            return match arg.parse::<usize>() {
                Ok(n) => match store.get(n) {
                    Some(finding) => Decision::Say(detail(finding)),
                    None => Decision::Say(format!(
                        "There is no finding {n}. Type \"findings\" to list them."
                    )),
                },
                Err(_) => Decision::Say(
                    "To read a finding, give its number: \"findings 1\". \"findings\" lists them."
                        .to_string(),
                ),
            };
        }
        // `findings`: list them, newest last.
        if store.is_empty() {
            return Decision::Say(
                "No findings yet. After a command, save one with: finding <what you found>."
                    .to_string(),
            );
        }
        let mut lines = vec![format!("Findings ({}):", store.len())];
        lines.extend(store.findings().map(summary_line));
        lines.push("Read one with \"findings <n>\".".to_string());
        Decision::Say(lines.join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::{Entry, Memory, Outcome};
    use std::collections::BTreeMap;

    fn store() -> SharedFindings {
        Rc::new(RefCell::new(FindingStore::load(None, true)))
    }

    /// A memory with one command that ran and printed `output`.
    fn memory_with(command: &str, output: &str) -> Memory {
        let mut memory = Memory::default();
        memory.remember(Entry {
            command: command.to_string(),
            slots: BTreeMap::new(),
            outcome: Outcome::Ran(Some(0)),
        });
        memory.set_last_output(output.to_string(), Path::new("/tmp/work"));
        memory
    }

    #[test]
    fn saving_binds_the_last_command_and_output() {
        let findings = store();
        let tool = FindingTool {
            findings: findings.clone(),
        };
        let memory = memory_with(
            "curl -sS http://t/login",
            "HTTP/1.1 200 OK\nno rate limit header",
        );
        let out = match tool.decide("finding login has no rate limit", &memory) {
            Decision::Say(s) => s,
            other => panic!("{other:?}"),
        };
        assert!(out.contains("Finding 1"), "{out}");
        let store = findings.borrow();
        let f = store.get(1).expect("saved");
        assert_eq!(f.description, "login has no rate limit");
        assert_eq!(f.command, "curl -sS http://t/login");
        assert_eq!(f.outcome, "ok");
        assert_eq!(f.cwd, "/tmp/work");
        assert!(f.evidence.contains("no rate limit header"));
        assert_eq!(f.status, Status::Open);
    }

    #[test]
    fn nothing_to_bind_saves_nothing() {
        let findings = store();
        let tool = FindingTool {
            findings: findings.clone(),
        };
        // No command has run.
        let out = match tool.decide("finding something", &Memory::default()) {
            Decision::Say(s) => s,
            other => panic!("{other:?}"),
        };
        assert!(out.contains("nothing to prove"), "{out}");
        assert!(findings.borrow().is_empty());
    }

    #[test]
    fn a_declined_command_is_not_evidence() {
        let findings = store();
        let tool = FindingTool {
            findings: findings.clone(),
        };
        let mut memory = Memory::default();
        memory.remember(Entry {
            command: "rm -rf /".to_string(),
            slots: BTreeMap::new(),
            outcome: Outcome::Declined,
        });
        let out = match tool.decide("finding it would delete everything", &memory) {
            Decision::Say(s) => s,
            other => panic!("{other:?}"),
        };
        assert!(out.contains("nothing to prove"), "{out}");
        assert!(findings.borrow().is_empty());
    }

    #[test]
    fn empty_description_shows_usage() {
        let tool = FindingTool { findings: store() };
        let out = match tool.decide("finding", &Memory::default()) {
            Decision::Say(s) => s,
            other => panic!("{other:?}"),
        };
        assert!(out.contains("what you found"), "{out}");
    }

    #[test]
    fn list_show_and_forget() {
        let findings = store();
        findings
            .borrow_mut()
            .record("a", "ls", "ok", "/tmp", "one two")
            .unwrap();
        findings
            .borrow_mut()
            .record("b", "df -h", "ok", "/tmp", "disk full")
            .unwrap();
        let tool = FindingsTool {
            findings: findings.clone(),
        };
        // List.
        let list = match tool.decide("findings", &Memory::default()) {
            Decision::Say(s) => s,
            other => panic!("{other:?}"),
        };
        assert!(list.contains("1. [open] a"), "{list}");
        assert!(list.contains("2. [open] b"), "{list}");
        // Show one, with its evidence.
        let one = match tool.decide("findings 2", &Memory::default()) {
            Decision::Say(s) => s,
            other => panic!("{other:?}"),
        };
        assert!(one.contains("command: df -h"), "{one}");
        assert!(one.contains("disk full"), "{one}");
        // Forget renumbers the rest.
        let gone = match tool.decide("findings forget 1", &Memory::default()) {
            Decision::Say(s) => s,
            other => panic!("{other:?}"),
        };
        assert!(gone.contains("Forgot finding"), "{gone}");
        let store = findings.borrow();
        assert_eq!(store.len(), 1);
        assert_eq!(store.get(1).unwrap().description, "b");
    }

    #[test]
    fn findings_claims_do_not_overlap_with_finding() {
        // The singular verb must not claim the plural, and vice versa.
        let finding = FindingTool { findings: store() };
        let findings = FindingsTool { findings: store() };
        assert!(finding.claims("finding x"));
        assert!(!finding.claims("findings"));
        assert!(!finding.claims("findings 1"));
        assert!(findings.claims("findings"));
        assert!(findings.claims("findings 1"));
        assert!(!findings.claims("finding x"));
    }

    #[test]
    fn resolve_and_reopen_set_the_status() {
        let findings = store();
        findings
            .borrow_mut()
            .record("c", "ls", "ok", "/tmp", "out")
            .unwrap();
        let tool = FindingsTool {
            findings: findings.clone(),
        };
        let out = match tool.decide("findings resolve 1", &Memory::default()) {
            Decision::Say(s) => s,
            other => panic!("{other:?}"),
        };
        assert!(out.contains("resolved"), "{out}");
        assert_eq!(findings.borrow().get(1).unwrap().status, Status::Fixed);
        tool.decide("findings reopen 1", &Memory::default());
        assert_eq!(findings.borrow().get(1).unwrap().status, Status::Open);
        // A missing finding is reported, not silently ignored.
        let gone = match tool.decide("findings resolve 9", &Memory::default()) {
            Decision::Say(s) => s,
            other => panic!("{other:?}"),
        };
        assert!(gone.contains("no finding 9"), "{gone}");
    }

    #[test]
    fn verdict_reads_the_evidence() {
        // Same output (ignoring surrounding whitespace) is reproducible; anything else Cyore
        // will not call fixed — it says it cannot confirm.
        assert_eq!(verdict("a\nb", "a\nb\n"), Status::Reproducible);
        assert_eq!(verdict("a\nb", "a\nc"), Status::CannotConfirm);
        assert_eq!(verdict("open port 22", ""), Status::CannotConfirm);
    }

    #[test]
    fn evidence_is_capped() {
        let findings = store();
        let big = "x".repeat(MAX_EVIDENCE + 5000);
        findings
            .borrow_mut()
            .record("big", "cat big", "ok", "/tmp", &big)
            .unwrap();
        let store = findings.borrow();
        let f = store.get(1).unwrap();
        assert!(f.evidence.len() <= MAX_EVIDENCE + 40);
        assert!(f.evidence.contains("truncated"));
    }

    #[test]
    fn render_round_trips() {
        let findings = store();
        findings
            .borrow_mut()
            .record(
                "a claim",
                "ls -la",
                "exit status 2",
                "/home/x",
                "line one\nline two",
            )
            .unwrap();
        let text = render(findings.borrow().get(1).unwrap());
        let parsed = parse_finding(&text, PathBuf::from("/tmp/f.md"), UNIX_EPOCH);
        assert_eq!(parsed.description, "a claim");
        assert_eq!(parsed.command, "ls -la");
        assert_eq!(parsed.outcome, "exit status 2");
        assert_eq!(parsed.cwd, "/home/x");
        assert_eq!(parsed.evidence, "line one\nline two");
    }

    #[test]
    fn status_can_change_and_round_trips() {
        let findings = store();
        findings
            .borrow_mut()
            .record("c", "ls", "ok", "/tmp", "out")
            .unwrap();
        assert!(findings.borrow_mut().set_status(1, Status::Fixed).unwrap());
        let text = render(findings.borrow().get(1).unwrap());
        assert_eq!(
            parse_finding(&text, PathBuf::from("/tmp/f.md"), UNIX_EPOCH).status,
            Status::Fixed
        );
    }
}
