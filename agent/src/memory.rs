// Memory: the most recent commands the user was asked about, and what happened
// (design.md, decision 8). `history` shows it; `again` re-proposes the newest command.

use std::collections::{BTreeMap, VecDeque};
use std::fmt;

pub const CAPACITY: usize = 20;

/// Turns of the conversation kept in memory (add-conversation-context). The saved file keeps
/// every turn; the model is given as many of the newest as fit its context.
pub const TURNS: usize = 200;

/// How much of a command's output a turn keeps (the saved file stays small; `/output` after a
/// resume shows this much).
pub const TURN_OUTPUT: usize = 4000;

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// Ran to completion with this exit code (None: ended by a signal).
    Ran(Option<i32>),
    TimedOut,
    /// Stopped by the user with Esc while it ran.
    Stopped,
    FailedToStart,
    Declined,
    /// Shown in --dry-run mode, not run.
    DryRun,
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Outcome::Ran(Some(0)) => write!(f, "ok"),
            Outcome::Ran(Some(code)) => write!(f, "exit status {code}"),
            Outcome::Ran(None) => write!(f, "ended by a signal"),
            Outcome::TimedOut => write!(f, "timed out"),
            Outcome::Stopped => write!(f, "stopped"),
            Outcome::FailedToStart => write!(f, "failed to start"),
            Outcome::Declined => write!(f, "declined"),
            Outcome::DryRun => write!(f, "dry run"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    /// The command as proposed (before `~` expansion), so `again` re-checks it from scratch.
    pub command: String,
    pub slots: BTreeMap<String, String>,
    pub outcome: Outcome,
}

/// One exchange of the conversation: what was asked and what came of it (add-conversation-
/// context). Saved as it ends (conversation.rs) and given to the model as context.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Turn {
    pub request: String,
    /// Cyore's reply in the model's own form (words, `<|cmd|>…<|/cmd|>`, a plan): what the model
    /// is shown of this turn. Empty for replies that are not the model's kind (help, a search).
    pub reply: String,
    /// What the user saw, short, for showing a resumed conversation.
    pub shown: String,
    /// The command proposed in this turn, its names, and how it ended.
    pub command: Option<String>,
    pub slots: BTreeMap<String, String>,
    pub outcome: Option<Outcome>,
    /// What the command printed (at most `TURN_OUTPUT` bytes).
    pub output: String,
}

impl Outcome {
    /// The outcome from its `Display` text (as saved in a conversation file).
    pub fn parse(text: &str) -> Option<Outcome> {
        Some(match text {
            "ok" => Outcome::Ran(Some(0)),
            "ended by a signal" => Outcome::Ran(None),
            "timed out" => Outcome::TimedOut,
            "stopped" => Outcome::Stopped,
            "failed to start" => Outcome::FailedToStart,
            "declined" => Outcome::Declined,
            "dry run" => Outcome::DryRun,
            other => Outcome::Ran(Some(other.strip_prefix("exit status ")?.parse().ok()?)),
        })
    }
}

#[derive(Debug, Default)]
pub struct Memory {
    entries: VecDeque<Entry>,
    /// The conversation, oldest first; the last one is the turn in progress while a request is
    /// handled (`in_turn`).
    turns: VecDeque<Turn>,
    in_turn: bool,
    /// The links of the last web search, in the order shown (`open 2`).
    links: Vec<String>,
    /// What the last command that ran printed (stdout then stderr, already capped), for
    /// `filter <word>` and `fix`.
    last_output: String,
    /// The folder the last command ran in, for `fix`.
    last_cwd: Option<std::path::PathBuf>,
}

impl Memory {
    pub fn remember(&mut self, entry: Entry) {
        // The turn in progress records the command and how it ended.
        if let Some(turn) = self.turns.back_mut() {
            turn.command = Some(entry.command.clone());
            turn.slots = entry.slots.clone();
            turn.outcome = Some(entry.outcome.clone());
        }
        if self.entries.len() == CAPACITY {
            self.entries.pop_front();
        }
        self.entries.push_back(entry);
    }

    /// Keep what the last command printed and where it ran, for `filter` and `fix`.
    pub fn set_last_output(&mut self, text: String, cwd: &std::path::Path) {
        if let Some(turn) = self.turns.back_mut() {
            let mut end = text.len().min(TURN_OUTPUT);
            while !text.is_char_boundary(end) {
                end -= 1;
            }
            turn.output = text[..end].to_string();
        }
        self.last_output = text;
        self.last_cwd = Some(cwd.to_path_buf());
    }

    /// The links of the last web search, in the order shown.
    pub fn set_links(&mut self, links: Vec<String>) {
        self.links = links;
    }

    pub fn links(&self) -> &[String] {
        &self.links
    }

    /// A new turn starts: the user asked `request`.
    pub fn begin_turn(&mut self, request: &str) {
        if self.turns.len() == TURNS {
            self.turns.pop_front();
        }
        self.turns.push_back(Turn {
            request: request.to_string(),
            ..Turn::default()
        });
        self.in_turn = true;
    }

    /// The turn in progress is finished; returns it to be saved. A turn with nothing in it
    /// (`quit`, the help list) is not kept.
    pub fn end_turn(&mut self) -> Option<&Turn> {
        if !std::mem::take(&mut self.in_turn) {
            return None;
        }
        let empty = self
            .turns
            .back()
            .is_some_and(|t| t.shown.is_empty() && t.command.is_none());
        if empty {
            self.turns.pop_back();
            return None;
        }
        self.turns.back()
    }

    /// What Cyore replied in the turn in progress: in the model's form and as shown.
    pub fn set_reply(&mut self, reply: String, shown: String) {
        if let Some(turn) = self.turns.back_mut() {
            turn.reply = reply;
            turn.shown = shown;
        }
    }

    /// The conversation, oldest first (the last is the turn in progress, if one is).
    pub fn turns(&self) -> &VecDeque<Turn> {
        &self.turns
    }

    /// The finished turns the model can be given before the next request (the turn in progress,
    /// which is that request itself, is left out, and so are replies not of the model's kind).
    pub fn model_turns(&self) -> Vec<crate::brain::Turn> {
        let finished = self.turns.len() - usize::from(self.in_turn);
        self.turns
            .iter()
            .take(finished)
            .filter(|t| !t.reply.is_empty())
            .map(|t| crate::brain::Turn {
                request: t.request.clone(),
                reply: t.reply.clone(),
            })
            .collect()
    }

    /// Start from a saved conversation (`/resume`, `--continue`): its turns, and from them the
    /// command memory (`again`, follow-ups) and the last output (`filter`, `/explain`, `save`).
    pub fn restore(&mut self, turns: Vec<Turn>) {
        *self = Memory::default();
        for turn in &turns {
            if let (Some(command), Some(outcome)) = (&turn.command, &turn.outcome) {
                self.remember(Entry {
                    command: command.clone(),
                    slots: turn.slots.clone(),
                    outcome: outcome.clone(),
                });
            }
        }
        if let Some(turn) = turns.iter().rev().find(|t| !t.output.is_empty()) {
            self.last_output = turn.output.clone();
        }
        let skip = turns.len().saturating_sub(TURNS);
        self.turns = turns.into_iter().skip(skip).collect();
    }

    pub fn last_cwd(&self) -> Option<&std::path::Path> {
        self.last_cwd.as_deref()
    }

    pub fn last_output(&self) -> &str {
        &self.last_output
    }

    /// The most recent entry.
    pub fn last(&self) -> Option<&Entry> {
        self.entries.back()
    }

    /// Oldest first.
    pub fn entries(&self) -> impl Iterator<Item = &Entry> {
        self.entries.iter()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(command: &str) -> Entry {
        Entry {
            command: command.to_string(),
            slots: BTreeMap::new(),
            outcome: Outcome::Ran(Some(0)),
        }
    }

    #[test]
    fn test_turns_record_and_restore() {
        let mut m = Memory::default();
        m.begin_turn("show the files in src");
        m.set_reply("<|cmd|>ls -la src<|/cmd|>".into(), "`ls -la src`".into());
        m.remember(entry("ls -la src"));
        m.set_last_output("main.rs\n".into(), std::path::Path::new("/tmp"));
        m.begin_turn("what about docs");
        // The model gets the finished turns only (not the one being answered).
        let context = m.model_turns();
        assert_eq!(context.len(), 1);
        assert_eq!(context[0].reply, "<|cmd|>ls -la src<|/cmd|>");
        // Once finished, it counts too (what `/context` reports between requests).
        m.set_reply("<|cmd|>ls -la docs<|/cmd|>".into(), "`ls -la docs`".into());
        assert_eq!(m.end_turn().unwrap().request, "what about docs");
        assert!(m.end_turn().is_none(), "only once");
        assert_eq!(m.model_turns().len(), 2);
        // A turn with nothing in it (`quit`) is not kept.
        m.begin_turn("quit");
        assert!(m.end_turn().is_none());
        assert_eq!(m.turns().len(), 2);
        let first = m.turns()[0].clone();
        assert_eq!(first.command.as_deref(), Some("ls -la src"));
        assert_eq!(first.outcome, Some(Outcome::Ran(Some(0))));
        assert_eq!(first.output, "main.rs\n");
        // Restoring brings back the command memory and the last output.
        let mut r = Memory::default();
        r.restore(vec![first]);
        assert_eq!(r.last().unwrap().command, "ls -la src");
        assert_eq!(r.last_output(), "main.rs\n");
        assert_eq!(r.turns().len(), 1);
        for o in [
            Outcome::Ran(Some(0)),
            Outcome::Ran(Some(2)),
            Outcome::Ran(None),
            Outcome::Declined,
            Outcome::TimedOut,
            Outcome::Stopped,
            Outcome::FailedToStart,
            Outcome::DryRun,
        ] {
            assert_eq!(Outcome::parse(&o.to_string()), Some(o));
        }
    }

    #[test]
    fn test_order_and_last() {
        let mut m = Memory::default();
        assert!(m.last().is_none());
        m.remember(entry("pwd"));
        m.remember(entry("date"));
        assert_eq!(m.last().unwrap().command, "date");
        let all: Vec<&str> = m.entries().map(|e| e.command.as_str()).collect();
        assert_eq!(all, ["pwd", "date"]);
    }

    #[test]
    fn test_capacity() {
        let mut m = Memory::default();
        for i in 0..CAPACITY + 5 {
            m.remember(entry(&format!("cmd {i}")));
        }
        assert_eq!(m.len(), CAPACITY);
        assert_eq!(m.entries().next().unwrap().command, "cmd 5");
    }

    #[test]
    fn test_outcome_text() {
        assert_eq!(Outcome::Ran(Some(2)).to_string(), "exit status 2");
        assert_eq!(Outcome::Declined.to_string(), "declined");
    }
}
