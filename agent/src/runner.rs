// Running a command: no shell, a timeout, and capped output (design.md, decision 5).
// Standard library only: threads drain stdout and stderr while the main thread waits.

use std::io::Read;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::thread;
use std::time::{Duration, Instant};

use crate::builtin;

/// Output of one stream, possibly shortened.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Captured {
    pub text: String,
    /// Lines (or bytes, if `truncated_bytes`) not shown.
    pub omitted_lines: usize,
    pub truncated_bytes: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RunOutcome {
    /// The process ended by itself. `code` is None if a signal ended it.
    Finished {
        code: Option<i32>,
        stdout: Captured,
        stderr: Captured,
    },
    /// Still running at the deadline, so it was killed.
    TimedOut { stdout: Captured, stderr: Captured },
    /// Stopped by the user (Esc) while it ran, so it was killed.
    Stopped { stdout: Captured, stderr: Captured },
    /// The program could not be started (e.g. it is not installed).
    FailedToStart(String),
}

impl RunOutcome {
    pub fn succeeded(&self) -> bool {
        matches!(self, RunOutcome::Finished { code: Some(0), .. })
    }
}

/// Something that can run a command in a folder (`cwd`, which `cd` changes). The real
/// one starts processes; tests use a fake.
pub trait Runner {
    fn run(&self, program: &str, args: &[String], cwd: &Path, timeout: Duration) -> RunOutcome;

    /// Like `run`, but hands each output line (stdout and stderr, as they arrive) to `live`
    /// while the command runs, so a long command shows progress instead of nothing. Returns
    /// whether lines were streamed; if so, the caller must not show the captured text again.
    /// The default streams nothing (fakes, and anything that only has a finished result).
    fn run_live(
        &self,
        program: &str,
        args: &[String],
        cwd: &Path,
        timeout: Duration,
        _live: &mut dyn FnMut(&str),
    ) -> (RunOutcome, bool) {
        (self.run(program, args, cwd, timeout), false)
    }

    /// Like `run_live` (or `run` without `live`), but the process is killed as soon as `cancel`
    /// becomes true (the user pressed Esc), and the result is `Stopped`. The default cannot be
    /// stopped (fakes, built-ins).
    fn run_cancellable(
        &self,
        program: &str,
        args: &[String],
        cwd: &Path,
        timeout: Duration,
        live: Option<&mut dyn FnMut(&str)>,
        _cancel: &AtomicBool,
    ) -> (RunOutcome, bool) {
        match live {
            Some(live) => self.run_live(program, args, cwd, timeout, live),
            None => (self.run(program, args, cwd, timeout), false),
        }
    }
}

/// How much of a manual (`man -P cat <tool>`) is kept: enough for the largest manuals of
/// command-line tools (bash's is about 400 KB), and a bound on memory all the same.
pub const MANUAL_MAX_BYTES: usize = 1024 * 1024;
pub const MANUAL_MAX_LINES: usize = 20_000;

/// A web page is read whole, up to 512 KB (add-official-sources), so a report summarises all of
/// it and its documentation links can be followed; a plain `web open` still prints only its
/// first `webtext::PAGE_SHOWN_LINES` lines.
pub const WEB_MAX_BYTES: usize = 512 * 1024;
pub const WEB_MAX_LINES: usize = 10_000;

/// A document is read whole to keep what it says (add-document-reading): 4 MB of text is a book
/// of about 700 pages, and a bound on memory all the same.
pub const DOCUMENT_MAX_BYTES: usize = 4 * 1024 * 1024;
pub const DOCUMENT_MAX_LINES: usize = 100_000;

/// How much of what `program` prints is kept: manuals, web pages and documents are read whole
/// (up to their own bounds); everything else is shown, so it keeps the usual caps.
fn limits(program: &str, max_bytes: usize, max_lines: usize) -> (usize, usize) {
    match program {
        "man" => (MANUAL_MAX_BYTES, MANUAL_MAX_LINES),
        "lightpanda" => (WEB_MAX_BYTES, WEB_MAX_LINES),
        "pdftotext" | "unzip" | "readtext" => (DOCUMENT_MAX_BYTES, DOCUMENT_MAX_LINES),
        _ => (max_bytes, max_lines),
    }
}

pub struct ProcessRunner {
    pub max_lines: usize,
    pub max_bytes: usize,
}

impl Default for ProcessRunner {
    fn default() -> Self {
        ProcessRunner {
            max_lines: 200,
            max_bytes: 64 * 1024,
        }
    }
}

/// Read a pipe to the end on its own thread, keeping at most `max_bytes`. Reading continues
/// past the limit (and discards) so the process never blocks on a full pipe.
///
/// With `live`, every complete line is also sent down the channel as soon as it is read (at
/// most `max_lines`, and only what fits in `max_bytes`, so streaming shows exactly what is
/// kept). A line redrawn with `\r` (a progress bar) is sent in its final state only.
fn drain(
    mut pipe: impl Read + Send + 'static,
    max_bytes: usize,
    max_lines: usize,
    live: Option<Sender<String>>,
) -> thread::JoinHandle<(Vec<u8>, bool)> {
    thread::spawn(move || {
        let mut kept = Vec::new();
        let mut truncated = false;
        let mut chunk = [0u8; 8192];
        let mut partial: Vec<u8> = Vec::new(); // the line being read, for `live`
        let mut sent = 0;
        let send = |line: &[u8], sent: &mut usize| {
            if let Some(live) = live.as_ref().filter(|_| *sent < max_lines) {
                let text = String::from_utf8_lossy(line);
                // Keep what is after the last `\r`: the line as it finally looked.
                let shown = text.rsplit('\r').next().unwrap_or("").to_string();
                let _ = live.send(shown);
                *sent += 1;
            }
        };
        loop {
            match pipe.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    let room = max_bytes.saturating_sub(kept.len());
                    let fits = &chunk[..n.min(room)];
                    kept.extend_from_slice(fits);
                    truncated |= n > room;
                    for &byte in fits {
                        if byte == b'\n' {
                            send(&partial, &mut sent);
                            partial.clear();
                        } else {
                            partial.push(byte);
                        }
                    }
                }
            }
        }
        if !partial.is_empty() {
            send(&partial, &mut sent);
        }
        (kept, truncated)
    })
}

/// Decode (invalid UTF-8 becomes �, never an error) and keep at most `max_lines` lines.
fn cap(bytes: &[u8], truncated_bytes: bool, max_lines: usize) -> Captured {
    let text = String::from_utf8_lossy(bytes);
    let lines: Vec<&str> = text.lines().collect();
    let shown = lines.len().min(max_lines);
    let mut out = lines[..shown].join("\n");
    if !out.is_empty() {
        out.push('\n');
    }
    Captured {
        text: out,
        omitted_lines: lines.len() - shown,
        truncated_bytes,
    }
}

/// Wait for `child` until `deadline`; returns None if it is still running.
fn wait_until(child: &mut Child, deadline: Instant) -> Option<Option<i32>> {
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Some(status.code()),
            Ok(None) if Instant::now() >= deadline => return None,
            Ok(None) => thread::sleep(Duration::from_millis(10)),
            Err(_) => return Some(None),
        }
    }
}

impl ProcessRunner {
    /// Cap a built-in's text exactly like process output.
    fn cap_text(&self, program: &str, text: String) -> Captured {
        let (max_bytes, max_lines) = limits(program, self.max_bytes, self.max_lines);
        let bytes = text.into_bytes();
        let kept = bytes.len().min(max_bytes);
        cap(&bytes[..kept], bytes.len() > kept, max_lines)
    }
}

impl Runner for ProcessRunner {
    fn run(&self, program: &str, args: &[String], cwd: &Path, timeout: Duration) -> RunOutcome {
        // Built-in programs run here, in-process; they stop by themselves at the deadline.
        // `folders` lists a folder relative to `cwd`; the others ignore it.
        if let Some(out) = builtin::run(program, args, cwd, Instant::now() + timeout) {
            return RunOutcome::Finished {
                code: Some(out.code),
                stdout: self.cap_text(program, out.stdout),
                stderr: self.cap_text(program, out.stderr),
            };
        }
        self.run_process(program, args, cwd, timeout, None, None)
    }

    fn run_live(
        &self,
        program: &str,
        args: &[String],
        cwd: &Path,
        timeout: Duration,
        live: &mut dyn FnMut(&str),
    ) -> (RunOutcome, bool) {
        // Built-ins finish in-process and return their whole answer at once.
        if crate::safety::BUILTINS.contains(&program) {
            return (self.run(program, args, cwd, timeout), false);
        }
        (
            self.run_process(program, args, cwd, timeout, Some(live), None),
            true,
        )
    }

    fn run_cancellable(
        &self,
        program: &str,
        args: &[String],
        cwd: &Path,
        timeout: Duration,
        live: Option<&mut dyn FnMut(&str)>,
        cancel: &AtomicBool,
    ) -> (RunOutcome, bool) {
        if crate::safety::BUILTINS.contains(&program) {
            return (self.run(program, args, cwd, timeout), false);
        }
        let streamed = live.is_some();
        (
            self.run_process(program, args, cwd, timeout, live, Some(cancel)),
            streamed,
        )
    }
}

impl ProcessRunner {
    /// Start the process, drain both pipes on their own threads (passing lines to `live` as they
    /// arrive, if given), and wait until it ends or the timeout kills it.
    fn run_process(
        &self,
        program: &str,
        args: &[String],
        cwd: &Path,
        timeout: Duration,
        mut live: Option<&mut dyn FnMut(&str)>,
        cancel: Option<&AtomicBool>,
    ) -> RunOutcome {
        let spawned = Command::new(program)
            .args(args)
            .current_dir(cwd) // the folder `cd` chose
            .stdin(Stdio::null()) // commands may not wait for input
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();
        let mut child = match spawned {
            Ok(child) => child,
            Err(e) => {
                return RunOutcome::FailedToStart(format!("could not start `{program}`: {e}"));
            }
        };
        // A manual is read whole, to find a tool's commands in it (manual.rs, add-self-learning):
        // the tmux manual is 4,000 lines and 200 KB. Everything else keeps the usual caps.
        let (max_bytes, max_lines) = limits(program, self.max_bytes, self.max_lines);
        // Both pipes exist because we asked for them above. With `live`, both threads send their
        // lines down one channel, so stdout and stderr appear in the order they were written.
        let (sender, receiver) = mpsc::channel::<String>();
        let channel = || live.is_some().then(|| sender.clone());
        let out = drain(
            child.stdout.take().expect("stdout is piped"),
            max_bytes,
            max_lines,
            channel(),
        );
        let err = drain(
            child.stderr.take().expect("stderr is piped"),
            max_bytes,
            max_lines,
            channel(),
        );
        drop(sender); // only the threads hold senders now: the channel closes when both end

        let deadline = Instant::now() + timeout;
        let mut stopped = false;
        let finished = match (live.as_mut(), cancel) {
            (None, None) => wait_until(&mut child, deadline),
            (live, cancel) => {
                let mut live = live;
                loop {
                    // Show lines as they come (if streaming), checking the process between them.
                    match live.as_mut() {
                        Some(live) => {
                            if let Ok(line) = receiver.recv_timeout(Duration::from_millis(10)) {
                                live(&line);
                            }
                        }
                        None => thread::sleep(Duration::from_millis(10)),
                    }
                    if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
                        stopped = true;
                        break None;
                    }
                    match child.try_wait() {
                        Ok(Some(status)) => break Some(status.code()),
                        Ok(None) if Instant::now() >= deadline => break None,
                        Ok(None) => {}
                        Err(_) => break Some(None),
                    }
                }
            }
        };
        if finished.is_none() {
            let _ = child.kill();
            let _ = child.wait();
        }
        // Lines still in the channel (written just before the end) are shown too. The loop ends
        // when both reading threads have finished and dropped their senders.
        if let Some(live) = live.as_mut() {
            for line in receiver.iter() {
                live(&line);
            }
        }
        let collect = |h: thread::JoinHandle<(Vec<u8>, bool)>| {
            let (bytes, truncated) = h.join().unwrap_or_default();
            cap(&bytes, truncated, max_lines)
        };
        let (stdout, stderr) = (collect(out), collect(err));
        match finished {
            Some(code) => RunOutcome::Finished {
                code,
                stdout,
                stderr,
            },
            None if stopped => RunOutcome::Stopped { stdout, stderr },
            None => RunOutcome::TimedOut { stdout, stderr },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    use crate::safety::{CommandLine, check};

    fn cmd(command: &str) -> CommandLine {
        check(command, &BTreeMap::new(), None).unwrap()
    }

    const SECOND: Duration = Duration::from_secs(1);

    fn here() -> std::path::PathBuf {
        std::env::current_dir().unwrap()
    }

    /// Live output: each line is handed over as it arrives, a `\r` progress line in its final
    /// state, and the captured result is the same as without streaming.
    #[test]
    fn test_run_live_streams_lines() {
        let path = std::env::temp_dir().join(format!("cyore-live-{}.txt", std::process::id()));
        std::fs::write(&path, "one\nprogress 10%\rprogress 100%\nlast").unwrap();
        let command = cmd(&format!("cat {}", path.display()));
        let mut lines = Vec::new();
        let (outcome, streamed) = ProcessRunner::default().run_live(
            &command.program,
            &command.args,
            &here(),
            5 * SECOND,
            &mut |l| lines.push(l.to_string()),
        );
        assert!(streamed);
        assert_eq!(lines, ["one", "progress 100%", "last"]);
        assert_eq!(
            outcome,
            ProcessRunner::default().run(&command.program, &command.args, &here(), 5 * SECOND)
        );
        // At most max_lines lines are streamed, like the capture.
        let runner = ProcessRunner {
            max_lines: 1,
            max_bytes: 1024,
        };
        let mut few = Vec::new();
        runner.run_live(
            &command.program,
            &command.args,
            &here(),
            5 * SECOND,
            &mut |l| few.push(l.to_string()),
        );
        assert_eq!(few, ["one"]);
        // Built-ins are not streamed: their answer comes whole.
        let scan = cmd("portscan 127.0.0.1 1");
        let (_, streamed) = ProcessRunner::default().run_live(
            &scan.program,
            &scan.args,
            &here(),
            SECOND,
            &mut |_| {},
        );
        assert!(!streamed);
        std::fs::remove_file(path).ok();
    }

    /// Esc: setting the cancel flag kills a running process and reports it as stopped.
    #[test]
    fn test_cancel_stops_a_process() {
        let cancel = std::sync::Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let setter = thread::spawn(move || {
            thread::sleep(Duration::from_millis(200));
            flag.store(true, Ordering::Relaxed);
        });
        let started = Instant::now();
        let tail = cmd("tail -f /dev/null");
        let (outcome, streamed) = ProcessRunner::default().run_cancellable(
            &tail.program,
            &tail.args,
            &here(),
            10 * SECOND,
            None,
            &cancel,
        );
        setter.join().unwrap();
        assert!(matches!(outcome, RunOutcome::Stopped { .. }), "{outcome:?}");
        assert!(!streamed);
        assert!(started.elapsed() < 3 * SECOND, "stopped quickly");
    }

    /// `cd` works by handing the folder to the runner: the process starts there. Unix only: on
    /// Windows, Git's `pwd` prints `/c/Users/…` instead of `C:\\Users\\…`.
    #[cfg(unix)]
    #[test]
    fn test_runs_in_the_given_folder() {
        let dir = std::fs::canonicalize(std::env::temp_dir()).unwrap();
        let pwd = cmd("pwd");
        match ProcessRunner::default().run(&pwd.program, &pwd.args, &dir, 5 * SECOND) {
            RunOutcome::Finished { code, stdout, .. } => {
                assert_eq!(code, Some(0));
                assert_eq!(stdout.text.trim(), dir.display().to_string());
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn test_success() {
        let date = cmd("date");
        let outcome = ProcessRunner::default().run(&date.program, &date.args, &here(), 5 * SECOND);
        assert!(outcome.succeeded(), "{outcome:?}");
        if let RunOutcome::Finished { stdout, .. } = outcome {
            assert!(!stdout.text.is_empty());
        }
    }

    #[test]
    fn test_failure_has_status_and_stderr() {
        let ls = cmd("ls /nonexistent-cyore-test");
        let outcome = ProcessRunner::default().run(&ls.program, &ls.args, &here(), 5 * SECOND);
        match outcome {
            RunOutcome::Finished { code, stderr, .. } => {
                assert_ne!(code, Some(0));
                assert!(!stderr.text.is_empty());
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn test_timeout_kills() {
        let start = Instant::now();
        let tail = cmd("tail -f /dev/null");
        let outcome = ProcessRunner::default().run(&tail.program, &tail.args, &here(), SECOND);
        assert!(
            matches!(outcome, RunOutcome::TimedOut { .. }),
            "{outcome:?}"
        );
        assert!(
            start.elapsed() < 5 * SECOND,
            "the runner waited for the killed process"
        );
    }

    #[test]
    fn test_missing_program() {
        let outcome = ProcessRunner::default().run("cyore-no-such-program", &[], &here(), SECOND);
        assert!(
            matches!(outcome, RunOutcome::FailedToStart(ref m) if m.contains("could not start"))
        );
    }

    #[test]
    fn test_output_is_capped() {
        let path = std::env::temp_dir().join(format!("cyore-runner-{}.txt", std::process::id()));
        let lines: Vec<String> = (1..=500).map(|i| format!("line {i}")).collect();
        std::fs::write(&path, lines.join("\n")).unwrap();
        let runner = ProcessRunner {
            max_lines: 10,
            max_bytes: 64 * 1024,
        };
        let cat = cmd(&format!("cat {}", path.display()));
        let outcome = runner.run(&cat.program, &cat.args, &here(), 5 * SECOND);
        std::fs::remove_file(&path).ok();
        match outcome {
            RunOutcome::Finished { stdout, .. } => {
                assert_eq!(stdout.text.lines().count(), 10);
                assert_eq!(stdout.omitted_lines, 490);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn test_byte_cap_and_invalid_utf8() {
        let capped = cap(&[b'a', 0xff, b'\n', b'b'], true, 10);
        assert_eq!(capped.text, "a\u{fffd}\nb\n");
        assert!(capped.truncated_bytes);
    }

    #[test]
    fn test_builtin_runs_in_process() {
        // `portscan` is not a program on PATH; it only works because it is built in.
        let scan = cmd("portscan localhost");
        let outcome = ProcessRunner::default().run(&scan.program, &scan.args, &here(), 30 * SECOND);
        match outcome {
            RunOutcome::Finished {
                code: Some(0),
                stdout,
                ..
            } => assert!(
                stdout.text.starts_with("Scanning localhost"),
                "{}",
                stdout.text
            ),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn test_builtin_output_is_capped() {
        let runner = ProcessRunner {
            max_lines: 2,
            max_bytes: 1024,
        };
        let captured = runner.cap_text("ls", "a\nb\nc\nd\n".to_string());
        assert_eq!(captured.text, "a\nb\n");
        assert_eq!(captured.omitted_lines, 2);
        let captured = runner.cap_text("ls", "x".repeat(2000));
        assert!(captured.truncated_bytes);
    }
}
