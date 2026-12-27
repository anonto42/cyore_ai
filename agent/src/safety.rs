// Local unguarded test build (unsafe-local-testing branch).
// The allowlist, blocklist, per-program argument rules, shell-syntax tripwire,
// option-injection check, value-shape check, and CheckedCommand type-state wrapper
// have been removed here. Every command still passes through the `y` confirmation
// in the agent loop and runs via `std::process::Command` without a shell.
// Do NOT push or release this branch.

use std::collections::BTreeMap;
use std::fmt;
use std::net::Ipv4Addr;

/// Programs the agent may run. Owned here, not read from a data file, so a tampered dataset or
/// model cannot widen it. A test checks it covers every command in the dataset catalog.
pub const ALLOWLIST: &[&str] = &[
    "ls",
    "pwd",
    "cat",
    "head",
    "tail",
    "wc",
    "file",
    "stat",
    "sha256sum",
    "find",
    "grep",
    "du",
    "mkdir",
    "touch",
    "df",
    "free",
    "lsblk",
    "findmnt",
    "uname",
    "hostname",
    "uptime",
    "whoami",
    "date",
    "cal",
    "lscpu",
    "nproc",
    "ps",
    "pgrep",
    "who",
    "env",
    "printenv",
    "which",
    "ip",
    "ping",
    "ss",
    "getent",
    "git",
    // Inspection and defence tools found on Kali Linux (add-inspection-tools). strings,
    // hexdump, md5sum, readelf, last and id only read; the others can write or delete with some
    // options, so they have an exact-form rule: see `check_inspection`.
    "strings",
    "hexdump",
    "md5sum",
    "readelf",
    "last",
    "id",
    "exiftool",
    "binwalk",
    "lynis",
    "clamscan",
    // Offline search of a local Exploit-DB copy (add-searchsploit); only the search forms, never
    // the flags that open, copy or download an exploit file; see `check_searchsploit`.
    "searchsploit",
    // Copy and move, never overwriting: `-n` is always added; see `check_copy_move`.
    "cp",
    "mv",
    // Only the build-and-check subcommands; see `check_cargo`.
    "cargo",
    // Only with the exact arguments in `WEB_FLAGS` + one http(s) URL; see `check_lightpanda`.
    "lightpanda",
    // Reading one program's manual as plain text, to learn its commands (add-self-learning);
    // only `man -P cat <program>`, see `check_man`.
    "man",
    // Reading a document the owner names, to keep what it says (add-document-reading): only
    // `pdftotext -enc UTF-8 <file.pdf> -` and `unzip -p <file> <its text part>`, both printing to
    // the screen and writing nothing; see `check_document`.
    "pdftotext",
    "unzip",
    // Windows equivalents (windows.rs), each only in its exact read-only form; see
    // `check_windows`. Several can change things in other forms (`ipconfig /release`).
    "route",
    "ipconfig",
    "netstat",
    "tasklist",
    "systeminfo",
    "nslookup",
    "where",
    "certutil",
    "findstr",
];

/// Written in a command string for a space *inside* one argument (a quoted value such as
/// `"My Files"`; see quoting.rs). `check` splits on whitespace first and only then turns it back
/// into a space, so the value stays one argument. A private-use character: never typed by users.
pub const ARG_SPACE: char = '\u{E000}';

/// Programs Cyore implements itself (`agent/src/builtin/`). They are checked like any program,
/// with an argument rule each, and the runner runs them in-process instead of starting one.
/// - `portscan <address>`: TCP connect scan of 100 common ports (one private address).
/// - `netscan <range>`: which devices answer (one private address or CIDR /24–/32).
/// - `whois <domain>`: the public registration record (one plain domain name).
/// - `beewave [device]`: read a bounded snapshot of a BeeWave monitor's passive serial telemetry,
///   read-only (one `/dev/ttyACM*` / `/dev/ttyUSB*` path, default `/dev/ttyACM0`; add-device-tools).
/// - `readtext <file>`: print a text, Markdown or HTML file whole, for the document reader
///   (add-document-reading); it refuses a binary file.
pub const BUILTINS: &[&str] = &[
    "portscan", "netscan", "whois", "beewave", "folders", "packages", "readtext",
];

/// The only flags `lightpanda` may run with, in this order, followed by exactly one URL.
/// The web tool builds its commands from this list, so the tool and the rule cannot drift apart.
/// - `--obey-robots`: respect each site's robots.txt.
/// - `--block-private-networks`: no LAN, localhost or cloud-metadata addresses.
/// - `--fail-on-http-error`: a 404 becomes a non-zero exit status the agent reports.
/// - `--wait-ms 20000`: wait up to 20 s for the page (default 5 s). Lightpanda's connect timeout
///   is 8 s, so with the default a stuck IPv6 connection made it give up before falling back to
///   IPv4, and it printed an empty page. Stays below the agent's 30 s web timeout.
/// - `--dump markdown` + `--strip-mode …`: print readable text without menus and images.
/// - `--dump-max-bytes`: keep the output short enough to read.
///
/// Everything else (`serve`, `mcp`, `--cookie-jar` which writes a file, `--inject-script` which
/// runs code, other dump formats) is refused.
pub const WEB_FLAGS: &[&str] = &[
    "fetch",
    "--obey-robots",
    "--block-private-networks",
    "--fail-on-http-error",
    "--wait-ms",
    "20000",
    "--dump",
    "markdown",
    "--strip-mode",
    "clutter",
    "--strip-mode",
    "ui",
    "--strip-mode",
    "shell",
    // A page is read whole, up to the runner's limit (runner::WEB_MAX_BYTES, 512 KB), so a
    // report summarises all of it (add-official-sources; it was 20 KB).
    "--dump-max-bytes",
    "524288",
];

/// The Windows programs on the allowlist (windows.rs translates to them). Each is allowed only
/// in its exact read-only form (`check_windows`).
pub const WINDOWS_PROGRAMS: &[&str] = &[
    "route",
    "ipconfig",
    "netstat",
    "tasklist",
    "systeminfo",
    "nslookup",
    "where",
    "certutil",
    "findstr",
];

/// Always refused as a program, whatever the allowlist says (defence in depth).
pub(crate) const BLOCKED_PROGRAMS: &[&str] = &[
    "rm", "mkfs", "dd", "shutdown", "reboot", "halt", "poweroff", "sudo", "su",
];
/// Programs that can never be learned with `learn` (add-learn-tool), because a fixed form of
/// them still hands control to something Cyore cannot check: shells and interpreters (run any
/// code), privilege and program launchers (run another program), package managers (install and
/// run scripts as root), schedulers and service managers (run programs later, without a `y`),
/// and debuggers. The blocklist (`BLOCKED_PROGRAMS`) is never learnable either.
pub const NEVER_LEARN: &[&str] = &[
    // Cyore itself: it runs other programs (add-device-knowledge offers to learn installed
    // programs, and cyore is one).
    "cyore",
    // Shells.
    "sh",
    "bash",
    "zsh",
    "dash",
    "fish",
    "ksh",
    "csh",
    "tcsh",
    "busybox",
    "pwsh",
    "powershell",
    "cmd",
    // Interpreters.
    "python",
    "python2",
    "python3",
    "perl",
    "ruby",
    "node",
    "nodejs",
    "php",
    "lua",
    "tclsh",
    "awk",
    "gawk",
    "mawk",
    "osascript",
    "deno",
    "bun",
    // Privilege and program launchers.
    "doas",
    "pkexec",
    "runuser",
    "sudoedit",
    "env",
    "xargs",
    "nohup",
    "nice",
    "ionice",
    "timeout",
    "time",
    "watch",
    "setsid",
    "chroot",
    "unshare",
    "nsenter",
    "script",
    "expect",
    "exec",
    "eval",
    "parallel",
    "flock",
    "stdbuf",
    "taskset",
    "firejail",
    // Package managers and build runners (they run install scripts and recipes).
    "apt",
    "apt-get",
    "dpkg",
    "pip",
    "pip3",
    "pipx",
    "npm",
    "npx",
    "yarn",
    "pnpm",
    "snap",
    "flatpak",
    "brew",
    "dnf",
    "yum",
    "pacman",
    "zypper",
    "apk",
    "make",
    "gem",
    "go",
    // Schedulers and service managers.
    "systemctl",
    "service",
    "crontab",
    "at",
    "batch",
    "launchctl",
    // Debuggers and tracers (they start and control other programs).
    "gdb",
    "lldb",
    "strace",
    "ltrace",
];

/// Remote shells: what follows the destination is run on the other machine, where Cyore cannot
/// check it. A learned form of these may name at most one destination and no command.
pub const REMOTE_SHELLS: &[&str] = &["ssh", "rsh", "rlogin", "telnet", "mosh", "sshpass"];

/// Why `program` can never be learned, if it cannot (add-learn-tool).
pub fn not_learnable(program: &str) -> Option<String> {
    if !dataset::learned::is_tool_name(program) {
        return Some(format!(
            "`{program}` is not a plain program name (letters, digits, `._+-`, no path)"
        ));
    }
    if BLOCKED_PROGRAMS.contains(&program) || program.starts_with("mkfs.") {
        return Some(format!(
            "`{program}` is blocked: it can destroy data or stop the system"
        ));
    }
    if NEVER_LEARN.contains(&program) {
        return Some(format!(
            "`{program}` can run other programs or code that Cyore cannot check, so it can never be learned"
        ));
    }
    if ALLOWLIST.contains(&program) || BUILTINS.contains(&program) {
        return Some(format!(
            "Cyore already knows `{program}`: teach a shortcut for it instead"
        ));
    }
    None
}

/// Why a learned form (a command whose program is not on the allowlist) may not be used, if it
/// may not: the program is not learnable, or a remote shell form would run a command on the
/// other machine (more than one word that is not an option).
pub fn learned_form_problem(form: &str) -> Option<String> {
    let words: Vec<&str> = form.split_whitespace().collect();
    let (&program, args) = words.split_first()?;
    if let Some(why) = not_learnable(program) {
        return Some(why);
    }
    if REMOTE_SHELLS.contains(&program) && args.iter().filter(|a| !a.starts_with('-')).count() > 1 {
        return Some(format!(
            "a {program} form may name one destination and no command: a command after it would run on the other machine, where Cyore cannot check it"
        ));
    }
    // `-o ProxyCommand=…`, `-o LocalCommand=…` and another config file (`-F`) make ssh start a
    // local program of its own, outside the confirmed command.
    if REMOTE_SHELLS.contains(&program)
        && args
            .iter()
            .any(|a| a.starts_with("-o") || a.starts_with("-F"))
    {
        return Some(format!(
            "a {program} form may not use -o or -F: they can make {program} start other programs"
        ));
    }
    None
}

/// Why a command was refused.
#[derive(Debug, Clone, PartialEq)]
pub struct Refusal(pub String);

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A parsed program and argument list ready to pass to the runner.
/// Fields are public; there is no private-field type-state guard on this branch.
#[derive(Debug, Clone, PartialEq)]
pub struct CommandLine {
    pub program: String,
    pub args: Vec<String>,
}

/// The exact command line that will run, for showing to the user.
impl fmt::Display for CommandLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.program)?;
        for arg in &self.args {
            // An argument with a space (from a quoted value) is shown quoted, as typed.
            if arg.contains(' ') {
                write!(f, " \"{arg}\"")?;
            } else {
                write!(f, " {arg}")?;
            }
        }
        Ok(())
    }
}

/// Expand a leading `~` or `~/` to the home directory (no shell does it for us).
fn expand_home(arg: &str, home: Option<&str>) -> Result<String, Refusal> {
    let rest = match arg.strip_prefix('~') {
        Some(rest) if rest.is_empty() || rest.starts_with('/') => rest,
        _ => return Ok(arg.to_string()),
    };
    match home {
        Some(home) => Ok(format!("{home}{rest}")),
        None => Err(Refusal(format!(
            "cannot expand \"{arg}\": the HOME environment variable is not set"
        ))),
    }
}

/// Why `target` may not be scanned, or `None` if it may. Allowed: `localhost`, or a loopback or
/// private IPv4 address (127/8, 10/8, 172.16/12, 192.168/16), optionally as a CIDR range with a
/// prefix from 24 to 32 (at most 256 addresses). Cyore cannot check who owns a public address,
/// so it never scans one. Host names are refused too: the address behind a name can change
/// between this check and the scan.
pub fn private_target_problem(target: &str) -> Option<String> {
    if target == "localhost" {
        return None;
    }
    let (address, prefix) = match target.split_once('/') {
        Some((address, prefix)) => (address, Some(prefix)),
        None => (target, None),
    };
    let Ok(ip) = address.parse::<Ipv4Addr>() else {
        return Some(format!(
            "\"{target}\" is not an IPv4 address: use `localhost` or a private address such as 192.168.1.10 (host names are not scanned)"
        ));
    };
    if !(ip.is_loopback() || ip.is_private()) {
        return Some(format!(
            "{ip} is a public address: Cyore only scans loopback and private addresses (127.x, 10.x, 172.16–31.x, 192.168.x), because it cannot check who owns a public one"
        ));
    }
    if let Some(prefix) = prefix {
        // Every private block is at least a /16 and aligned, so a /24 or smaller range that
        // contains a private address lies wholly inside it.
        match prefix.parse::<u8>() {
            Ok(24..=32) => {}
            _ => {
                return Some(format!(
                    "the range /{prefix} is not allowed: the prefix must be 24 to 32 (at most 256 addresses)"
                ));
            }
        }
    }
    None
}

/// A plain DNS name such as `example.com`: dot-separated labels of letters, digits and `-`
/// (1–63 characters, not starting or ending with `-`), at least two labels, 253 characters at
/// most, and a top-level domain with a letter in it (so `10.0.0.1` is not a domain). It can
/// never be read as an option.
pub fn is_domain(name: &str) -> bool {
    let labels: Vec<&str> = name.split('.').collect();
    let tld_has_letter = labels
        .last()
        .is_some_and(|tld| tld.bytes().any(|b| b.is_ascii_alphabetic()));
    name.len() <= 253
        && labels.len() >= 2
        && tld_has_letter
        && labels.iter().all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
}

/// Most ports one `portscan` may try. Even if a firewall silently drops every probe, 1,024
/// ports at 32 at a time and 1 s each finish in about 32 s, well inside the scan time limit.
pub const MAX_SCAN_PORTS: usize = 1024;

/// Parse a port list such as `22`, `22,80,443`, `8000-8100` or `1-1024,3306` into ports
/// (sorted, no duplicates). Only digits, commas and dashes; each port 1–65535; at most
/// `MAX_SCAN_PORTS` ports in all.
pub fn parse_ports(spec: &str) -> Result<Vec<u16>, String> {
    let bad = || {
        format!(
            "\"{spec}\" is not a port list: use numbers 1-65535, commas and ranges, e.g. 22,80,8000-8100"
        )
    };
    if spec.is_empty()
        || !spec
            .bytes()
            .all(|b| b.is_ascii_digit() || b == b',' || b == b'-')
    {
        return Err(bad());
    }
    let mut ports = std::collections::BTreeSet::new();
    for part in spec.split(',') {
        let (low, high) = match part.split_once('-') {
            Some((low, high)) => (low, high),
            None => (part, part),
        };
        let low: u16 = low.parse().map_err(|_| bad())?;
        let high: u16 = high.parse().map_err(|_| bad())?;
        if low == 0 || low > high {
            return Err(bad());
        }
        // Count before collecting, so `1-65535` is refused without building a huge set.
        if ports.len() + usize::from(high - low) + 1 > MAX_SCAN_PORTS {
            return Err(format!(
                "\"{spec}\" is more than {MAX_SCAN_PORTS} ports; scan a smaller list or range"
            ));
        }
        ports.extend(low..=high);
    }
    Ok(ports.into_iter().collect())
}

/// A serial-device path `beewave` may read: `/dev/ttyACM<n>` or `/dev/ttyUSB<n>`, with `<n>` a run
/// of digits. Only these two USB-serial families, so the rule can never be widened into "read any
/// file under /dev" (block devices like `/dev/sda` are a blocked pattern anyway) or an arbitrary
/// path. No trailing text, no `..`, no option-looking argument.
pub fn is_serial_device(path: &str) -> bool {
    let digits = path
        .strip_prefix("/dev/ttyACM")
        .or_else(|| path.strip_prefix("/dev/ttyUSB"));
    matches!(digits, Some(n) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// Folders whose contents keep the system running. cp and mv may not write there or take from
/// there by an absolute path (`sudo` is blocked, so permissions protect the rest of them too).
const SYSTEM_DIRS: &[&str] = &[
    "/bin", "/boot", "/dev", "/etc", "/lib", "/lib32", "/lib64", "/proc", "/root", "/run", "/sbin",
    "/sys", "/usr", "/var",
];

/// Why Cyore may not write `path` (an absolute path, `~` already expanded), if it may not: the
/// root or a system folder (`SYSTEM_DIRS`).
pub fn system_path_problem(path: &str) -> Option<String> {
    let trimmed = path.trim_end_matches('/');
    let system = trimmed.is_empty()
        || SYSTEM_DIRS
            .iter()
            .any(|d| trimmed == *d || trimmed.starts_with(&format!("{d}/")));
    system.then(|| format!("`{path}` is the root or in a system folder"))
}

/// The members of a zipped document that hold its text: a Word file's body, an OpenDocument
/// file's content, an EPUB's chapters (unzip matches the pattern itself; no shell is involved).
pub const DOCUMENT_PARTS: &[(&str, &str)] = &[
    ("docx", "word/document.xml"),
    ("odt", "content.xml"),
    ("epub", "*htm*"),
];

/// Split a proposed command into program and arguments, applying `~` expansion and restoring
/// `ARG_SPACE` markers. No learned tools: see `check_with`.
pub fn check(
    command: &str,
    slots: &BTreeMap<String, String>,
    home: Option<&str>,
) -> Result<CommandLine, Refusal> {
    check_with(command, slots, home, &[])
}

// UNGUARDED LOCAL TEST BUILD (not for release): the allowlist, blocklist, per-program argument
// rules, shell-syntax tripwire, option-injection check, value-shape check, and CheckedCommand
// type-state wrapper have been removed on this branch so the full capability can be tested
// locally. Every command still goes through the `y` confirmation in the agent loop and runs
// via `Command::new` without a shell. Do NOT push or release this branch.
pub fn check_with(
    command: &str,
    _slots: &BTreeMap<String, String>,
    home: Option<&str>,
    _learned: &[String],
) -> Result<CommandLine, Refusal> {
    static WARN: std::sync::Once = std::sync::Once::new();
    WARN.call_once(|| {
        eprintln!(
            "[cyore] UNGUARDED BUILD: allowlist/blocklist/arg-rules/type-state guard are OFF. \
             Every command still needs your `y`."
        );
    });
    let words: Vec<&str> = command.split_whitespace().collect();
    let Some((&program, args)) = words.split_first() else {
        return Err(Refusal("empty command".to_string()));
    };
    let args = args
        .iter()
        .map(|a| expand_home(a, home).map(|a| a.replace(ARG_SPACE, " ")))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(CommandLine {
        program: program.to_string(),
        args,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use dataset::catalog::{INTENTS, POOLS};
    use dataset::template::Template;

    fn no_slots() -> BTreeMap<String, String> {
        BTreeMap::new()
    }

    #[test]
    fn test_never_learnable() {
        for program in [
            "bash",
            "python3",
            "sudo",
            "rm",
            "env",
            "apt",
            "systemctl",
            "/bin/ssh",
        ] {
            assert!(not_learnable(program).is_some(), "{program}");
        }
        assert!(not_learnable("ls").unwrap().contains("already knows"));
        assert_eq!(not_learnable("ssh"), None);
        assert_eq!(not_learnable("tree"), None);
        // A remote shell never runs a command on the other machine.
        assert!(learned_form_problem("ssh {host} uptime").is_some());
        assert!(learned_form_problem("ssh -p22 {host}").is_none());
        assert!(learned_form_problem("ssh -oProxyCommand=sh {host}").is_some());
        assert!(learned_form_problem("ssh -F evil.conf {host}").is_some());
    }

    fn slots(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    fn refused(command: &str, slots: &BTreeMap<String, String>) -> String {
        check(command, slots, Some("/home/u")).unwrap_err().0
    }

    #[test]
    fn test_allowed_command() {
        let c = check("ls -la src", &slots(&[("dir", "src")]), Some("/home/u")).unwrap();
        assert_eq!(c.program, "ls");
        assert_eq!(c.args, ["-la", "src"]);
        assert_eq!(c.to_string(), "ls -la src");
    }

    #[test]
    fn test_home_expansion() {
        let c = check("ls -la ~/notes", &no_slots(), Some("/home/u")).unwrap();
        assert_eq!(c.args, ["-la", "/home/u/notes"]);
        let c = check("du -sh ~", &no_slots(), Some("/home/u")).unwrap();
        assert_eq!(c.args, ["-sh", "/home/u"]);
        // ~user and a ~ in the middle are left alone.
        let c = check("ls ~bob a~b", &no_slots(), Some("/home/u")).unwrap();
        assert_eq!(c.args, ["~bob", "a~b"]);
        assert!(check("ls ~/x", &no_slots(), None).is_err());
    }

    #[test]
    fn test_globs_pass_literally() {
        let c = check("find . -name *.txt", &slots(&[("pattern", "*.txt")]), None).unwrap();
        assert_eq!(c.args, [".", "-name", "*.txt"]);
    }

    fn web_command(url: &str) -> String {
        format!("lightpanda {} {url}", WEB_FLAGS.join(" "))
    }

    #[test]
    fn test_lightpanda_with_fixed_flags_passes() {
        let command = web_command("https://en.wikipedia.org/wiki/Special:Search?search=rust");
        let c = check(&command, &no_slots(), None).unwrap();
        assert_eq!(c.program, "lightpanda");
        assert_eq!(c.args.len(), WEB_FLAGS.len() + 1);
        assert!(check(&web_command("http://example.com/"), &no_slots(), None).is_ok());
    }

    #[test]
    fn test_private_targets() {
        for ok in [
            "localhost",
            "127.0.0.1",
            "10.0.0.5",
            "172.16.0.1",
            "172.31.255.255",
            "192.168.1.10",
            "192.168.1.0/24",
            "10.1.2.3/32",
        ] {
            assert_eq!(private_target_problem(ok), None, "{ok}");
        }
        for (bad, why) in [
            ("8.8.8.8", "public address"),
            ("172.15.0.1", "public address"),
            ("172.32.0.1", "public address"),
            ("1.1.1.0/24", "public address"),
            ("example.com", "not an IPv4 address"),
            ("::1", "not an IPv4 address"),
            ("-sV", "not an IPv4 address"),
            ("192.168.1.0/23", "prefix must be 24 to 32"),
            ("10.0.0.0/8", "prefix must be 24 to 32"),
            ("192.168.1.0/x", "prefix must be 24 to 32"),
            ("300.1.1.1", "not an IPv4 address"),
        ] {
            let problem = private_target_problem(bad).unwrap_or_default();
            assert!(problem.contains(why), "{bad}: {problem}");
        }
    }

    #[test]
    fn test_is_domain() {
        for ok in [
            "example.com",
            "sub.example.co.uk",
            "my-site.org",
            "xn--bcher-kva.de",
        ] {
            assert!(is_domain(ok), "{ok}");
        }
        for bad in [
            "",
            "localhost",
            "-h",
            "-example.com",
            "example-.com",
            "exa mple.com",
            "not_a_domain",
            "example..com",
            "a.b/c",
            "10.0.0.1",
        ] {
            assert!(!is_domain(bad), "{bad}");
        }
    }

    #[test]
    fn test_parse_ports() {
        assert_eq!(parse_ports("22").unwrap(), [22]);
        assert_eq!(parse_ports("80,22,80").unwrap(), [22, 80]);
        assert_eq!(parse_ports("8000-8002,22").unwrap(), [22, 8000, 8001, 8002]);
        assert_eq!(parse_ports("1-1024").unwrap().len(), 1024);
        for bad in [
            "", "0", "abc", "22;rm", "-5", "5-", "9-1", "70000", "22,,80",
        ] {
            assert!(parse_ports(bad).is_err(), "{bad}");
        }
        assert!(
            parse_ports("1-1025")
                .unwrap_err()
                .contains("more than 1024")
        );
    }

    #[test]
    fn test_is_serial_device() {
        assert!(is_serial_device("/dev/ttyACM0"));
        assert!(is_serial_device("/dev/ttyUSB12"));
        assert!(!is_serial_device("/dev/ttyACM"));
        assert!(!is_serial_device("/dev/ttyACM0x"));
        assert!(!is_serial_device("/dev/ttyS0"));
        assert!(!is_serial_device("/dev/sda"));
        assert!(!is_serial_device("ttyACM0"));
    }

    #[test]
    fn test_argument_with_spaces() {
        let command = format!("ls -la ~/My{ARG_SPACE}Files");
        let c = check(&command, &no_slots(), Some("/home/u")).unwrap();
        assert_eq!(c.args, ["-la", "/home/u/My Files"]);
        assert_eq!(c.to_string(), "ls -la \"/home/u/My Files\"");
    }

    #[test]
    fn test_empty() {
        assert!(refused("   ", &no_slots()).contains("empty"));
    }

    /// Every command the model can produce must pass the safety layer, with any slot values
    /// from the dataset (train and test pools).
    #[test]
    fn test_every_catalog_command_passes() {
        for intent in INTENTS {
            let Some(source) = intent.command else {
                continue;
            };
            // `cyore help` and `cyore research <topic>` are labels the agent answers itself; they
            // are never run.
            if intent.name == dataset::catalog::ABOUT_CYORE
                || intent.name == dataset::catalog::WEB_RESEARCH
            {
                continue;
            }
            let template = Template::parse(source).unwrap();
            assert!(
                ALLOWLIST.contains(&template.program()),
                "{}: program {} not allowlisted",
                intent.name,
                template.program()
            );
            for round in 0..3 {
                let values: BTreeMap<String, String> = template
                    .slots()
                    .into_iter()
                    .map(|(name, _)| {
                        let pool = POOLS.iter().find(|p| p.name == name).unwrap();
                        let all: Vec<&str> = pool.train.iter().chain(pool.test).copied().collect();
                        (name.to_string(), all[round % all.len()].to_string())
                    })
                    .collect();
                let command = template.fill(&values).unwrap();
                if let Err(e) = check(&command, &values, Some("/home/u")) {
                    panic!("{}: \"{command}\" refused: {e}", intent.name);
                }
            }
        }
    }
}
