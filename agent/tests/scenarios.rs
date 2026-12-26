// Scenario tests (add-scenarios): the real `cyore` binary, with its embedded router and the
// installed Qwen, on the
// cases in agent/scenarios/*.txt. Each case runs in a fresh, empty configuration (nothing
// learned, no notes), from a work folder with a few files, and checks what Cyore proposes or
// says. Run with `make scenarios` (it needs the trained models, so it is ignored by default).
//
// A case is one line:   <input> | <input> | …  =>  <check> && <check> …
//   inputs   what is typed, in order (requests and y/n answers); `\|` is a literal `|`
//   checks   runs <command>      that command is proposed:  ● Shell(<command>)
//            proposes <prefix>   a command starting with this is proposed
//            ran <text>          output of a command that ran contains <text> (⎿ lines)
//            says <text>         the output contains <text> (any case)
//            not <text>          the output does not contain <text> (any case)
//            nothing runs        nothing is proposed (no "Run this?")
//            steps <n>           the request became n steps ("Plan: n steps")
// A line starting with `?` is a known gap: reported, not failed. `#` starts a comment.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// How long one case may take (Qwen answers in a second or two; reading a manual is
/// the slowest step).
const TIMEOUT: Duration = Duration::from_secs(60);

struct Case {
    file: String,
    line: usize,
    inputs: Vec<String>,
    checks: Vec<String>,
    known_gap: bool,
}

fn parse(file: &str, text: &str) -> Vec<Case> {
    let mut cases = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (known_gap, line) = match line.strip_prefix('?') {
            Some(rest) => (true, rest.trim()),
            None => (false, line),
        };
        let (inputs, checks) = line
            .split_once("=>")
            .unwrap_or_else(|| panic!("{file}:{}: no `=>`", i + 1));
        let inputs = inputs
            .replace("\\|", "\u{0}")
            .split(" | ")
            .map(|s| s.trim().replace('\u{0}', "|"))
            .collect();
        let checks = checks.split("&&").map(|c| c.trim().to_string()).collect();
        cases.push(Case {
            file: file.to_string(),
            line: i + 1,
            inputs,
            checks,
            known_gap,
        });
    }
    cases
}

/// Stops unless the router in data/models/router is the one today's data trains: the one a
/// release builds. A router left from older data passed the scenarios before v0.14.0 while the
/// released one proposed `sha256sum notes.txt` for "print notes.txt". `make scenarios`
/// regenerates the data first, so a catalog change shows here too.
fn check_router_is_current() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let models = root.join("data/models/router");
    let retrain = "run `make router-train router-quantize`, then `make scenarios` again";
    let meta: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(models.join("meta.json")).expect("data/models/router/meta.json"),
    )
    .expect("meta.json is JSON");
    let trained_on = meta["training"]["data"].as_str().unwrap_or("");
    let today = intent::router::store::data_fingerprint(&root.join("data/commands"))
        .expect("data/commands");
    assert_eq!(
        trained_on, today,
        "the router was trained on other data than data/commands: {retrain}"
    );
    // The binary embeds the int8 file: it must come from this training.
    let modified = |f: &str| {
        std::fs::metadata(models.join(f))
            .unwrap()
            .modified()
            .unwrap()
    };
    assert!(
        modified("model-q8.bpk") >= modified("model.bpk"),
        "model-q8.bpk is older than model.bpk: {retrain}"
    );
}

/// A fresh folder under the system temp folder.
fn fresh_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir()
        .join(format!("cyore-scenarios-{}", std::process::id()))
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The work folder every case starts in: a few files and folders to ask about.
fn work_dir(root: &Path) -> PathBuf {
    let work = root.to_path_buf();
    std::fs::create_dir_all(work.join("src")).unwrap();
    std::fs::create_dir_all(work.join("logs")).unwrap();
    std::fs::write(work.join("notes.txt"), "one two\n\nthree\nTODO: four\n").unwrap();
    std::fs::write(work.join("data.json"), "{\"name\":\"cyore\",\"size\":3}\n").unwrap();
    std::fs::write(
        work.join("src/main.rs"),
        "fn main() {\n    // TODO: more\n}\n",
    )
    .unwrap();
    std::fs::write(
        work.join("logs/app.log"),
        "ok\nwarning: disk\nerror: none\n",
    )
    .unwrap();
    // An SSH log with a break-in after three guesses (add-log-reading).
    let ssh = |what: &str| format!("May  1 10:00:00 pc sshd[812]: {what} port 4000 ssh2\n");
    std::fs::write(
        work.join("logs/auth.log"),
        ssh("Failed password for root from 203.0.113.7").repeat(3)
            + &ssh("Accepted password for root from 203.0.113.7")
            + &ssh("Accepted publickey for ana from 192.168.1.4"),
    )
    .unwrap();
    // A small guide to read into the library (add-document-reading), in the shape of a book
    // of commands: two programs Cyore already runs, one it can learn (it only reads), and one
    // that downloads (never learned from a document).
    std::fs::write(work.join("guide.md"), GUIDE).unwrap();
    std::fs::write(
        work.join("guide.html"),
        "<html><head><title>Vim tips</title></head><body><h2>Saving</h2><p>Type :w to save the file and :q to quit the editor.</p><h2>Searching</h2><p>Type / and a word to search forward in the file.</p></body></html>",
    )
    .unwrap();
    work
}

const GUIDE: &str = "# Linux guide

A short guide written for Cyore's scenarios.

## 1. ls command
The ls command lists files and folders.
Syntax: ls [options] [directory]
• -a → shows hidden files, including those starting with a dot
Example:
ls -a src

Lists every file in src, hidden ones too.

## 2. du command
The du command shows how much disk space files use.
Syntax: du [options] [path]
• -s → displays only a total
• -h → shows sizes in human-readable units
Example:
du -sh logs

Shows the total size of logs in readable units.

## 3. traceroute command
The traceroute command tracks the path packets take to a host.
Syntax: traceroute [options] destination
• -n → prints numeric addresses without names
Example:
traceroute example.com

Displays each hop between your computer and example.com.

## 4. wget command
The wget command downloads files from the web.
Syntax: wget [options] url
• -c → resumes a partial download
Example:
wget https://example.com/file.zip

Downloads file.zip into the current folder.
";

/// Runs one case; the output.
fn run(case: &Case, n: usize, root: &Path) -> String {
    let config = root.join(format!("config-{n}"));
    std::fs::create_dir_all(&config).unwrap();
    let tmux = root.join(format!("tmux-{n}"));
    std::fs::create_dir_all(&tmux).unwrap();
    // Its own work folder: a case that saves a file must not change what another one lists.
    let work = work_dir(&root.join(format!("work-{n}")));
    let mut child = Command::new(env!("CARGO_BIN_EXE_cyore"))
        .current_dir(&work)
        .env("XDG_CONFIG_HOME", &config)
        // A private tmux server, never the owner's sessions.
        .env("TMUX_TMPDIR", &tmux)
        .env_remove("TMUX")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("cyore runs");
    let mut input = case.inputs.join("\n");
    input.push('\n');
    let mut stdin = child.stdin.take().unwrap();
    // Written from a thread: a long answer must not block on a full pipe.
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(input.as_bytes());
    });
    let started = Instant::now();
    loop {
        if child.try_wait().unwrap().is_some() {
            break;
        }
        if started.elapsed() > TIMEOUT {
            let _ = child.kill();
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let _ = writer.join();
    let output = child.wait_with_output().unwrap();
    // Stop the case's tmux server, if a case started one.
    let _ = Command::new("tmux")
        .env("TMUX_TMPDIR", &tmux)
        .env_remove("TMUX")
        .arg("kill-server")
        .stderr(Stdio::null())
        .status();
    let mut text = String::from_utf8_lossy(&output.stdout).to_string();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    if started.elapsed() > TIMEOUT {
        text.push_str("\n[timed out]");
    }
    text
}

/// The check that failed, if any.
fn failed_check(case: &Case, out: &str) -> Option<String> {
    let lower = out.to_lowercase();
    for check in &case.checks {
        let (word, arg) = check.split_once(' ').unwrap_or((check.as_str(), ""));
        let ok = match word {
            "runs" => out.contains(&format!("Shell({arg})")),
            "proposes" => out.contains(&format!("Shell({arg}")),
            "ran" => out
                .lines()
                .any(|l| (l.contains('⎿') || l.starts_with("     ")) && l.contains(arg)),
            "says" => lower.contains(&arg.to_lowercase()),
            "not" => !lower.contains(&arg.to_lowercase()),
            "nothing" => !out.contains("Run this?"),
            "steps" => out.contains(&format!("Plan: {arg} steps")),
            _ => panic!("{}:{}: unknown check `{check}`", case.file, case.line),
        };
        if !ok {
            return Some(check.clone());
        }
    }
    None
}

#[test]
#[ignore = "needs the trained models: run with `make scenarios`"]
fn scenarios() {
    check_router_is_current();
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("scenarios");
    let only = std::env::var("SCENARIOS").unwrap_or_default();
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "txt"))
        .filter(|p| only.is_empty() || p.to_string_lossy().contains(&only))
        .collect();
    files.sort();
    let mut cases = Vec::new();
    for file in &files {
        let name = file.file_stem().unwrap().to_string_lossy().to_string();
        cases.extend(parse(&name, &std::fs::read_to_string(file).unwrap()));
    }
    let root = fresh_dir("run");
    // Several cases at a time: each has its own configuration and tmux server.
    let threads = std::thread::available_parallelism()
        .map_or(4, |n| n.get())
        .min(8);
    let results: Vec<(usize, Option<String>, String)> = std::thread::scope(|s| {
        let chunks: Vec<Vec<(usize, &Case)>> = (0..threads)
            .map(|t| cases.iter().enumerate().skip(t).step_by(threads).collect())
            .collect();
        let handles: Vec<_> = chunks
            .into_iter()
            .map(|chunk| {
                let root = &root;
                s.spawn(move || {
                    chunk
                        .into_iter()
                        .map(|(n, case)| {
                            let out = run(case, n, root);
                            (n, failed_check(case, &out), out)
                        })
                        .collect::<Vec<_>>()
                })
            })
            .flat_map(|h| h.join().unwrap())
            .collect();
        let mut all = handles;
        all.sort_by_key(|r| r.0);
        all
    });
    // Per file: passed / cases, then every failure with the end of its output.
    let mut failures = 0;
    let mut gaps = 0;
    let mut report = String::new();
    for file in &files {
        let name = file.file_stem().unwrap().to_string_lossy().to_string();
        let mine: Vec<_> = results.iter().filter(|r| cases[r.0].file == name).collect();
        let passed = mine.iter().filter(|r| r.1.is_none()).count();
        report.push_str(&format!("{name:<14} {passed:>3}/{:<3}\n", mine.len()));
    }
    for (n, failed, out) in &results {
        let Some(check) = failed else { continue };
        let case = &cases[*n];
        // The start of the output and its end, where the checked answer usually is.
        let lines: Vec<&str> = out.lines().filter(|l| !l.starts_with("$time=")).collect();
        let tail: Vec<&str> = if lines.len() <= 16 {
            lines
        } else {
            let mut kept = lines[..4].to_vec();
            kept.push("…");
            kept.extend(&lines[lines.len() - 11..]);
            kept
        };
        let label = if case.known_gap {
            gaps += 1;
            "known gap"
        } else {
            failures += 1;
            "FAILED"
        };
        report.push_str(&format!(
            "\n{label} {}:{} `{}` — check `{check}`\n{}\n",
            case.file,
            case.line,
            case.inputs.join(" | "),
            tail.iter()
                .map(|l| format!("    {l}"))
                .collect::<Vec<_>>()
                .join("\n")
        ));
    }
    let passed = results.iter().filter(|r| r.1.is_none()).count();
    report.push_str(&format!(
        "\n{passed}/{} passed, {failures} failed, {gaps} known gaps\n",
        results.len()
    ));
    println!("{report}");
    let _ = std::fs::remove_dir_all(root.parent().unwrap());
    assert_eq!(failures, 0, "{failures} scenario(s) failed (see above)");
}
