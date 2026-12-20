// Built-in programs: small network tools Cyore implements itself, so they need no external
// program (native-recon-tools). They are named like commands (`portscan 192.168.1.10`), pass
// through `safety::check` like every command, and run only after the user's "y". The runner
// calls `run` instead of starting a process.
//
// Standard library only: `std::net` for TCP, `std::thread` for doing many probes at once.
// `folders` and `packages` (improve-research-and-basics) only read folder listings and package
// records on disk; `readtext` (add-document-reading) only reads one file.

pub mod beewave;
pub mod folders;
pub mod netscan;
pub mod packages;
pub mod ports;
pub mod portscan;
pub mod readtext;
pub mod whois;

use std::time::{Duration, Instant};

/// What a built-in printed and how it ended, like a finished process.
#[derive(Debug, Clone, PartialEq)]
pub struct Output {
    /// 0 = success, like a process exit status.
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl Output {
    fn ok(stdout: String) -> Self {
        Output {
            code: 0,
            stdout,
            stderr: String::new(),
        }
    }

    fn failed(stderr: String) -> Self {
        Output {
            code: 1,
            stdout: String::new(),
            stderr,
        }
    }
}

/// Run `program` if it is a built-in (`None` otherwise, so the runner starts a process).
/// The arguments have already passed `safety::check`; each built-in still parses them
/// defensively and fails with a message rather than panicking.
pub fn run(
    program: &str,
    args: &[String],
    cwd: &std::path::Path,
    deadline: Instant,
) -> Option<Output> {
    let wrong = || {
        Some(Output::failed(format!(
            "{program}: expected one target{}",
            if program == "portscan" {
                " and, optionally, a port list"
            } else {
                ""
            }
        )))
    };
    match (program, args) {
        ("portscan", [target]) => Some(portscan::run(target, None, deadline)),
        ("portscan", [target, ports]) => Some(portscan::run(target, Some(ports), deadline)),
        ("netscan", [target]) => Some(netscan::run(target, deadline)),
        ("whois", [name]) => Some(whois::run(name, deadline)),
        // `beewave` with no argument reads the default device; with one, that serial device.
        ("beewave", []) => Some(beewave::run("/dev/ttyACM0", deadline)),
        ("beewave", [device]) => Some(beewave::run(device, deadline)),
        ("folders", []) => Some(folders::run(None, cwd, deadline)),
        ("folders", [dir]) => Some(folders::run(Some(dir), cwd, deadline)),
        ("packages", []) => Some(packages::run()),
        ("readtext", [file]) => Some(readtext::run(file, cwd)),
        ("readtext", _) => Some(Output::failed("readtext: expected one file".to_string())),
        ("folders" | "packages", _) => Some(Output::failed(format!(
            "{program}: {}",
            if program == "folders" {
                "expected at most one folder"
            } else {
                "takes no argument"
            }
        ))),
        ("portscan" | "netscan" | "whois" | "beewave", _) => wrong(),
        _ => None,
    }
}

/// Time left before `deadline`, or `None` if it has passed.
fn time_left(deadline: Instant) -> Option<Duration> {
    deadline
        .checked_duration_since(Instant::now())
        .filter(|left| !left.is_zero())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_only_builtins_are_run() {
        let later = Instant::now() + Duration::from_secs(5);
        let here = std::path::Path::new(".");
        assert_eq!(run("ls", &["-la".to_string()], here, later), None);
        let out = run("packages", &["x".to_string()], here, later).unwrap();
        assert!(out.stderr.contains("takes no argument"));
        let out = run("portscan", &[], here, later).unwrap();
        assert_eq!(out.code, 1);
        assert!(out.stderr.contains("expected one target"));
    }

    #[test]
    fn test_time_left() {
        assert!(time_left(Instant::now() + Duration::from_secs(5)).is_some());
        assert!(time_left(Instant::now()).is_none());
    }
}
