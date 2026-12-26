// `cyore --version` and `cyore upgrade` (add-easy-install).
//
// Upgrading reuses the installer instead of adding an HTTP library to Cyore (minimal footprint):
//   1. download the latest release's install script (install.sh, or install.ps1 on Windows),
//      which the release workflow stamps with that release's version;
//   2. compare that version with this binary's; stop if it is not newer;
//   3. say what will happen and ask y, like every command Cyore runs;
//   4. run the script for this binary's folder. The script checks the archive against the
//      release's SHA256SUMS.txt before replacing anything.
// This is a command-line subcommand, not a request: the model and the safety check (which
// guard what Cyore runs *for* you) are not involved, but the human-in-the-loop rule is kept.

use std::cmp::Ordering;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

/// This build's version, from the workspace's Cargo.toml (release tags are `v` + this).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

const RELEASES: &str = "https://github.com/anonto42/cyore_ai/releases";

/// The version stamped into an install script by the release workflow: the line
/// `STAMPED_VERSION="X.Y.Z"` (install.sh) or `$StampedVersion = "X.Y.Z"` (install.ps1).
/// `None` for an unstamped copy (empty value).
pub fn stamped_version(script: &str) -> Option<String> {
    script.lines().find_map(|line| {
        let line = line.trim();
        let rest = line
            .strip_prefix("STAMPED_VERSION=")
            .or_else(|| line.strip_prefix("$StampedVersion = "))?;
        let version = rest.trim().trim_matches('"').trim_start_matches('v');
        (!version.is_empty()).then(|| version.to_string())
    })
}

/// Compare two `X.Y.Z` versions by their numbers (a missing or non-numeric part counts as 0).
pub fn compare(a: &str, b: &str) -> Ordering {
    let parts = |v: &str| -> Vec<u64> {
        v.trim_start_matches('v')
            .split(['.', '-'])
            .take(3)
            .map(|p| p.parse().unwrap_or(0))
            .collect()
    };
    parts(a).cmp(&parts(b))
}

/// A binary built from source runs from a cargo `target/` folder: upgrading it with a release
/// would surprise its owner, who updates with git instead.
pub fn is_source_build(exe: &Path) -> bool {
    exe.components().any(|c| c.as_os_str() == "target")
}

/// What `cyore upgrade` should do, decided from the versions alone (tested).
#[derive(Debug, PartialEq)]
pub enum Plan {
    UpToDate,
    /// This build is newer than the latest release (a development build).
    Newer,
    Upgrade {
        from: String,
        to: String,
    },
}

pub fn plan(current: &str, latest: &str) -> Plan {
    match compare(current, latest) {
        Ordering::Equal => Plan::UpToDate,
        Ordering::Greater => Plan::Newer,
        Ordering::Less => Plan::Upgrade {
            from: current.to_string(),
            to: latest.to_string(),
        },
    }
}

/// From the latest installer's text and the running version, the version worth advertising in the
/// update indicator (add-fullscreen-viewport), or `None` when the installer is unstamped or not
/// newer. The pure part of `check_latest`, so it is unit-tested without a network.
pub fn newer_version(latest_script: &str, current: &str) -> Option<String> {
    let latest = stamped_version(latest_script)?;
    (compare(&latest, current) == Ordering::Greater).then_some(latest)
}

/// Ask GitHub for the latest release, for the startup update indicator. Returns the latest version
/// when it is newer than this build, otherwise `None`. Silent on every failure (offline, no curl, a
/// source build), so the indicator simply stays off. Makes one request (the stamped installer) and
/// sends no personal data. Meant to run on a background thread so startup never blocks.
pub fn check_latest() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    if is_source_build(&exe) {
        return None; // a development build updates with git, not a release
    }
    let releases = std::env::var("CYORE_RELEASE_URL").unwrap_or_else(|_| RELEASES.to_string());
    let script_name = if cfg!(windows) {
        "install.ps1"
    } else {
        "install.sh"
    };
    let temp = std::env::temp_dir().join(format!("cyore-check-{}", std::process::id()));
    std::fs::create_dir_all(&temp).ok()?;
    let script = temp.join(script_name);
    let url = format!("{releases}/latest/download/{script_name}");
    let result = download(&url, &script).ok().and_then(|()| {
        let text = std::fs::read_to_string(&script).ok()?;
        newer_version(&text, VERSION)
    });
    let _ = std::fs::remove_dir_all(&temp);
    result
}

/// Download `url` to `file` with the system's own tools: curl (or wget), or PowerShell on
/// Windows.
fn download(url: &str, file: &Path) -> Result<(), String> {
    let status = if cfg!(windows) {
        Command::new("powershell")
            .args(["-NoProfile", "-Command"])
            .arg(format!(
                "[Net.ServicePointManager]::SecurityProtocol = 'Tls12'; Invoke-WebRequest -UseBasicParsing -Uri '{url}' -OutFile '{}'",
                file.display()
            ))
            .status()
    } else {
        Command::new("curl")
            .args(["-fsSL", "--retry", "2", "-o"])
            .arg(file)
            .arg(url)
            .status()
            .or_else(|_| {
                Command::new("wget")
                    .args(["-q", "-O"])
                    .arg(file)
                    .arg(url)
                    .status()
            })
    };
    match status {
        Ok(s) if s.success() => Ok(()),
        Ok(_) => Err(format!("could not download {url}")),
        Err(_) => Err(if cfg!(windows) {
            "PowerShell is needed to download the update".to_string()
        } else {
            "curl or wget is needed to download the update".to_string()
        }),
    }
}

/// `cyore upgrade`. `input` gives the y/n answer; `out` gets the messages.
pub fn run(input: &mut dyn BufRead, out: &mut dyn Write) -> Result<(), String> {
    let io = |e: std::io::Error| e.to_string();
    let exe = std::env::current_exe().map_err(|e| format!("cannot find this program: {e}"))?;
    if is_source_build(&exe) {
        writeln!(
            out,
            "This cyore was built from source ({}). Update it with: git pull && make release (or make install).",
            exe.display()
        )
        .map_err(io)?;
        return Ok(());
    }
    let dir = exe
        .parent()
        .map(Path::to_path_buf)
        .ok_or("cannot find this program's folder")?;
    // CYORE_RELEASE_URL points at a fake release in tests (file://), as for install.sh.
    let releases = std::env::var("CYORE_RELEASE_URL").unwrap_or_else(|_| RELEASES.to_string());
    let script_name = if cfg!(windows) {
        "install.ps1"
    } else {
        "install.sh"
    };
    let temp = std::env::temp_dir().join(format!("cyore-upgrade-{}", std::process::id()));
    std::fs::create_dir_all(&temp).map_err(io)?;
    let script: PathBuf = temp.join(script_name);
    let result = (|| {
        writeln!(out, "Checking the latest Cyore release...").map_err(io)?;
        download(
            &format!("{releases}/latest/download/{script_name}"),
            &script,
        )?;
        let text = std::fs::read_to_string(&script).map_err(io)?;
        let latest =
            stamped_version(&text).ok_or("the latest release's installer has no version in it")?;
        let (from, to) = match plan(VERSION, &latest) {
            Plan::UpToDate => {
                writeln!(out, "Cyore {VERSION} is the latest version: up to date.").map_err(io)?;
                return Ok(());
            }
            Plan::Newer => {
                writeln!(
                    out,
                    "This Cyore ({VERSION}) is newer than the latest release ({latest}): nothing to do."
                )
                .map_err(io)?;
                return Ok(());
            }
            Plan::Upgrade { from, to } => (from, to),
        };
        writeln!(
            out,
            "Cyore {to} is available (you have {from}).\nI will run the {to} installer ({script_name}) for {}: it downloads the release, checks it against SHA256SUMS.txt, and replaces {} only if the checksum matches. It also downloads Cyore's language model if it is not here yet (about 560 MB, once), unless you said no to it before. Your shortcuts and learned tools are kept.",
            dir.display(),
            exe.display()
        )
        .map_err(io)?;
        write!(out, "Upgrade to {to}? (y/n) ").map_err(io)?;
        out.flush().map_err(io)?;
        let mut answer = String::new();
        input.read_line(&mut answer).map_err(io)?;
        if !matches!(answer.trim().to_ascii_lowercase().as_str(), "y" | "yes") {
            writeln!(out, "Not upgraded.").map_err(io)?;
            return Ok(());
        }
        let status = if cfg!(windows) {
            Command::new("powershell")
                .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
                .arg(&script)
                .args(["-Version", &to, "-Dir"])
                .arg(&dir)
                .arg("-NoModifyPath")
                .status()
        } else {
            Command::new("sh")
                .arg(&script)
                .args(["--version", &to, "--dir"])
                .arg(&dir)
                .arg("--no-modify-path")
                .status()
        }
        .map_err(|e| format!("could not run the installer: {e}"))?;
        if status.success() {
            Ok(())
        } else {
            Err("the installer did not finish: Cyore was not changed".to_string())
        }
    })();
    let _ = std::fs::remove_dir_all(&temp);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stamped_version() {
        assert_eq!(
            stamped_version("#!/bin/sh\nSTAMPED_VERSION=\"0.10.0\"\n").as_deref(),
            Some("0.10.0")
        );
        assert_eq!(
            stamped_version("$StampedVersion = \"v1.2.3\"\r\n").as_deref(),
            Some("1.2.3")
        );
        assert_eq!(stamped_version("STAMPED_VERSION=\"\"\n"), None);
        assert_eq!(stamped_version("echo hi"), None);
        // The repository's own scripts are unstamped.
        assert_eq!(stamped_version(include_str!("../../install.sh")), None);
        assert_eq!(stamped_version(include_str!("../../install.ps1")), None);
    }

    #[test]
    fn test_compare_and_plan() {
        assert_eq!(compare("0.9.0", "0.10.0"), Ordering::Less);
        assert_eq!(compare("v1.0.0", "1.0.0"), Ordering::Equal);
        assert_eq!(compare("1.2.10", "1.2.9"), Ordering::Greater);
        assert_eq!(plan("0.9.0", "0.9.0"), Plan::UpToDate);
        assert_eq!(plan("1.0.0", "0.9.0"), Plan::Newer);
        assert_eq!(
            plan("0.9.0", "0.10.0"),
            Plan::Upgrade {
                from: "0.9.0".into(),
                to: "0.10.0".into()
            }
        );
    }

    #[test]
    fn test_newer_version_for_indicator() {
        let script = |v: &str| format!("#!/bin/sh\nSTAMPED_VERSION=\"{v}\"\n");
        // Newer release → advertise it.
        assert_eq!(
            newer_version(&script("0.11.0"), "0.10.1").as_deref(),
            Some("0.11.0")
        );
        // Same or older → nothing.
        assert_eq!(newer_version(&script("0.10.1"), "0.10.1"), None);
        assert_eq!(newer_version(&script("0.9.0"), "0.10.1"), None);
        // Unstamped installer → nothing.
        assert_eq!(
            newer_version("#!/bin/sh\nSTAMPED_VERSION=\"\"\n", "0.10.1"),
            None
        );
    }

    #[test]
    fn test_source_build() {
        assert!(is_source_build(Path::new(
            "/home/u/cyore-ai/target/release/cyore"
        )));
        assert!(!is_source_build(Path::new("/home/u/.cyore/bin/cyore")));
    }
}
