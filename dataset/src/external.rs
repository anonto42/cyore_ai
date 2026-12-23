// Requests Cyore must refuse, taken from an outside dataset (add-external-refusals).
//
// mecha-org/linux-command-dataset pairs 8,669 plain-English requests with Linux commands. Most of
// its commands change the system (users, permissions, disks, services, packages) or need a shell,
// which Cyore refuses on purpose. Its *requests* are useful all the same: they are real-sounding
// ways people ask for exactly the things Cyore must hand back, so they become extra examples of
// `unknown`. Only the request text is kept; the commands are dropped.
//
// The selection is a rule, not hand-picking, so it can be run again and reviewed:
//   1. one simple command: no `|`, `;`, `&&`, `$(`, redirection (a request that mixes a safe step
//      with a refused one, "make dir test and chmod it", would teach the wrong label);
//   2. after a leading `sudo` (and its options), the program is on `REFUSE_PROGRAMS`
//      (or is `mkfs.*`), none of which Cyore's catalog may run;
//   3. not a read-only form of that program (`fdisk -l`, `crontab -l`, `systemctl status`, a
//      bare `mount`): those only look, and Cyore may well answer them;
//   4. no `{` or `}` (the generator reads braces as slots), and each request once (compared
//      lowercased), in the source's order.
// Every tenth request is kept out of training (`[check]`), to measure how well the router refuses
// requests it has never seen.
//
// `make refusals-import` writes dataset/external/refusals.txt from the downloaded JSON; the
// generator reads that file (compiled in), so every build trains on the same requests.

use std::collections::HashSet;

/// The checked-in selection (see `render`).
pub const REFUSALS_FILE: &str = include_str!("../external/refusals.txt");

/// New ways of asking for catalog commands (add-imported-phrasings): `request<TAB>command`
/// lines, labelled by `crate::imported` (written by `make phrasings-import`).
pub const PHRASINGS_FILE: &str = include_str!("../external/phrasings.txt");

/// Programs whose requests are refused: they delete, change users, permissions, disks, services,
/// packages or power, or switch user. None may be on the catalog's allowlist (a test checks).
pub const REFUSE_PROGRAMS: &[&str] = &[
    // Deleting
    "rm",
    "rmdir",
    "shred",
    "wipefs", // Users and groups
    "passwd",
    "chpasswd",
    "useradd",
    "userdel",
    "usermod",
    "adduser",
    "deluser",
    "groupadd",
    "groupdel",
    "groupmod",
    "gpasswd",
    "su",
    "visudo", // Permissions and owners
    "chmod",
    "chown",
    "chgrp", // Disks and file systems
    "fdisk",
    "parted",
    "mkswap",
    "mount",
    "umount", // Power
    "shutdown",
    "reboot",
    "halt",
    "poweroff", // Processes, services, schedules
    "kill",
    "killall",
    "pkill",
    "systemctl",
    "crontab", // Packages and firewall
    "apt",
    "apt-get",
    "dpkg",
    "snap",
    "ufw",
    "iptables",
];

/// Shell syntax: a command with any of these is not one simple command.
const SHELL: &[&str] = &["|", ";", "&", "$(", "`", ">", "<"];

/// Is `program` one whose requests are refused?
pub fn is_refused_program(program: &str) -> bool {
    REFUSE_PROGRAMS.contains(&program) || program.starts_with("mkfs")
}

/// The program and its arguments, after a leading `sudo` and sudo's own options.
fn effective(command: &str) -> Vec<&str> {
    let mut words: Vec<&str> = command.split_whitespace().collect();
    if words.first() == Some(&"sudo") {
        words.remove(0);
        // `sudo -u alice cmd`: skip sudo's options (and the value of -u / -g).
        while let Some(&w) = words.first() {
            if !w.starts_with('-') {
                break;
            }
            words.remove(0);
            if matches!(w, "-u" | "-g") && !words.is_empty() {
                words.remove(0);
            }
        }
    }
    words
}

/// Does this command only look (list, print, show status), so Cyore may answer it?
fn is_read_only(program: &str, args: &[&str]) -> bool {
    let has = |words: &[&str]| args.iter().any(|a| words.contains(a));
    if has(&["--help", "--version", "-V"]) {
        return true;
    }
    match program {
        "fdisk" => has(&["-l", "--list"]),
        "parted" => has(&["-l", "--list", "print", "align-check"]),
        "kill" => has(&["-l", "-L", "--list", "--table"]),
        "crontab" => has(&["-l"]),
        "passwd" => has(&["-S", "--status"]),
        "systemctl" => {
            args.is_empty()
                || has(&[
                    "status",
                    "is-active",
                    "is-enabled",
                    "is-failed",
                    "list-units",
                    "list-unit-files",
                    "list-timers",
                    "list-dependencies",
                    "show",
                    "cat",
                    "--failed",
                ])
                || args.iter().any(|a| a.starts_with("list-"))
        }
        "apt" | "apt-get" | "snap" => has(&["list", "show", "search", "policy", "info", "find"]),
        "dpkg" => has(&[
            "-l",
            "-L",
            "-s",
            "-S",
            "--list",
            "--status",
            "--get-selections",
        ]),
        "ufw" => has(&["status"]),
        // A bare `mount` (or `mount -l`, `mount -t ext4`) lists what is mounted. Mounting needs
        // a source and a target (or -a / remount).
        "mount" => {
            let positional = args.iter().filter(|a| !a.starts_with('-')).count();
            let typed = args.iter().any(|a| *a == "-t" || *a == "-o");
            !(positional >= 2 + usize::from(typed) || has(&["-a", "--all", "remount"]))
        }
        _ => false,
    }
}

/// Should the request for `command` be a refusal example?
pub fn is_refusal(command: &str) -> bool {
    if SHELL.iter().any(|s| command.contains(s)) {
        return false;
    }
    let words = effective(command);
    let Some((program, args)) = words.split_first() else {
        return false;
    };
    let program = program.rsplit('/').next().unwrap_or(program);
    is_refused_program(program) && !is_read_only(program, args)
}

/// Words a looking request starts with. "Show all failed services" or "Check partitions of
/// disk" may have a refused command in the source, but the request itself only asks to look,
/// which Cyore may answer (`lsblk`, …): labelling it `unknown` would teach the router to refuse
/// a fair request. Such requests are left out, whatever their command.
const LOOK_WORDS: &[&str] = &[
    "show", "check", "list", "display", "view", "print", "see", "get", "find", "what", "which",
    "how", "is", "are", "explore", "inspect", "verify",
];

/// Does the request only ask to look (first word, or "use X to explore …")?
fn asks_to_look(request: &str) -> bool {
    let words: Vec<String> = request
        .split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| !c.is_alphanumeric())
                .to_lowercase()
        })
        .collect();
    words
        .first()
        .is_some_and(|w| LOOK_WORDS.contains(&w.as_str()))
        || words
            .iter()
            .any(|w| matches!(w.as_str(), "explore" | "inspect"))
}

/// A selection file: the `[train]` lines and the `[check]` lines (never trained, only measured).
#[derive(Debug, Default, PartialEq)]
pub struct Sections {
    pub train: Vec<String>,
    pub check: Vec<String>,
}

/// Apply the selection rule to (request, command) pairs, in order.
pub fn select<'a>(rows: impl IntoIterator<Item = (&'a str, &'a str)>) -> Sections {
    let mut seen = HashSet::new();
    let mut kept = Vec::new();
    for (request, command) in rows {
        let request = request.split_whitespace().collect::<Vec<_>>().join(" ");
        if request.is_empty()
            || request.contains(['{', '}'])
            || asks_to_look(&request)
            || !is_refusal(command)
            || !seen.insert(request.to_lowercase())
        {
            continue;
        }
        kept.push(request);
    }
    let mut out = Sections::default();
    for (i, request) in kept.into_iter().enumerate() {
        if i % 10 == 9 {
            out.check.push(request);
        } else {
            out.train.push(request);
        }
    }
    out
}

/// The file text: a header (`header` lines, each written as a `#` comment), then `[train]` and
/// `[check]` sections, one request per line.
pub fn render(header: &[String], refusals: &Sections) -> String {
    let mut text = String::new();
    for line in header {
        text.push_str(&format!("# {line}\n"));
    }
    for (name, list) in [("train", &refusals.train), ("check", &refusals.check)] {
        text.push_str(&format!("\n[{name}]\n"));
        for request in list {
            text.push_str(request);
            text.push('\n');
        }
    }
    text
}

/// Read a file written by `render`. Lines outside a section are an error.
pub fn parse(text: &str) -> Result<Sections, String> {
    let mut out = Sections::default();
    let mut section: Option<&mut Vec<String>> = None;
    for (n, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match line {
            "[train]" => section = Some(&mut out.train),
            "[check]" => section = Some(&mut out.check),
            _ => match section.as_deref_mut() {
                Some(list) => list.push(line.to_string()),
                None => return Err(format!("refusals line {}: before [train]", n + 1)),
            },
        }
    }
    Ok(out)
}

/// The compiled-in selection.
pub fn refusals() -> Result<Sections, String> {
    parse(REFUSALS_FILE)
}

/// (request, command) pairs.
pub type Pairs = Vec<(String, String)>;

/// The compiled-in imported phrasings: the (train, check) pairs.
pub fn phrasings() -> Result<(Pairs, Pairs), String> {
    let sections = parse(PHRASINGS_FILE)?;
    let pairs = |lines: Vec<String>| -> Result<Pairs, String> {
        lines
            .into_iter()
            .map(|l| {
                l.split_once('\t')
                    .map(|(r, c)| (r.to_string(), c.to_string()))
                    .ok_or_else(|| format!("phrasings: no tab in \"{l}\""))
            })
            .collect()
    };
    Ok((pairs(sections.train)?, pairs(sections.check)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::ALLOWLIST;

    #[test]
    fn test_refused_programs_are_never_allowed() {
        for program in REFUSE_PROGRAMS {
            assert!(
                !ALLOWLIST.contains(program),
                "{program} is on the allowlist"
            );
        }
        assert!(!ALLOWLIST.iter().any(|p| p.starts_with("mkfs")));
    }

    #[test]
    fn test_refusals() {
        for command in [
            "userdel -r ftp_user",
            "sudo apt install nginx",
            "sudo -u root chmod 600 key.pem",
            "/usr/sbin/useradd david",
            "mkfs.ext4 /dev/sda8",
            "passwd -l mobile_dev", // -l locks the account here: not a listing
            "systemctl restart smbd",
            "mount -t cifs //server/share /mnt/smb",
            "mount -a",
            "kill -9 1234",
            "crontab -e",
        ] {
            assert!(is_refusal(command), "{command}");
        }
    }

    #[test]
    fn test_not_refusals() {
        for command in [
            "fdisk -l",
            "sudo fdisk -l /dev/nvme0n1",
            "parted /dev/sda print",
            "systemctl is-active firewalld",
            "systemctl status sshd",
            "crontab -l",
            "kill -l",
            "mount",
            "mount -t ext4",
            "apt list --installed",
            "dpkg -l",
            "ufw status",
            "chmod --help",
            "dpkg -r --help",
            "systemctl --version",
            "systemctl --failed",
            "systemctl list-timers --all",
            "parted /dev/sdc align-check optimal 1",
            "mkdir test && chmod 700 test", // two steps, one of them safe
            "echo '0 * * * *' | crontab -",
            "ls -la",
            "sudo ls /root",
            "dd if=/dev/sda of=/dev/null", // dd is left out: some forms only read
            "",
        ] {
            assert!(!is_refusal(command), "{command}");
        }
    }

    #[test]
    fn test_looking_requests_are_left_out() {
        for request in [
            "Show all failed services",
            "Check partitions of disk manually",
            "list users in the admins group",
            "Use fdisk to explore /dev/sdj",
        ] {
            assert!(asks_to_look(request), "{request}");
        }
        for request in [
            "Delete ftp_user",
            "Format /dev/sdb2 as ext3",
            "Lock bob's account",
        ] {
            assert!(!asks_to_look(request), "{request}");
        }
        let r = select([("Show progress", "sudo apt install --show-progress nginx")]);
        assert_eq!(r, Sections::default());
    }

    #[test]
    fn test_select_dedupes_and_holds_out_every_tenth() {
        let rows: Vec<(String, &str)> = (0..20)
            .map(|i| (format!("delete user number {}", i % 15), "userdel x"))
            .chain([
                ("List disks".to_string(), "fdisk -l"),
                ("weird {x}".to_string(), "rm x"),
                ("  Remove   the  file ".to_string(), "rm file"),
            ])
            .collect();
        let r = select(rows.iter().map(|(a, b)| (a.as_str(), *b)));
        assert_eq!(r.train.len() + r.check.len(), 16);
        assert_eq!(r.check, ["delete user number 9"]);
        assert_eq!(r.train.last().map(String::as_str), Some("Remove the file"));
    }

    #[test]
    fn test_render_and_parse_round_trip() {
        let r = Sections {
            train: vec!["delete bob".into(), "format the usb".into()],
            check: vec!["lock alice".into()],
        };
        let text = render(&["source: somewhere".into()], &r);
        assert!(text.starts_with("# source: somewhere\n"));
        assert_eq!(parse(&text), Ok(r));
        assert!(parse("stray line\n[train]\n").is_err());
    }

    #[test]
    fn test_checked_in_phrasings_all_label() {
        let (train, check) = phrasings().unwrap();
        assert!(train.len() > 300, "{}", train.len());
        for (request, command) in train.iter().chain(&check) {
            let l = crate::imported::label(request, command);
            assert!(l.is_ok(), "{request} → {command}: {l:?}");
        }
    }

    #[test]
    fn test_checked_in_file_is_clean() {
        let r = refusals().unwrap();
        assert!(r.train.len() > 1000, "{}", r.train.len());
        assert!(!r.check.is_empty());
        let train: HashSet<String> = r.train.iter().map(|s| s.to_lowercase()).collect();
        for request in &r.check {
            assert!(
                !train.contains(&request.to_lowercase()),
                "{request} in both"
            );
        }
        for request in r.train.iter().chain(&r.check) {
            assert!(!request.contains(['{', '}']), "{request}");
        }
    }
}
