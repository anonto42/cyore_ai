// User command rules (add-command-rules): deny or warn a command by its argv prefix.
//
// ARTEX has an interception gate whose rules, matched by argv prefix, decide whether a tool call
// needs a human. Cyore already shows every command and runs nothing without a `y`, so the parts of
// that gate worth keeping are the operator's own rules that *restrict*: refuse a command outright
// (deny) or flag it with a caution before the `y` (warn). A rule never lets a command through the
// safety check or past the `y` — it can only hold one back or mark it.
//
// The match is ARTEX's argv-prefix rule, made simple by Cyore running no shell (every command is
// one program with arguments, no pipes or subshells): a pattern of 1–8 tokens matches when the
// command's program followed by its non-flag arguments begins with those tokens. Flags (anything
// starting with `-`) are ignored on both sides, so `git push` covers `git push --force` and
// `git push origin main`, but a flag between the program and the pattern (`git -C /repo push`)
// pushes a positional value (`/repo`) in front of `push`, so it does not match.
//
// Like notes.rs and findings.rs: one store shared by two tools, atomic writes, nothing saved in a
// dry run (but rules still hold for the session), and a bound on how many are kept.

use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

use crate::memory::Memory;
use crate::tools::{Decision, Tool, after_prefix};

/// Keep at most this many rules; adding past the limit is refused rather than pruning silently, so
/// a deny rule is never dropped without the operator knowing.
pub const MAX_RULES: usize = 200;

/// The most tokens a rule's prefix may have (ARTEX's 1..=8).
pub const MAX_PREFIX: usize = 8;

/// What a rule does to a matching command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Refuse the command before it is shown.
    Deny,
    /// Show a caution before the `y`; the command still runs only after `y`.
    Warn,
}

impl Mode {
    pub fn label(self) -> &'static str {
        match self {
            Mode::Deny => "deny",
            Mode::Warn => "warn",
        }
    }

    fn parse(text: &str) -> Option<Mode> {
        match text {
            "deny" => Some(Mode::Deny),
            "warn" => Some(Mode::Warn),
            _ => None,
        }
    }
}

/// One rule: a mode, an argv prefix (already stripped of flags), and an optional reason.
#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    pub mode: Mode,
    pub prefix: Vec<String>,
    pub reason: String,
}

/// What the rules say about one command.
#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    /// No rule matched.
    Allow,
    /// A warn rule matched; its reason (already formatted, e.g. " — touches prod").
    Warn(String),
    /// A deny rule matched; its reason.
    Deny(String),
}

pub type SharedRules = Rc<RefCell<RuleStore>>;

pub struct RuleStore {
    rules: Vec<Rule>,
    /// The file rules are saved in; `None` keeps them in memory only (tests, no home directory).
    file: Option<PathBuf>,
    /// False in dry-run mode: rules work for the session but are never written.
    save: bool,
}

impl RuleStore {
    /// Load the rules from `file` (if it exists), one per line.
    pub fn load(file: Option<PathBuf>, save: bool) -> Self {
        let mut rules = Vec::new();
        if let Some(file) = &file
            && let Ok(text) = fs::read_to_string(file)
        {
            for line in text.lines() {
                if let Some(rule) = parse_line(line) {
                    rules.push(rule);
                }
            }
        }
        RuleStore { rules, file, save }
    }

    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    pub fn len(&self) -> usize {
        self.rules.len()
    }

    pub fn rules(&self) -> impl Iterator<Item = &Rule> {
        self.rules.iter()
    }

    /// Is a save written to disk? False in a dry run or with no file.
    pub fn saves(&self) -> bool {
        self.save && self.file.is_some()
    }

    /// Add a rule and persist. Returns an error message if the prefix is empty or too long, or the
    /// store is full.
    pub fn add(
        &mut self,
        mode: Mode,
        prefix: Vec<String>,
        reason: String,
    ) -> Result<usize, String> {
        if prefix.is_empty() {
            return Err("a rule needs at least one word to match (the program name).".to_string());
        }
        if prefix.len() > MAX_PREFIX {
            return Err(format!("a rule matches at most {MAX_PREFIX} words."));
        }
        if self.rules.len() >= MAX_RULES {
            return Err(format!("you already have {MAX_RULES} rules."));
        }
        self.rules.push(Rule {
            mode,
            prefix,
            reason,
        });
        self.persist();
        Ok(self.rules.len())
    }

    /// Remove the rule numbered `n` (1-based). Returns its one-line form if it existed.
    pub fn forget(&mut self, n: usize) -> Option<String> {
        if n == 0 || n > self.rules.len() {
            return None;
        }
        let rule = self.rules.remove(n - 1);
        self.persist();
        Some(one_line(&rule))
    }

    /// The verdict for a command given as its program and arguments. Deny wins over warn; within a
    /// mode the first matching rule is used.
    pub fn verdict(&self, program: &str, args: &[String]) -> Verdict {
        // The command's program then its non-flag arguments: what a prefix is matched against.
        let mut seq = vec![program.to_string()];
        seq.extend(args.iter().filter(|a| !is_flag(a)).cloned());
        let matches = |rule: &Rule| rule.prefix.len() <= seq.len() && seq.starts_with(&rule.prefix);
        if let Some(rule) = self
            .rules
            .iter()
            .find(|r| r.mode == Mode::Deny && matches(r))
        {
            return Verdict::Deny(reason_suffix(&rule.reason));
        }
        if let Some(rule) = self
            .rules
            .iter()
            .find(|r| r.mode == Mode::Warn && matches(r))
        {
            return Verdict::Warn(reason_suffix(&rule.reason));
        }
        Verdict::Allow
    }

    /// Write every rule to the file, replacing it, unless this is a dry run or there is no file.
    fn persist(&self) {
        if !self.saves() {
            return;
        }
        let Some(file) = &self.file else { return };
        let body: String = self
            .rules
            .iter()
            .map(|r| format!("{}\n", save_line(r)))
            .collect();
        if let Some(dir) = file.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let tmp = file.with_extension("txt.tmp");
        if fs::write(&tmp, &body).is_ok() {
            let _ = fs::rename(&tmp, file);
        }
    }
}

/// A flag-looking token (`-v`, `--force`): ignored when matching, on both the rule and the command.
fn is_flag(token: &str) -> bool {
    token.starts_with('-') && token.len() > 1
}

/// A reason as a message suffix: " — <reason>" when there is one, else empty.
fn reason_suffix(reason: &str) -> String {
    if reason.trim().is_empty() {
        String::new()
    } else {
        format!(" — {}", reason.trim())
    }
}

/// A rule on one line for a listing: `deny git push — reason`.
pub fn one_line(rule: &Rule) -> String {
    format!(
        "{} {}{}",
        rule.mode.label(),
        rule.prefix.join(" "),
        reason_suffix(&rule.reason),
    )
}

/// How a rule is saved in the file: `deny|git push|reason` (the reason may be empty).
fn save_line(rule: &Rule) -> String {
    format!(
        "{}|{}|{}",
        rule.mode.label(),
        rule.prefix.join(" "),
        rule.reason
    )
}

/// Read a saved rule back. `None` for a blank line or one that does not parse.
fn parse_line(line: &str) -> Option<Rule> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
        return None;
    }
    let mut parts = line.splitn(3, '|');
    let mode = Mode::parse(parts.next()?.trim())?;
    let prefix: Vec<String> = parts
        .next()?
        .split_whitespace()
        .map(str::to_string)
        .collect();
    if prefix.is_empty() {
        return None;
    }
    let reason = parts.next().unwrap_or("").trim().to_string();
    Some(Rule {
        mode,
        prefix,
        reason,
    })
}

/// Parse `<prefix words> [because <reason>]` from what the user typed after `rule deny`/`rule warn`.
/// Flags in the prefix are dropped (they are ignored when matching anyway).
fn parse_rule_body(body: &str) -> (Vec<String>, String) {
    // The reason starts at the first bare word "because" (case-insensitive).
    let words: Vec<&str> = body.split_whitespace().collect();
    let split = words.iter().position(|w| w.eq_ignore_ascii_case("because"));
    let (prefix_words, reason) = match split {
        Some(i) => (&words[..i], words[i + 1..].join(" ")),
        None => (&words[..], String::new()),
    };
    let prefix: Vec<String> = prefix_words
        .iter()
        .filter(|w| !is_flag(w))
        .map(|w| w.to_string())
        .collect();
    (prefix, reason)
}

// ------------------------------------------------------------------------------------------------
// Tools: `rule …` adds and removes, `rules` lists.

const RULE_USAGE: &str = "rule deny <command words> [because <reason>] — refuse a command; \
    rule warn <words> cautions before the y; rule forget <n> removes one; rules lists them.";

/// `rule deny/warn/forget …`.
pub struct RuleTool {
    pub rules: SharedRules,
}

impl Tool for RuleTool {
    fn name(&self) -> &str {
        "rule"
    }
    fn help(&self) -> &str {
        "rule deny <words> / rule warn <words> [because <reason>]: refuse or flag a command by its start; rule forget <n>"
    }
    fn claims(&self, step: &str) -> bool {
        after_prefix(step.trim(), "rule").is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        let body = after_prefix(step.trim(), "rule").unwrap_or_default().trim();
        // `rule forget <n>`.
        if let Some(rest) = body
            .strip_prefix("forget")
            .filter(|r| r.is_empty() || r.starts_with(char::is_whitespace))
        {
            return match rest.trim().parse::<usize>() {
                Ok(n) => match self.rules.borrow_mut().forget(n) {
                    Some(line) => Decision::Say(format!("Forgot rule: {line}.")),
                    None => Decision::Say(format!("There is no rule {n}.")),
                },
                Err(_) => Decision::Say("Which rule? Try \"rule forget 1\".".to_string()),
            };
        }
        // `rule deny …` / `rule warn …`.
        let Some((word, rest)) = body.split_once(char::is_whitespace) else {
            return Decision::Say(RULE_USAGE.to_string());
        };
        let Some(mode) = Mode::parse(word) else {
            return Decision::Say(RULE_USAGE.to_string());
        };
        let (prefix, reason) = parse_rule_body(rest.trim());
        if prefix.is_empty() {
            return Decision::Say(format!(
                "What command should I {word}? Try \"rule {word} git push\"."
            ));
        }
        let shown = prefix.join(" ");
        let mut store = self.rules.borrow_mut();
        let saves = store.saves();
        match store.add(mode, prefix, reason) {
            Ok(n) if saves => Decision::Say(format!(
                "Rule {n} saved: {word} any command that starts with \"{shown}\"."
            )),
            Ok(n) => Decision::Say(format!(
                "Rule {n} set for this session (dry run — not saved): {word} \"{shown}\"."
            )),
            Err(e) => Decision::Say(format!("Could not add that rule: {e}")),
        }
    }
}

/// `rules`: list the rules.
pub struct RulesTool {
    pub rules: SharedRules,
}

impl Tool for RulesTool {
    fn name(&self) -> &str {
        "rules"
    }
    fn help(&self) -> &str {
        "rules: list your deny/warn command rules"
    }
    fn claims(&self, step: &str) -> bool {
        crate::tools::is_word(step, &["rules"])
    }
    fn decide(&self, _: &str, _: &Memory) -> Decision {
        let store = self.rules.borrow();
        if store.is_empty() {
            return Decision::Say(
                "No command rules yet. Add one with: rule deny <command words>, or rule warn <words>."
                    .to_string(),
            );
        }
        let mut lines = vec![format!("Command rules ({}):", store.len())];
        lines.extend(
            store
                .rules()
                .enumerate()
                .map(|(i, r)| format!("  {}. {}", i + 1, one_line(r))),
        );
        lines.push("Remove one with \"rule forget <n>\".".to_string());
        Decision::Say(lines.join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> SharedRules {
        Rc::new(RefCell::new(RuleStore::load(None, true)))
    }

    fn args(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| w.to_string()).collect()
    }

    #[test]
    fn prefix_matches_ignoring_flags() {
        let rules = store();
        rules
            .borrow_mut()
            .add(Mode::Deny, args(&["git", "push"]), "no deploys".into())
            .unwrap();
        let s = rules.borrow();
        // Covers extra positional args and flags after the prefix.
        assert_eq!(
            s.verdict("git", &args(&["push"])),
            Verdict::Deny(" — no deploys".into())
        );
        assert_eq!(
            s.verdict("git", &args(&["push", "origin", "main"])),
            Verdict::Deny(" — no deploys".into())
        );
        assert_eq!(
            s.verdict("git", &args(&["push", "--force"])),
            Verdict::Deny(" — no deploys".into())
        );
        // A flag before the pattern pushes a positional in front of it: no match.
        assert_eq!(
            s.verdict("git", &args(&["-C", "/repo", "push"])),
            Verdict::Allow
        );
        // A different subcommand: no match.
        assert_eq!(s.verdict("git", &args(&["status"])), Verdict::Allow);
    }

    #[test]
    fn deny_wins_over_warn() {
        let rules = store();
        rules
            .borrow_mut()
            .add(Mode::Warn, args(&["curl"]), String::new())
            .unwrap();
        rules
            .borrow_mut()
            .add(Mode::Deny, args(&["curl", "http://prod"]), "prod".into())
            .unwrap();
        let s = rules.borrow();
        // A curl to anything warns…
        assert_eq!(
            s.verdict("curl", &args(&["http://dev"])),
            Verdict::Warn(String::new())
        );
        // …but the prod URL is denied (deny checked first).
        assert_eq!(
            s.verdict("curl", &args(&["http://prod"])),
            Verdict::Deny(" — prod".into())
        );
    }

    #[test]
    fn add_rejects_empty_and_too_long() {
        let rules = store();
        assert!(
            rules
                .borrow_mut()
                .add(Mode::Deny, vec![], String::new())
                .is_err()
        );
        let long: Vec<String> = (0..MAX_PREFIX + 1).map(|i| i.to_string()).collect();
        assert!(
            rules
                .borrow_mut()
                .add(Mode::Warn, long, String::new())
                .is_err()
        );
    }

    #[test]
    fn rule_tool_adds_lists_and_forgets() {
        let rules = store();
        let rule = RuleTool {
            rules: rules.clone(),
        };
        let list = RulesTool {
            rules: rules.clone(),
        };
        let out = match rule.decide("rule deny git push because it deploys", &Memory::default()) {
            Decision::Say(s) => s,
            other => panic!("{other:?}"),
        };
        // The in-memory test store has no file, so it reports the session (dry-run) form.
        assert!(out.contains("Rule 1") && out.contains("git push"), "{out}");
        let listed = match list.decide("rules", &Memory::default()) {
            Decision::Say(s) => s,
            other => panic!("{other:?}"),
        };
        assert!(listed.contains("1. deny git push — it deploys"), "{listed}");
        let gone = match rule.decide("rule forget 1", &Memory::default()) {
            Decision::Say(s) => s,
            other => panic!("{other:?}"),
        };
        assert!(gone.contains("Forgot rule"), "{gone}");
        assert!(rules.borrow().is_empty());
    }

    #[test]
    fn parse_body_splits_prefix_and_reason_and_drops_flags() {
        let (prefix, reason) = parse_rule_body("git push --force because it deploys to prod");
        assert_eq!(prefix, args(&["git", "push"]));
        assert_eq!(reason, "it deploys to prod");
        let (prefix, reason) = parse_rule_body("curl");
        assert_eq!(prefix, args(&["curl"]));
        assert!(reason.is_empty());
    }

    #[test]
    fn save_line_round_trips() {
        let rule = Rule {
            mode: Mode::Deny,
            prefix: args(&["rm", "-rf"]),
            reason: "scary".into(),
        };
        // -rf is a flag, so a real rule would not keep it, but the serializer must round-trip
        // whatever it holds.
        let parsed = parse_line(&save_line(&rule)).unwrap();
        assert_eq!(parsed, rule);
        // A blank or comment line is skipped.
        assert!(parse_line("").is_none());
        assert!(parse_line("# a note").is_none());
    }

    #[test]
    fn rules_claims_do_not_overlap_with_rule() {
        let rule = RuleTool { rules: store() };
        let rules = RulesTool { rules: store() };
        assert!(rule.claims("rule deny x"));
        assert!(!rule.claims("rules"));
        assert!(rules.claims("rules"));
        assert!(!rules.claims("rule deny x"));
    }
}
