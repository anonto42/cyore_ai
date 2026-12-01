// Windows equivalents of the model's Unix commands (add-windows-commands).
//
// The model only knows Unix tools (`ip addr`, `ps aux`, …). On Windows the agent translates a
// proposed command to a real Windows program that answers the same question, *before* the
// safety check, so the Windows command is what gets checked, shown and confirmed. Commands that
// only exist as `cmd` built-ins (`dir`, `type`, `date`, …) would need a shell, which Cyore never
// uses, so those are reported as unavailable instead of failing to start.
//
// The safety check has a strict argument rule for every Windows program used here (safety.rs),
// because several of them can change things (`ipconfig /release`, `route delete`, `certutil
// -urlcache` downloads files).

use crate::safety::ARG_SPACE;

#[derive(Debug, Clone, PartialEq)]
pub enum Translation {
    /// The same command works on Windows (`hostname`, `whoami`, `git …`).
    Same,
    /// Use this command instead; the note (if any) says what differs.
    To(String, Option<&'static str>),
    /// No Windows program does this without a shell.
    Unavailable,
}

/// The Windows form of a proposed command.
pub fn translate(command: &str) -> Translation {
    use Translation::*;
    let words: Vec<&str> = command.split_whitespace().collect();
    match words.as_slice() {
        ["hostname"] | ["whoami"] => Same,
        ["git", ..] => Same,
        // Cyore's own programs (port scan, device scan, whois) are Rust code inside cyore: they
        // run the same on Windows. Cargo and Lightpanda are the same programs on Windows too.
        [program, ..] if crate::safety::BUILTINS.contains(program) => Same,
        ["cargo", ..] | ["lightpanda", ..] => Same,
        ["ip", "addr"] => To("ipconfig /all".into(), None),
        ["ip", "route"] => To("route print".into(), None),
        ["ss", "-tuln"] => To("netstat -an".into(), None),
        ["ps", "aux"] => To("tasklist".into(), None),
        ["ps", "aux", sort] if sort.starts_with("--sort=") => {
            To("tasklist".into(), Some("Windows: not sorted"))
        }
        ["pgrep", "-a", name] => To(
            format!("tasklist /fi IMAGENAME{ARG_SPACE}eq{ARG_SPACE}{name}*"),
            None,
        ),
        ["ping", "-c", count, host] => To(format!("ping -n {count} {host}"), None),
        ["getent", "hosts", host] => To(format!("nslookup {host}"), None),
        ["which", program] => To(format!("where {program}"), None),
        ["uname", "-a"] => To("systeminfo".into(), None),
        ["sha256sum", file] => To(format!("certutil -hashfile {file} SHA256"), None),
        ["grep", "-rn", text, dir] => To(
            format!(
                "findstr /s /n {text} {}\\*",
                dir.trim_end_matches(['/', '\\'])
            ),
            None,
        ),
        _ => Unavailable,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::safety::check;
    use std::collections::BTreeMap;

    fn to(command: &str) -> String {
        match translate(command) {
            Translation::To(c, _) => c,
            other => panic!("{command}: {other:?}"),
        }
    }

    /// Built-ins, cargo and lightpanda are not translated: they exist as they are on Windows.
    /// (cp and mv have no Windows program without a shell: `copy` and `move` are cmd built-ins.)
    #[test]
    fn test_same_on_windows() {
        for command in [
            "portscan localhost",
            "netscan 192.168.1.0/24",
            "whois example.com",
            "cargo build --release",
            "lightpanda fetch https://example.com",
        ] {
            assert_eq!(translate(command), Translation::Same, "{command}");
        }
        assert_eq!(translate("cp -n -v a b"), Translation::Unavailable);
    }

    #[test]
    fn test_table() {
        assert_eq!(to("ip addr"), "ipconfig /all");
        assert_eq!(to("ip route"), "route print");
        assert_eq!(to("ss -tuln"), "netstat -an");
        assert_eq!(to("ps aux"), "tasklist");
        assert_eq!(
            translate("ps aux --sort=-%cpu"),
            Translation::To("tasklist".into(), Some("Windows: not sorted"))
        );
        assert_eq!(
            to("pgrep -a spotify"),
            format!("tasklist /fi IMAGENAME{ARG_SPACE}eq{ARG_SPACE}spotify*")
        );
        assert_eq!(to("ping -c 4 example.com"), "ping -n 4 example.com");
        assert_eq!(to("getent hosts example.com"), "nslookup example.com");
        assert_eq!(to("which git"), "where git");
        assert_eq!(to("uname -a"), "systeminfo");
        assert_eq!(
            to("sha256sum notes.txt"),
            "certutil -hashfile notes.txt SHA256"
        );
        assert_eq!(to("grep -rn TODO src"), "findstr /s /n TODO src\\*");
        assert_eq!(to("grep -rn TODO ."), "findstr /s /n TODO .\\*");
        for same in [
            "hostname",
            "whoami",
            "git status",
            "git log --oneline -n 10",
        ] {
            assert_eq!(translate(same), Translation::Same, "{same}");
        }
        for missing in [
            "ls -la",
            "df -h",
            "free -h",
            "date",
            "cat notes.txt",
            "uptime",
        ] {
            assert_eq!(translate(missing), Translation::Unavailable, "{missing}");
        }
    }

    /// Every translation must pass the safety check (the argument rules allow exactly these).
    #[test]
    fn test_translations_pass_safety() {
        for unix in [
            "ip addr",
            "ip route",
            "ss -tuln",
            "ps aux",
            "ps aux --sort=-%mem",
            "pgrep -a spotify",
            "ping -c 4 example.com",
            "getent hosts example.com",
            "which git",
            "uname -a",
            "sha256sum notes.txt",
            "grep -rn TODO src",
        ] {
            let windows = to(unix);
            if let Err(e) = check(&windows, &BTreeMap::new(), None) {
                panic!("{unix} → {windows}: {e}");
            }
        }
    }
}
