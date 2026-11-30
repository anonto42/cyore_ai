// The agent loop: perceive → decide → act → observe.
//
//   perceive: split the request into steps                       (steps.rs)
//   decide:   the first tool that claims a step decides           (tools.rs)
//   act:      safety check → show → "Run this? (y/n)" → run       (safety.rs, runner.rs)
//   observe:  show the output, remember the outcome, stop the remaining steps on failure
//
// Input and output are injected (`BufRead`/`Write`), as are the model (`Interpreter`) and the
// process runner (`Runner`), so every rule here is unit-tested without a terminal, a trained
// model, or real processes.

use std::cell::RefCell;
use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use crate::memory::{Entry, Memory, Outcome};
use crate::runner::{Captured, RunOutcome, Runner};
use crate::safety::check;
use crate::shortcuts::{ListShortcutsTool, ShortcutStore, ShortcutTool, TeachTool};
use crate::steps::split_steps;
use crate::tools::{
    AgainTool, Decision, HelpTool, HistoryTool, Interpreter, LinkTool, ModelTool, Proposal,
    QuitTool, ScanTool, ShodanTool, Tool, WebTool, WhoisTool,
};
use crate::windows::{Translation, translate};

/// A web page takes 5–10 s to load, so web commands get at least this long.
const WEB_TIMEOUT: Duration = Duration::from_secs(30);
/// A scan of 256 addresses can take a while; the built-ins stop by themselves at the limit.
const SCAN_TIMEOUT: Duration = Duration::from_secs(120);
/// Two whois servers, up to 10 s each.
const WHOIS_TIMEOUT: Duration = Duration::from_secs(30);

/// The timeout for a checked program: slow programs get at least their minimum, or more if
/// `--timeout` is larger. Decided by program, not by tool, so a command repeated with `again`
/// gets the same time.
fn timeout_for(program: &str, configured: Duration) -> Duration {
    match program {
        "lightpanda" => configured.max(WEB_TIMEOUT),
        "portscan" | "netscan" => configured.max(SCAN_TIMEOUT),
        "whois" => configured.max(WHOIS_TIMEOUT),
        _ => configured,
    }
}

/// Where to get an optional program that a tool needs. (Scans and whois are built in.)
fn install_hint(program: &str) -> Option<&'static str> {
    match program {
        "lightpanda" => Some(
            "Web requests need Lightpanda: install it from https://lightpanda.io/ and make sure `lightpanda` is on your PATH.",
        ),
        _ => None,
    }
}

pub struct Settings {
    pub timeout: Duration,
    /// Show and check commands, never run them.
    pub dry_run: bool,
    /// Home directory for `~` expansion.
    pub home: Option<String>,
    /// Where user shortcuts are saved; `None` keeps them in memory only.
    pub shortcuts_file: Option<PathBuf>,
    /// Translate Unix commands to Windows programs before checking them (windows.rs). The
    /// program sets this on Windows; tests set it anywhere.
    pub windows: bool,
}

/// What happened to one request.
#[derive(Debug, Default, PartialEq)]
pub struct RequestReport {
    /// A tool asked to quit.
    pub quit: bool,
    /// A command failed, timed out, could not start, or was refused.
    pub failed: bool,
}

pub struct Agent<'r> {
    tools: Vec<Box<dyn Tool>>,
    runner: &'r dyn Runner,
    memory: Memory,
    settings: Settings,
    /// Problems found while loading, for the program to show once at start.
    warnings: Vec<String>,
}

impl<'r> Agent<'r> {
    pub fn new(
        interpreter: Box<dyn Interpreter>,
        runner: &'r dyn Runner,
        settings: Settings,
    ) -> Self {
        // Shortcuts: saved to disk unless this is a dry run.
        let (store, warnings) =
            ShortcutStore::load(settings.shortcuts_file.clone(), !settings.dry_run);
        let store = Rc::new(RefCell::new(store));
        // Order matters: built-ins claim exact words first, the model takes everything else.
        let mut tools: Vec<Box<dyn Tool>> = vec![
            Box::new(HistoryTool),
            Box::new(AgainTool),
            Box::new(QuitTool),
            // Shortcut phrases can never shadow the tools above or the prefixes below: `teach`
            // refuses such phrases.
            Box::new(TeachTool {
                store: store.clone(),
                home: settings.home.clone(),
            }),
            Box::new(ListShortcutsTool {
                store: store.clone(),
            }),
            Box::new(ShortcutTool { store }),
            // Explicit prefixes ("scan ports …", "web …"), so they go before the model, which
            // claims everything. None of them claims a sentence from the dataset (tested).
            Box::new(ScanTool),
            Box::new(ShodanTool),
            Box::new(WhoisTool),
            Box::new(LinkTool::map()),
            Box::new(LinkTool::dork()),
            Box::new(WebTool),
            Box::new(ModelTool { interpreter }),
        ];
        let mut lines = vec!["help: show this list".to_string()];
        lines.extend(tools.iter().map(|t| t.help().to_string()));
        let text = format!(
            "Things I understand:\n{}\nJoin several requests with \"then\" or \";\". Every command is shown and needs your \"y\" before it runs.",
            lines
                .iter()
                .map(|l| format!("  - {l}"))
                .collect::<Vec<_>>()
                .join("\n")
        );
        tools.insert(0, Box::new(HelpTool { text }));
        Agent {
            tools,
            runner,
            memory: Memory::default(),
            settings,
            warnings,
        }
    }

    /// Problems found at start (e.g. unreadable shortcut lines).
    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }

    pub fn memory(&self) -> &Memory {
        &self.memory
    }

    /// Interactive mode: read requests until `quit` or end of input.
    pub fn run_interactive(
        &mut self,
        input: &mut dyn BufRead,
        out: &mut dyn Write,
        prompt: bool,
    ) -> io::Result<()> {
        loop {
            if prompt {
                write!(out, "cyore> ")?;
                out.flush()?;
            }
            let mut line = String::new();
            if input.read_line(&mut line)? == 0 {
                if prompt {
                    writeln!(out)?;
                }
                return Ok(());
            }
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            if self.handle(line, input, out)?.quit {
                return Ok(());
            }
        }
    }

    /// One request: perceive (split into steps), then decide → act → observe for each step.
    /// `input` is also where confirmations are read from.
    pub fn handle(
        &mut self,
        request: &str,
        input: &mut dyn BufRead,
        out: &mut dyn Write,
    ) -> io::Result<RequestReport> {
        let mut report = RequestReport::default();
        let steps = split_steps(request);
        for (i, step) in steps.iter().enumerate() {
            if steps.len() > 1 {
                writeln!(out, "Step {}/{}: {step}", i + 1, steps.len())?;
            }
            match self.decide(step) {
                Decision::Say(text) => writeln!(out, "{text}")?,
                Decision::Quit => {
                    report.quit = true;
                    return Ok(report);
                }
                Decision::Propose(proposal) => {
                    let ok = self.act(&proposal, input, out)?;
                    if !ok {
                        report.failed = true;
                        let remaining = steps.len() - i - 1;
                        if remaining > 0 {
                            writeln!(
                                out,
                                "Skipped the remaining {remaining} step(s) because this one did not succeed."
                            )?;
                        }
                        break;
                    }
                }
            }
        }
        Ok(report)
    }

    /// Decide: the first tool that claims the step. (The model tool claims everything.)
    fn decide(&self, step: &str) -> Decision {
        self.tools
            .iter()
            .find(|t| t.claims(step))
            .map(|t| t.decide(step, &self.memory))
            .unwrap_or_else(|| Decision::Say("I don't know how to do that.".to_string()))
    }

    /// Act on a proposal: safety check → show → confirm → run → observe.
    /// Returns false if the step should stop the rest of the request.
    fn act(
        &mut self,
        proposal: &Proposal,
        input: &mut dyn BufRead,
        out: &mut dyn Write,
    ) -> io::Result<bool> {
        // On Windows, use the Windows program that does the same job. Translating *before* the
        // check means the Windows command is what gets checked, shown and run.
        let (command, note) = if self.settings.windows {
            match translate(&proposal.command) {
                Translation::Same => (proposal.command.clone(), None),
                Translation::To(command, note) => (command, note),
                Translation::Unavailable => {
                    writeln!(
                        out,
                        "`{}` is not available on Windows (it needs a Unix tool or a shell).",
                        crate::quoting::display(&proposal.command)
                    )?;
                    return Ok(false);
                }
            }
        } else {
            (proposal.command.clone(), None)
        };
        let checked = match check(&command, &proposal.slots, self.settings.home.as_deref()) {
            Ok(checked) => checked,
            Err(refusal) => {
                writeln!(
                    out,
                    "Refused `{}`: {refusal}.",
                    crate::quoting::display(&command)
                )?;
                return Ok(false);
            }
        };
        match note {
            Some(note) => writeln!(out, "  $ {checked}        ({}; {note})", proposal.why)?,
            None => writeln!(out, "  $ {checked}        ({})", proposal.why)?,
        }

        let (outcome, ok) = if self.settings.dry_run {
            writeln!(out, "Dry run: not running it.")?;
            (Outcome::DryRun, true)
        } else if !confirm(input, out)? {
            writeln!(out, "Skipped.")?;
            // Declining is the user's choice, not a failure: later steps still run.
            (Outcome::Declined, true)
        } else {
            let timeout = timeout_for(checked.program(), self.settings.timeout);
            let result = self.runner.run(&checked, timeout);
            observe(&result, checked.program(), timeout, out)?;
            let outcome = match &result {
                RunOutcome::Finished { code, .. } => Outcome::Ran(*code),
                RunOutcome::TimedOut { .. } => Outcome::TimedOut,
                RunOutcome::FailedToStart(_) => Outcome::FailedToStart,
            };
            (outcome, result.succeeded())
        };
        self.memory.remember(Entry {
            command: proposal.command.clone(),
            slots: proposal.slots.clone(),
            outcome,
        });
        Ok(ok)
    }
}

/// Ask "Run this? (y/n)". Only `y`/`yes` (any case) counts; end of input means no.
fn confirm(input: &mut dyn BufRead, out: &mut dyn Write) -> io::Result<bool> {
    write!(out, "Run this? (y/n) ")?;
    out.flush()?;
    let mut answer = String::new();
    if input.read_line(&mut answer)? == 0 {
        writeln!(out)?;
        return Ok(false);
    }
    Ok(matches!(answer.trim().to_lowercase().as_str(), "y" | "yes"))
}

fn show(captured: &Captured, out: &mut dyn Write) -> io::Result<()> {
    write!(out, "{}", captured.text)?;
    if captured.omitted_lines > 0 {
        writeln!(out, "… {} more line(s) not shown", captured.omitted_lines)?;
    }
    if captured.truncated_bytes {
        writeln!(out, "… output was too long and was cut")?;
    }
    Ok(())
}

/// Observe: show what the command printed and how it ended.
fn observe(
    result: &RunOutcome,
    program: &str,
    timeout: Duration,
    out: &mut dyn Write,
) -> io::Result<()> {
    match result {
        RunOutcome::Finished {
            code,
            stdout,
            stderr,
        } => {
            show(stdout, out)?;
            show(stderr, out)?;
            // A silent success is worth saying out loud: e.g. Lightpanda prints nothing when a
            // site's robots.txt refuses the page.
            let silent = stdout.text.is_empty() && stderr.text.is_empty();
            match code {
                // Lightpanda also exits 0 with no output when the site never answered.
                Some(0) if silent && program == "lightpanda" => writeln!(
                    out,
                    "[done: no output]\nThe page was empty: the site may not have answered in time. Try again with \"again\"."
                ),
                Some(0) if silent => writeln!(out, "[done: no output]"),
                Some(0) => writeln!(out, "[done]"),
                Some(code) => writeln!(out, "[failed: exit status {code}]"),
                None => writeln!(out, "[failed: ended by a signal]"),
            }
        }
        RunOutcome::TimedOut { stdout, stderr } => {
            show(stdout, out)?;
            show(stderr, out)?;
            writeln!(
                out,
                "[stopped: still running after {} s]",
                timeout.as_secs()
            )
        }
        RunOutcome::FailedToStart(message) => {
            writeln!(out, "[failed: {message}]")?;
            match install_hint(program) {
                Some(hint) => writeln!(out, "{hint}"),
                None => Ok(()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::HashMap;

    use intent::predict::Prediction;

    use crate::safety::CheckedCommand;

    /// A fake model: known requests map to fixed predictions; anything else is `unknown`.
    struct FakeModel(HashMap<String, Prediction>);

    impl Interpreter for FakeModel {
        fn interpret(&self, text: &str) -> Prediction {
            self.0.get(text).cloned().unwrap_or_else(|| {
                prediction(
                    "unknown",
                    0.9,
                    None,
                    &[],
                    Some("this request is not supported"),
                )
            })
        }
    }

    fn prediction(
        intent: &str,
        confidence: f32,
        command: Option<&str>,
        slots: &[(&str, &str)],
        reason: Option<&str>,
    ) -> Prediction {
        Prediction {
            tokens: Vec::new(),
            tags: Vec::new(),
            intent: intent.to_string(),
            confidence,
            top: vec![(intent.to_string(), confidence), ("other".to_string(), 0.1)],
            slots: slots
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            command: command.map(String::from),
            reason: reason.map(String::from),
        }
    }

    fn model() -> FakeModel {
        let mut m = HashMap::new();
        m.insert(
            "show files".into(),
            prediction("list_files", 0.95, Some("ls -la"), &[], None),
        );
        m.insert(
            "disk space".into(),
            prediction("disk_space", 0.99, Some("df -h"), &[], None),
        );
        m.insert(
            "where am i".into(),
            prediction("current_dir", 0.9, Some("pwd"), &[], None),
        );
        m.insert(
            "show the folder -delete".into(),
            prediction(
                "find_by_name",
                0.9,
                Some("find -delete -name *.txt"),
                &[("dir", "-delete"), ("pattern", "*.txt")],
                None,
            ),
        );
        m.insert(
            "something vague".into(),
            prediction(
                "list_files",
                0.4,
                None,
                &[],
                Some("not sure (top guesses: list_files 0.40)"),
            ),
        );
        FakeModel(m)
    }

    /// Records every command it is asked to run and the timeout it got; programs in `failing`
    /// exit with status 1, programs in `missing` fail to start, and `silent` prints nothing.
    #[derive(Default)]
    struct RecordingRunner {
        ran: RefCell<Vec<String>>,
        timeouts: RefCell<Vec<Duration>>,
        failing: Vec<&'static str>,
        missing: Vec<&'static str>,
        silent: bool,
    }

    impl Runner for RecordingRunner {
        fn run(&self, command: &CheckedCommand, timeout: Duration) -> RunOutcome {
            self.ran.borrow_mut().push(command.to_string());
            self.timeouts.borrow_mut().push(timeout);
            if self.missing.contains(&command.program()) {
                return RunOutcome::FailedToStart(format!(
                    "could not start `{}`: No such file or directory",
                    command.program()
                ));
            }
            let code = if self.failing.contains(&command.program()) {
                1
            } else {
                0
            };
            RunOutcome::Finished {
                code: Some(code),
                stdout: Captured {
                    text: if self.silent {
                        String::new()
                    } else {
                        format!("output of {command}\n")
                    },
                    ..Captured::default()
                },
                stderr: Captured::default(),
            }
        }
    }

    fn settings(dry_run: bool) -> Settings {
        Settings {
            timeout: Duration::from_secs(10),
            dry_run,
            home: Some("/home/u".into()),
            shortcuts_file: None,
            windows: false,
        }
    }

    /// Run a whole interactive session; returns (transcript, commands that ran).
    fn session(runner: &RecordingRunner, dry_run: bool, input: &str) -> (String, Vec<String>) {
        let mut agent = Agent::new(Box::new(model()), runner, settings(dry_run));
        let mut out = Vec::new();
        agent
            .run_interactive(&mut input.as_bytes(), &mut out, false)
            .unwrap();
        (String::from_utf8(out).unwrap(), runner.ran.borrow().clone())
    }

    #[test]
    fn test_runs_only_after_yes() {
        let runner = RecordingRunner::default();
        let (text, ran) = session(&runner, false, "show files\ny\n");
        assert_eq!(ran, ["ls -la"]);
        // Shown before the question, and the question before the output.
        let shown = text.find("$ ls -la").unwrap();
        let asked = text.find("Run this? (y/n)").unwrap();
        let output = text.find("output of ls -la").unwrap();
        assert!(shown < asked && asked < output, "{text}");
    }

    #[test]
    fn test_yes_variants() {
        for answer in ["y", "Y", "yes", "YES", "  yes  "] {
            let runner = RecordingRunner::default();
            let (_, ran) = session(&runner, false, &format!("show files\n{answer}\n"));
            assert_eq!(ran.len(), 1, "answer {answer:?}");
        }
    }

    #[test]
    fn test_nothing_runs_without_yes() {
        for answer in ["n", "no", "", "yep", "sure", "y y", "ok"] {
            let runner = RecordingRunner::default();
            let (text, ran) = session(&runner, false, &format!("show files\n{answer}\n"));
            assert!(ran.is_empty(), "answer {answer:?} ran {ran:?}");
            assert!(text.contains("Skipped."));
        }
        // End of input while asking counts as no.
        let runner = RecordingRunner::default();
        let (_, ran) = session(&runner, false, "show files\n");
        assert!(ran.is_empty());
    }

    #[test]
    fn test_refused_commands_are_never_asked_about() {
        let runner = RecordingRunner::default();
        let (text, ran) = session(&runner, false, "show the folder -delete\ny\n");
        assert!(ran.is_empty());
        assert!(text.contains("Refused"), "{text}");
        assert!(!text.contains("Run this?"), "{text}");
    }

    #[test]
    fn test_low_confidence_asks_to_rephrase() {
        let runner = RecordingRunner::default();
        let (text, ran) = session(&runner, false, "something vague\n");
        assert!(ran.is_empty());
        assert!(
            text.contains("not sure") && text.contains("rephrase"),
            "{text}"
        );
        assert!(!text.contains("Run this?"));
    }

    #[test]
    fn test_unknown_is_explained() {
        let runner = RecordingRunner::default();
        let (text, ran) = session(&runner, false, "delete everything\n");
        assert!(ran.is_empty());
        assert!(text.contains("can't do that"), "{text}");
    }

    #[test]
    fn test_multi_step_and_failure_stops_the_rest() {
        let runner = RecordingRunner {
            failing: vec!["df"],
            ..Default::default()
        };
        let (text, ran) = session(
            &runner,
            false,
            "disk space then show files then where am i\ny\n",
        );
        assert_eq!(ran, ["df -h"]);
        assert!(text.contains("Skipped the remaining 2 step(s)"), "{text}");
    }

    #[test]
    fn test_declined_step_does_not_stop_the_rest() {
        let runner = RecordingRunner::default();
        let (_, ran) = session(&runner, false, "disk space and then show files\nn\ny\n");
        assert_eq!(ran, ["ls -la"]);
    }

    #[test]
    fn test_dry_run_never_runs_or_asks() {
        let runner = RecordingRunner::default();
        let (text, ran) = session(&runner, true, "show files; disk space\n");
        assert!(ran.is_empty());
        assert!(!text.contains("Run this?"));
        assert_eq!(text.matches("Dry run").count(), 2);
    }

    #[test]
    fn test_again_needs_confirmation_and_history_records() {
        let runner = RecordingRunner::default();
        let (text, ran) = session(
            &runner,
            false,
            "show files\ny\nagain\nn\nagain\ny\nhistory\nquit\nshow files\ny\n",
        );
        assert_eq!(ran, ["ls -la", "ls -la"]); // second "again" confirmed; nothing after quit
        assert_eq!(text.matches("Run this?").count(), 3);
        assert!(text.contains("1. ls -la   (ok)"), "{text}");
        assert!(text.contains("2. ls -la   (declined)"), "{text}");
    }

    #[test]
    fn test_help_lists_tools() {
        let runner = RecordingRunner::default();
        let (text, _) = session(&runner, false, "help\n");
        for word in [
            "help",
            "history",
            "again",
            "quit",
            "web",
            "scan",
            "whois",
            "map",
            "dork",
            "teach",
            "shortcuts",
        ] {
            assert!(text.contains(&format!("- {word}")), "{text}");
        }
    }

    #[test]
    fn test_memory_keeps_unexpanded_command() {
        let mut m = model().0;
        m.insert(
            "list notes".into(),
            prediction(
                "list_files",
                0.9,
                Some("ls -la ~/notes"),
                &[("dir", "~/notes")],
                None,
            ),
        );
        let runner = RecordingRunner::default();
        let mut agent = Agent::new(Box::new(FakeModel(m)), &runner, settings(false));
        let mut out = Vec::new();
        agent
            .handle("list notes", &mut "y\n".as_bytes(), &mut out)
            .unwrap();
        assert_eq!(runner.ran.borrow().as_slice(), ["ls -la /home/u/notes"]);
        assert_eq!(agent.memory().last().unwrap().command, "ls -la ~/notes");
    }

    #[test]
    fn test_web_dry_run_shows_command_and_runs_nothing() {
        let runner = RecordingRunner::default();
        let (text, ran) = session(&runner, true, "web rust programming language\n");
        assert!(ran.is_empty());
        assert!(
            text.contains("$ lightpanda fetch --obey-robots")
                && text.contains("Special:Search?search=rust+programming+language"),
            "{text}"
        );
        assert!(!text.contains("Run this?"));
    }

    #[test]
    fn test_web_runs_after_yes_with_longer_timeout() {
        let runner = RecordingRunner::default();
        let (_, ran) = session(
            &runner,
            false,
            "web open https://lightpanda.io/\ny\nshow files\ny\n",
        );
        assert_eq!(ran.len(), 2);
        assert!(
            ran[0].starts_with("lightpanda fetch ") && ran[0].ends_with(" https://lightpanda.io/")
        );
        // 30 s for the web command, the configured 10 s for `ls`.
        assert_eq!(
            runner.timeouts.borrow().as_slice(),
            [Duration::from_secs(30), Duration::from_secs(10)]
        );
    }

    #[test]
    fn test_web_timeout_respects_a_larger_setting_and_again() {
        assert_eq!(
            timeout_for("lightpanda", Duration::from_secs(60)),
            Duration::from_secs(60)
        );
        assert_eq!(
            timeout_for("ls", Duration::from_secs(10)),
            Duration::from_secs(10)
        );
        // `again` replays the stored command and still gets the web timeout.
        let runner = RecordingRunner::default();
        let (text, ran) = session(&runner, false, "web rust\ny\nagain\ny\n");
        assert_eq!(ran.len(), 2);
        assert_eq!(ran[0], ran[1]);
        assert_eq!(text.matches("Run this?").count(), 2);
        assert_eq!(
            runner.timeouts.borrow().as_slice(),
            [Duration::from_secs(30), Duration::from_secs(30)]
        );
    }

    #[test]
    fn test_web_open_other_scheme_runs_nothing() {
        let runner = RecordingRunner::default();
        let (text, ran) = session(&runner, false, "web open file:///etc/passwd\ny\n");
        assert!(ran.is_empty());
        assert!(text.contains("only open http"), "{text}");
        assert!(!text.contains("Run this?"));
    }

    #[test]
    fn test_silent_success_is_reported() {
        let runner = RecordingRunner {
            silent: true,
            ..Default::default()
        };
        let (text, _) = session(&runner, false, "web rust\ny\nshow files\ny\n");
        assert_eq!(text.matches("[done: no output]").count(), 2, "{text}");
        // The retry hint is only for web commands.
        assert_eq!(text.matches("Try again").count(), 1, "{text}");
    }

    #[test]
    fn test_missing_lightpanda_gets_install_hint() {
        let runner = RecordingRunner {
            missing: vec!["lightpanda", "ls"],
            ..Default::default()
        };
        let (text, _) = session(&runner, false, "web rust\ny\nshow files\ny\n");
        assert_eq!(text.matches("could not start").count(), 2, "{text}");
        assert_eq!(text.matches("https://lightpanda.io/").count(), 1, "{text}");
    }

    #[test]
    fn test_scan_shows_reminder_and_gets_long_timeout() {
        let runner = RecordingRunner::default();
        let (text, ran) = session(&runner, false, "scan ports localhost\ny\n");
        assert_eq!(ran, ["portscan localhost"]);
        assert!(text.contains("(built in: port scan"), "{text}");
        let reminder = text.find("only scan networks you own").unwrap();
        let asked = text.find("Run this?").unwrap();
        assert!(reminder < asked, "{text}");
        assert_eq!(
            runner.timeouts.borrow().as_slice(),
            [Duration::from_secs(120)]
        );
        assert_eq!(
            timeout_for("netscan", Duration::from_secs(300)),
            Duration::from_secs(300)
        );
        assert_eq!(
            timeout_for("whois", Duration::from_secs(10)),
            Duration::from_secs(30)
        );
        // nmap is no longer special (it is not even allowed).
        assert_eq!(
            timeout_for("nmap", Duration::from_secs(10)),
            Duration::from_secs(10)
        );
    }

    #[test]
    fn test_public_scan_and_bad_whois_run_nothing() {
        let runner = RecordingRunner::default();
        let (text, ran) = session(
            &runner,
            false,
            "scan ports 8.8.8.8\ny\nwhois -h evil.example\ny\n",
        );
        assert!(ran.is_empty(), "{ran:?}");
        assert!(
            text.contains("public address") && text.contains("not a domain"),
            "{text}"
        );
        assert!(!text.contains("Run this?"), "{text}");
    }

    #[test]
    fn test_scan_word_still_reaches_the_model() {
        let mut m = model().0;
        m.insert(
            "scan src for TODO".into(),
            prediction(
                "search_text",
                0.99,
                Some("grep -rn TODO src"),
                &[("dir", "src"), ("text", "TODO")],
                None,
            ),
        );
        let runner = RecordingRunner::default();
        let mut agent = Agent::new(Box::new(FakeModel(m)), &runner, settings(true));
        let mut out = Vec::new();
        agent
            .handle("scan src for TODO", &mut "".as_bytes(), &mut out)
            .unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("$ grep -rn TODO src"), "{text}");
    }

    #[test]
    fn test_map_link_runs_nothing() {
        let runner = RecordingRunner::default();
        let (text, ran) = session(&runner, false, "map Dhaka\n");
        assert!(ran.is_empty());
        assert!(
            text.contains("https://www.openstreetmap.org/search?query=Dhaka"),
            "{text}"
        );
        assert!(!text.contains("Run this?"));
    }

    #[test]
    fn test_builtins_need_no_install_hint() {
        for program in ["portscan", "netscan", "whois", "nmap"] {
            assert_eq!(install_hint(program), None, "{program}");
        }
        assert!(install_hint("lightpanda").is_some());
    }

    #[test]
    fn test_teach_then_use_needs_yes() {
        let runner = RecordingRunner::default();
        let (text, ran) = session(
            &runner,
            false,
            "teach deploy site = git push origin main\nDeploy site!\nn\ndeploy site\ny\nshortcuts\n",
        );
        assert!(text.contains("Learned for this session"), "{text}");
        assert_eq!(ran, ["git push origin main"]);
        assert_eq!(text.matches("Run this?").count(), 2);
        assert!(text.contains("(your shortcut \"deploy site\")"), "{text}");
        assert!(
            text.contains("deploy site  →  git push origin main"),
            "{text}"
        );
    }

    #[test]
    fn test_hand_edited_shortcut_still_checked() {
        let file = crate::shortcuts::tests::temp_file();
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "wipe = rm -rf /\nbroken line\n").unwrap();
        let runner = RecordingRunner::default();
        let mut settings = settings(false);
        settings.shortcuts_file = Some(file);
        let mut agent = Agent::new(Box::new(model()), &runner, settings);
        assert_eq!(agent.warnings().len(), 1);
        let mut out = Vec::new();
        agent
            .run_interactive(&mut "wipe\ny\n".as_bytes(), &mut out, false)
            .unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(
            text.contains("Refused") && text.contains("blocked"),
            "{text}"
        );
        assert!(runner.ran.borrow().is_empty());
        assert!(!text.contains("Run this?"));
    }

    #[test]
    fn test_quoted_value_is_one_argument() {
        let mut m = model().0;
        m.insert(
            "show the files in cyoreq0".into(),
            prediction(
                "list_files",
                0.95,
                Some("ls -la cyoreq0"),
                &[("dir", "cyoreq0")],
                None,
            ),
        );
        m.insert(
            "show the files here cyoreq0".into(),
            prediction("list_files", 0.95, Some("ls -la"), &[], None),
        );
        let runner = RecordingRunner::default();
        let mut agent = Agent::new(Box::new(FakeModel(m)), &runner, settings(false));
        let mut out = Vec::new();
        agent
            .handle(
                "show the files in \"My Files\"",
                &mut "y\n".as_bytes(),
                &mut out,
            )
            .unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("$ ls -la \"My Files\""), "{text}");
        assert_eq!(runner.ran.borrow().as_slice(), ["ls -la \"My Files\""]);

        // A quoted value the command does not use: nothing is proposed.
        let mut out = Vec::new();
        agent
            .handle(
                "show the files here \"Old Stuff\"",
                &mut "y\n".as_bytes(),
                &mut out,
            )
            .unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("couldn't fit \"Old Stuff\""), "{text}");
        assert_eq!(runner.ran.borrow().len(), 1);

        // Unclosed quote.
        let mut out = Vec::new();
        agent
            .handle("list \"My Files", &mut "".as_bytes(), &mut out)
            .unwrap();
        assert!(String::from_utf8(out).unwrap().contains("not closed"));
    }

    #[test]
    fn test_windows_translation() {
        let mut m = model().0;
        m.insert(
            "my ip".into(),
            prediction("ip_addresses", 0.99, Some("ip addr"), &[], None),
        );
        m.insert(
            "top cpu".into(),
            prediction("top_cpu", 0.99, Some("ps aux --sort=-%cpu"), &[], None),
        );
        let runner = RecordingRunner::default();
        let mut settings = settings(false);
        settings.windows = true;
        let mut agent = Agent::new(Box::new(FakeModel(m)), &runner, settings);
        let mut out = Vec::new();
        agent
            .run_interactive(
                &mut "my ip\ny\ntop cpu\ny\ndisk space\ny\n".as_bytes(),
                &mut out,
                false,
            )
            .unwrap();
        let text = String::from_utf8(out).unwrap();
        assert_eq!(
            runner.ran.borrow().as_slice(),
            ["ipconfig /all", "tasklist"]
        );
        assert!(text.contains("Windows: not sorted"), "{text}");
        assert!(
            text.contains("`df -h` is not available on Windows"),
            "{text}"
        );
        assert_eq!(text.matches("Run this?").count(), 2);
    }
}
