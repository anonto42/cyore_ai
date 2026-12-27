// The safety layer: the single choke point every command passes through before it can run.
//
// `check` is the only way to build a `CheckedCommand`, and the runner only accepts a
// `CheckedCommand`, so the type system guarantees nothing unchecked is ever executed
// (design.md, decision 3). The rules come from .agents/shared/rules/safety.md and SECURITY.md.
// Model output is untrusted input: these checks hold no matter how confident the model is.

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

/// A plain name (process, program or file pattern part): letters, digits, `.`, `_`, `-`, not
/// starting with `-` or `/` (Windows programs read `/x` as an option).
fn is_plain_name(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with(['-', '/'])
        && s.chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

/// The Windows programs, in exactly the read-only forms `windows::translate` writes.
fn check_windows(program: &str, args: &[&str]) -> Result<(), Refusal> {
    let not_option = |s: &str| !s.is_empty() && !s.starts_with(['-', '/']);
    let ok = match (program, args) {
        ("route", ["print"]) => true,
        ("ipconfig", ["/all"]) => true,
        ("netstat", ["-an"]) => true,
        ("tasklist", []) => true,
        ("tasklist", ["/fi", filter]) => filter
            .strip_prefix(&format!("IMAGENAME{ARG_SPACE}eq{ARG_SPACE}"))
            .and_then(|name| name.strip_suffix('*'))
            .is_some_and(is_plain_name),
        ("systeminfo", []) => true,
        ("nslookup", [host]) => is_domain(host) || host.parse::<Ipv4Addr>().is_ok(),
        ("where", [name]) => is_plain_name(name),
        ("certutil", ["-hashfile", file, "SHA256"]) => not_option(file),
        ("findstr", ["/s", "/n", text, pattern]) => not_option(text) && not_option(pattern),
        _ => false,
    };
    if ok {
        Ok(())
    } else {
        Err(Refusal(format!(
            "{program} may only run in its read-only form that Cyore writes for Windows"
        )))
    }
}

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
/// Always refused anywhere in the command.
const BLOCKED_PATTERNS: &[&str] = &["/dev/sd", ":(){", "chmod -R 777 /", "rm -rf /"];
/// Shell syntax. There is no shell, but a command containing these was not produced by any
/// template we wrote, so something is wrong: refuse rather than guess.
const SHELL_METACHARACTERS: &[&str] = &["|", ">", "<", ";", "&", "$(", "`"];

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

/// Is `words` (program and arguments) exactly the learned form `form`? Fixed words must be equal;
/// a `{name}` word must equal the request's value for `name`, as one word (a quoted value with
/// spaces is refused, so a value can never become several arguments of a learned program).
fn matches_form(words: &[&str], form: &str, slots: &BTreeMap<String, String>) -> bool {
    let pattern: Vec<&str> = form.split_whitespace().collect();
    pattern.len() == words.len()
        && pattern.iter().zip(words).all(|(p, w)| {
            match p.strip_prefix('{').and_then(|p| p.strip_suffix('}')) {
                Some(name) => slots.get(name).is_some_and(|v| v == w) && !w.contains(ARG_SPACE),
                None => p == w,
            }
        })
}

/// Why a command was refused.
#[derive(Debug, Clone, PartialEq)]
pub struct Refusal(pub String);

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A command that has passed every safety check. Only `check` can create one.
#[derive(Debug, Clone, PartialEq)]
pub struct CheckedCommand {
    program: String,
    args: Vec<String>,
}

impl CheckedCommand {
    pub fn program(&self) -> &str {
        &self.program
    }

    pub fn args(&self) -> &[String] {
        &self.args
    }

    /// Test-only escape hatch so the runner can be tested with programs the allowlist refuses
    /// (e.g. one that does not exist). Not compiled into the real program.
    #[cfg(test)]
    pub fn unchecked_for_tests(program: &str, args: &[&str]) -> Self {
        CheckedCommand {
            program: program.to_string(),
            args: args.iter().map(|a| a.to_string()).collect(),
        }
    }
}

/// The exact command line that will run, for showing to the user.
impl fmt::Display for CheckedCommand {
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

/// `lightpanda` can serve a browser, write cookie files and run scripts, so it may only run as
/// `lightpanda <WEB_FLAGS…> <one http(s) URL>`.
fn check_lightpanda(args: &[&str]) -> Result<(), Refusal> {
    let refuse = || {
        Refusal(
            "lightpanda may only fetch one http(s) page with Cyore's fixed safe flags".to_string(),
        )
    };
    let Some((url, flags)) = args.split_last() else {
        return Err(refuse());
    };
    let is_web_url = url.starts_with("https://") || url.starts_with("http://");
    if flags != WEB_FLAGS || !is_web_url {
        return Err(refuse());
    }
    Ok(())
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

/// The built-in scanners take one private target; `portscan` a single address and optionally a
/// port list (`netscan` is the tool for ranges).
fn check_scan(program: &str, args: &[&str]) -> Result<(), Refusal> {
    let (target, ports) = match (program, args) {
        (_, [target]) => (target, None),
        ("portscan", [target, ports]) => (target, Some(ports)),
        _ => {
            return Err(Refusal(format!(
                "{program} takes exactly one target{}",
                if program == "portscan" {
                    " and, optionally, a port list"
                } else {
                    ""
                }
            )));
        }
    };
    if let Some(ports) = ports {
        parse_ports(ports).map_err(Refusal)?;
    }
    if program == "portscan" && target.contains('/') {
        return Err(Refusal(
            "portscan takes one address; use \"scan network\" for a range".to_string(),
        ));
    }
    match private_target_problem(target) {
        Some(problem) => Err(Refusal(problem)),
        None => Ok(()),
    }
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

/// `beewave`: read-only snapshot of a BeeWave monitor's passive serial telemetry. It takes no
/// argument (then the built-in reads `/dev/ttyACM0`) or exactly one serial-device path
/// (`/dev/ttyACM*` / `/dev/ttyUSB*`). Nothing else: no second argument, no option, no other path,
/// so the built-in can only ever open a USB-serial device, and only to read it.
fn check_beewave(args: &[&str]) -> Result<(), Refusal> {
    match args {
        [] => Ok(()),
        [path] if is_serial_device(path) => Ok(()),
        [path] => Err(Refusal(format!(
            "beewave reads a serial device: `{path}` is not a /dev/ttyACM* or /dev/ttyUSB* path"
        ))),
        _ => Err(Refusal(
            "beewave takes no argument (reads /dev/ttyACM0) or one serial-device path".to_string(),
        )),
    }
}

/// `folders [DIR]` and `packages` (improve-research-and-basics) only read: a folder listing, or
/// the package managers' records. `folders` takes at most one folder (not an option), `packages`
/// nothing at all.
fn check_reader(program: &str, args: &[&str]) -> Result<(), Refusal> {
    match (program, args) {
        ("packages", []) | ("folders", []) => Ok(()),
        ("folders", [dir]) if !dir.starts_with('-') => Ok(()),
        ("folders", _) => Err(Refusal("folders takes at most one folder".to_string())),
        _ => Err(Refusal(format!("{program} takes no argument"))),
    }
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

/// `cp` and `mv`: options only from a short safe list (`-r`, `-R`, `-p`, `-v`, `-n`, combined
/// like `-rv`), at least a source and a destination, no `/` or system folder. Overwriting is
/// prevented by the `-n` that `check` adds; `-f`, `-i` (needs input Cyore does not give),
/// `--remove-destination`, links (`-l`, `-s`) and every long option are refused.
fn check_copy_move(program: &str, args: &[&str]) -> Result<(), Refusal> {
    let allowed: &[char] = if program == "cp" {
        &['r', 'R', 'p', 'v', 'n']
    } else {
        &['v', 'n']
    };
    let (options, paths): (Vec<&str>, Vec<&str>) = args.iter().partition(|a| a.starts_with('-'));
    for option in options {
        let letters = &option[1..];
        if option.starts_with("--")
            || letters.is_empty()
            || !letters.chars().all(|c| allowed.contains(&c))
        {
            return Err(Refusal(format!(
                "{program} may only use the options {}: `{option}` is not one of them (Cyore adds -n, so nothing is overwritten)",
                allowed
                    .iter()
                    .map(|c| format!("-{c}"))
                    .collect::<Vec<_>>()
                    .join(" ")
            )));
        }
    }
    if paths.len() < 2 {
        return Err(Refusal(format!(
            "{program} needs a source and a destination, e.g. {program} notes.txt backup/"
        )));
    }
    for path in paths {
        let trimmed = path.trim_end_matches('/');
        let system = trimmed.is_empty()
            || SYSTEM_DIRS
                .iter()
                .any(|d| trimmed == *d || trimmed.starts_with(&format!("{d}/")));
        if system {
            return Err(Refusal(format!(
                "{program} may not touch `{path}`: it is the root or a system folder"
            )));
        }
    }
    Ok(())
}

/// Cargo subcommands that build, check or describe a project. Not `install` (puts programs on
/// the system), `publish` or `login` (act on crates.io), `clean` (deletes), `update`/`add`/
/// `remove` (rewrite the manifest or lock file); those are refused.
pub const CARGO_SUBCOMMANDS: &[&str] = &[
    "build",
    "check",
    "test",
    "run",
    "fmt",
    "clippy",
    "doc",
    "tree",
    "new",
    "init",
    "version",
    "--version",
    "bench",
    "metadata",
];

/// `cargo` only with a subcommand from `CARGO_SUBCOMMANDS`.
fn check_cargo(args: &[&str]) -> Result<(), Refusal> {
    match args.first() {
        Some(sub) if CARGO_SUBCOMMANDS.contains(sub) => Ok(()),
        Some(sub) => Err(Refusal(format!(
            "cargo may only {}; `{sub}` is not allowed",
            CARGO_SUBCOMMANDS.join(", ")
        ))),
        None => Err(Refusal(
            "cargo needs a subcommand, e.g. cargo build".to_string(),
        )),
    }
}

/// `env` only on its own, to print the environment. With arguments it starts another program
/// (`env rm -r x`), which would get around the blocklist and the allowlist.
fn check_env(args: &[&str]) -> Result<(), Refusal> {
    if args.is_empty() {
        Ok(())
    } else {
        Err(Refusal(
            "env may only print the environment: with arguments it would start another program"
                .to_string(),
        ))
    }
}

/// `find` actions that delete files, write files or start other programs. Searching and
/// printing (the default action) is what Cyore uses `find` for.
const FIND_ACTIONS: &[&str] = &[
    "-delete", "-exec", "-execdir", "-ok", "-okdir", "-fprint", "-fprint0", "-fprintf", "-fls",
];

/// `find` may search with any test (`-name`, `-size`, `-perm`, ...) but not delete, write or
/// run anything (`FIND_ACTIONS`).
fn check_find(args: &[&str]) -> Result<(), Refusal> {
    match args.iter().find(|a| FIND_ACTIONS.contains(a)) {
        Some(action) => Err(Refusal(format!(
            "find may only search: `{action}` would delete, write or run something"
        ))),
        None => Ok(()),
    }
}

/// Options that make git start another program or write a file of the user's choosing:
/// `--upload-pack`/`--receive-pack`/`--exec` (fetch, clone, push, archive), `--extcmd`
/// (difftool), `--output` (log, diff), `--open-files-in-pager` (grep), `--template` (copies hook
/// scripts into a new repository), `--config`/`--config-env` (settings such as an alias with `!`).
const GIT_RUNNING_OPTIONS: &[&str] = &[
    "--upload-pack",
    "--receive-pack",
    "--exec",
    "--extcmd",
    "--output",
    "--open-files-in-pager",
    "--template",
    "--config",
    "--config-env",
    "--exec-path",
];

/// git subcommands that exist to run other programs or rewrite settings.
const GIT_RUNNING_SUBCOMMANDS: &[&str] = &["filter-branch", "difftool", "mergetool"];

/// `git` with every subcommand, except the ways it can start another program or write settings
/// (an alias like `!rm -r x`, a pager, an ssh command). Ordinary git commands, including the
/// network ones (clone, pull, push), still pass and are shown and confirmed as usual.
fn check_git(args: &[&str]) -> Result<(), Refusal> {
    let refuse = |what: &str| {
        Err(Refusal(format!(
            "git may not use {what}: it can start another program or change git's settings"
        )))
    };
    // Global options come before the subcommand. `-c name=value` sets a setting for this run
    // (an alias, a pager, an ssh command), so it is refused there; `-C dir` is fine.
    let subcommand_at = args.iter().position(|a| !a.starts_with('-'));
    let globals = &args[..subcommand_at.unwrap_or(args.len())];
    if let Some(option) = globals.iter().find(|a| a.starts_with("-c")) {
        return refuse(&format!("`{option}`"));
    }
    for arg in args {
        let name = arg.split('=').next().unwrap_or(arg);
        if GIT_RUNNING_OPTIONS.contains(&name) {
            return refuse(&format!("`{arg}`"));
        }
    }
    let Some(at) = subcommand_at else {
        return Ok(()); // `git --version` and the like
    };
    let (subcommand, rest) = (args[at], &args[at + 1..]);
    let has = |options: &[&str]| rest.iter().any(|a| options.contains(a));
    let refused = match subcommand {
        s if GIT_RUNNING_SUBCOMMANDS.contains(&s) => true,
        // Reading settings is fine; writing them (an alias, a pager) is not.
        "config" => {
            !rest.iter().all(|a| {
                [
                    "--list",
                    "-l",
                    "--get",
                    "--get-all",
                    "--get-regexp",
                    "--show-origin",
                    "--global",
                    "--local",
                    "--system",
                ]
                .contains(a)
                    || !a.starts_with('-')
            }) || rest.iter().filter(|a| !a.starts_with('-')).count() > 1
                || !has(&["--list", "-l", "--get", "--get-all", "--get-regexp"])
        }
        "bisect" => has(&["run"]),
        "submodule" => has(&["foreach"]),
        "rebase" => has(&["-x"]) || rest.iter().any(|a| a.starts_with("--exec")),
        // `-u <program>` is the upload pack for these, not "set upstream" as in push.
        "clone" | "ls-remote" | "archive" => has(&["-u", "-c"]),
        // `git grep -O` opens the matches in a program.
        "grep" => rest.iter().any(|a| a.starts_with("-O")),
        _ => false,
    };
    if refused {
        return refuse(&format!("`git {subcommand}` in this form"));
    }
    Ok(())
}

/// Inspection tools that can change things with some options, each only in its read-only form:
/// - `exiftool <file>`: reads the tags (`-TAG=value`, `-o`, `-overwrite_original` would write).
/// - `binwalk <file>`: lists what is inside (`-e`, `--dd`, `-M` would extract files).
/// - `lynis audit system`: the audit (other commands update or change its settings).
/// - `clamscan [-r] [-i] <path>...`: scans (`--remove`, `--move`, `--copy`, `-l` would delete,
///   move or write files).
fn check_inspection(program: &str, args: &[&str]) -> Result<(), Refusal> {
    let path = |a: &str| !a.is_empty() && !a.starts_with('-');
    let ok = match (program, args) {
        ("exiftool" | "binwalk", [file]) => path(file),
        ("lynis", ["audit", "system"]) => true,
        ("clamscan", _) => {
            let (options, paths): (Vec<&str>, Vec<&str>) =
                args.iter().partition(|a| a.starts_with('-'));
            !paths.is_empty() && options.iter().all(|o| ["-r", "-i"].contains(o))
        }
        _ => false,
    };
    if ok {
        Ok(())
    } else {
        let form = match program {
            "exiftool" => "exiftool <file>",
            "binwalk" => "binwalk <file>",
            "lynis" => "lynis audit system",
            _ => "clamscan [-r] [-i] <folder or file>",
        };
        Err(Refusal(format!(
            "{program} may only run as `{form}`: other forms can write, move or delete files"
        )))
    }
}

/// `searchsploit` flags that open an exploit in a pager, copy or download a file, or update the
/// local database: these go beyond searching, so they are refused.
const SEARCHSPLOIT_ACTIONS: &[&str] = &[
    "-x",
    "--examine",
    "-m",
    "--mirror",
    "-p",
    "--path",
    "-u",
    "--update",
];
/// `searchsploit` value-less search and output flags Cyore allows.
const SEARCHSPLOIT_FLAGS: &[&str] = &[
    "-t", "--title", "-e", "--exact", "-s", "--strict", "-c", "--case", "-w", "--www", "-j",
    "--json", "--colour", "--color",
];

/// `searchsploit` may only search the local Exploit-DB and print the results. The search terms
/// and the `--cve`/`--nmap`/`--exclude` filters are allowed; `SEARCHSPLOIT_ACTIONS` (open, copy,
/// download, update) and any other option are refused. Cyore's templates only ever write
/// `searchsploit <terms>` or `searchsploit --cve <id>`; the rest is for commands the user types.
fn check_searchsploit(args: &[&str]) -> Result<(), Refusal> {
    if args.is_empty() {
        return Err(Refusal(
            "searchsploit needs something to search for, e.g. searchsploit apache".to_string(),
        ));
    }
    let mut i = 0;
    let mut terms = 0;
    while i < args.len() {
        let arg = args[i];
        if SEARCHSPLOIT_ACTIONS.contains(&arg) {
            return Err(Refusal(format!(
                "searchsploit may only search: `{arg}` would open, copy, download or update an exploit"
            )));
        }
        if arg == "--cve" || arg == "--nmap" {
            i += 2; // the id or file follows; the slot and shell-syntax checks cover it
            continue;
        }
        if arg.starts_with("--exclude") {
            i += 1;
            continue;
        }
        if arg.starts_with('-') {
            if !SEARCHSPLOIT_FLAGS.contains(&arg) {
                return Err(Refusal(format!(
                    "searchsploit option `{arg}` is not one Cyore allows"
                )));
            }
            i += 1;
            continue;
        }
        terms += 1;
        i += 1;
    }
    let has_filter = args.iter().any(|a| *a == "--cve" || *a == "--nmap");
    if terms == 0 && !has_filter {
        return Err(Refusal(
            "searchsploit needs search terms, a --cve id or an --nmap file".to_string(),
        ));
    }
    Ok(())
}

/// `man` reads a manual through a pager it starts itself (`-P`, `MANPAGER`), can open files
/// (`man ./page.1`, `-l`) and run a browser (`-H`). Cyore only reads one program's manual as
/// plain text: exactly `man -P cat <program>`, the program a plain name with no path; or list
/// every manual's one-line description: exactly `man -s 1,8 -k .`.
fn check_man(args: &[&str]) -> Result<(), Refusal> {
    match args {
        ["-P", "cat", name] if dataset::learned::is_tool_name(name) => Ok(()),
        // Every manual's one-line description, from man's own index (add-device-knowledge).
        ["-s", "1,8", "-k", "."] => Ok(()),
        // The manual pages of one program's commands (add-command-pages): `^docker-`.
        ["-s", "1", "-k", pattern]
            if pattern
                .strip_prefix('^')
                .and_then(|p| p.strip_suffix('-'))
                .is_some_and(dataset::learned::is_tool_name) =>
        {
            Ok(())
        }
        _ => Err(Refusal(
            "man may only show one program's manual as plain text (man -P cat <program>)"
                .to_string(),
        )),
    }
}

/// The members of a zipped document that hold its text: a Word file's body, an OpenDocument
/// file's content, an EPUB's chapters (unzip matches the pattern itself; no shell is involved).
pub const DOCUMENT_PARTS: &[(&str, &str)] = &[
    ("docx", "word/document.xml"),
    ("odt", "content.xml"),
    ("epub", "*htm*"),
];

/// Which argument of a document reader is the file, if `program` is one.
fn document_file(program: &str, args: &[&str]) -> Option<usize> {
    match (program, args) {
        ("pdftotext", [_, _, _, _]) => Some(2),
        ("unzip", [_, _, _]) => Some(1),
        ("readtext", [_]) => Some(0),
        _ => None,
    }
}

/// The document readers (add-document-reading), each only in its form that prints a document's
/// text and writes nothing: `pdftotext -enc UTF-8 <file.pdf> -` (`-` is the screen; without it
/// pdftotext writes a .txt file next to the PDF), `unzip -p <file> <text part>` (`-p` prints,
/// nothing is extracted), `readtext <file>`.
fn check_document(program: &str, args: &[&str]) -> Result<(), Refusal> {
    let file_ok = |file: &str| !file.is_empty() && !file.starts_with('-');
    let extension = |file: &str| {
        file.rsplit_once('.')
            .map(|(_, e)| e.to_ascii_lowercase())
            .unwrap_or_default()
    };
    let ok = match (program, args) {
        ("pdftotext", ["-enc", "UTF-8", file, "-"]) => file_ok(file) && extension(file) == "pdf",
        ("unzip", ["-p", file, part]) => {
            file_ok(file)
                && DOCUMENT_PARTS
                    .iter()
                    .any(|(e, p)| *e == extension(file) && p == part)
        }
        ("readtext", [file]) => file_ok(file),
        _ => false,
    };
    if ok {
        Ok(())
    } else {
        Err(Refusal(format!(
            "{program} may only print one document's text (`read <file>` writes its command)"
        )))
    }
}

/// The built-in whois looks up exactly one plain domain name.
fn check_whois(args: &[&str]) -> Result<(), Refusal> {
    match args {
        [name] if is_domain(name) || name.parse::<Ipv4Addr>().is_ok() => Ok(()),
        _ => Err(Refusal(
            "whois may only look up one plain domain name (example.com) or IPv4 address"
                .to_string(),
        )),
    }
}

/// Check a proposed command. `slots` are the values taken from the user's request; `home` is
/// the home directory used for `~` expansion. No learned tools: see `check_with`.
pub fn check(
    command: &str,
    slots: &BTreeMap<String, String>,
    home: Option<&str>,
) -> Result<CheckedCommand, Refusal> {
    check_with(command, slots, home, &[])
}

/// `check`, where `learned` holds the forms the owner taught for learned tools (add-learn-tool,
/// skills.rs). A program that is not on the allowlist passes step 3 only when the command is
/// exactly one of those forms and the program can be learned; every other step still applies.
/// Why `value` cannot be the value `name` names, for the kinds with a shape: `count` (and
/// `count2` …) is a number, `url` an http(s) address with no spaces, `record` a DNS record type,
/// `unit` a service name.
fn value_shape_problem(name: &str, value: &str) -> Option<String> {
    if name.starts_with("count") && name[5..].chars().all(|c| c.is_ascii_digit()) {
        let digits =
            !value.is_empty() && value.len() <= 9 && value.chars().all(|c| c.is_ascii_digit());
        return (!digits).then(|| format!("the {name} \"{value}\" is not a number"));
    }
    if name == "record" && !crate::reviewed::RECORDS.contains(&value) {
        return Some(format!("\"{value}\" is not a DNS record type Cyore knows"));
    }
    if name == "unit" && !crate::reviewed::is_unit(value) {
        return Some(format!("\"{value}\" is not a service name"));
    }
    if name == "url" {
        let lower = value.to_ascii_lowercase();
        let web = (lower.starts_with("https://") || lower.starts_with("http://"))
            && !value.chars().any(char::is_whitespace);
        return (!web).then(|| format!("the url \"{value}\" is not an http(s) web address"));
    }
    None
}

// UNGUARDED LOCAL TEST BUILD (not for release): at the owner's request the allowlist, blocklist
// and attack-tool refusal are turned off so the full capability can be tested on the owner's own
// devices. Every command still goes through the `y` confirmation in the agent loop, which is the
// only safeguard left. This change lives on a local branch and must NOT be pushed or released:
// `cyore upgrade`/`install.sh` would silently hand an unguarded, attack-capable agent to everyone
// who installed the safe Cyore. To restore safety, drop this branch (git checkout qwen-out-of-...).
#[allow(unreachable_code, unused_variables)]
pub fn check_with(
    command: &str,
    slots: &BTreeMap<String, String>,
    home: Option<&str>,
    learned: &[String],
) -> Result<CheckedCommand, Refusal> {
    // 1. Split into program and arguments.
    let words: Vec<&str> = command.split_whitespace().collect();
    let Some((&program, args)) = words.split_first() else {
        return Err(Refusal("empty command".to_string()));
    };
    // UNGUARDED: skip the blocklist, allowlist and per-program argument rules; run the command as
    // given (only ~ expansion and the in-argument space marker are still applied). Warn once.
    {
        static WARN: std::sync::Once = std::sync::Once::new();
        WARN.call_once(|| {
            eprintln!(
                "[cyore] UNGUARDED BUILD: allowlist/blocklist/attack-tool refusal are OFF. \
                 Every command still needs your `y`."
            );
        });
        let args = args
            .iter()
            .map(|a| expand_home(a, home).map(|a| a.replace(ARG_SPACE, " ")))
            .collect::<Result<Vec<_>, _>>()?;
        return Ok(CheckedCommand {
            program: program.to_string(),
            args,
        });
    }
    // 2. Blocklist first, so a blocked program is reported as dangerous, not just unknown.
    let base = program.rsplit('/').next().unwrap_or(program);
    if BLOCKED_PROGRAMS.contains(&base) || base.starts_with("mkfs.") {
        return Err(Refusal(format!(
            "`{base}` is blocked: it can destroy data or stop the system"
        )));
    }
    let joined = words.join(" ");
    if let Some(pattern) = BLOCKED_PATTERNS.iter().find(|p| joined.contains(*p)) {
        return Err(Refusal(format!(
            "the command contains the blocked pattern `{pattern}`"
        )));
    }
    // 3. Allowlist or built-in (by exact name; a path like /usr/bin/ls is not on the list), or
    // exactly a form the owner taught for a learned tool.
    if !ALLOWLIST.contains(&program) && !BUILTINS.contains(&program) {
        let form = learned
            .iter()
            .find(|form| matches_form(&words, form, slots));
        match form.map(|form| learned_form_problem(form)) {
            Some(None) => {}
            Some(Some(why)) => return Err(Refusal(why)),
            None => {
                return Err(Refusal(format!(
                    "`{program}` is not on the allowlist of programs Cyore may run"
                )));
            }
        }
    }
    // 3b. Programs with an argument rule: they can do far more than Cyore needs, so only the
    // exact argument shapes its tools write are accepted.
    match program {
        "lightpanda" => check_lightpanda(args)?,
        "portscan" | "netscan" => check_scan(program, args)?,
        "whois" => check_whois(args)?,
        "man" => check_man(args)?,
        "pdftotext" | "unzip" | "readtext" => check_document(program, args)?,
        "beewave" => check_beewave(args)?,
        "folders" | "packages" => check_reader(program, args)?,
        "cp" | "mv" => check_copy_move(program, args)?,
        "cargo" => check_cargo(args)?,
        "env" => check_env(args)?,
        "find" => check_find(args)?,
        "git" => check_git(args)?,
        "exiftool" | "binwalk" | "lynis" | "clamscan" => check_inspection(program, args)?,
        "searchsploit" => check_searchsploit(args)?,
        p if WINDOWS_PROGRAMS.contains(&p) => check_windows(program, args)?,
        _ => {}
    }
    // 4. No shell syntax. One exception: `&` inside the URL that `lightpanda` fetches, where it
    // separates query parameters (`?a=1&b=2`). No shell ever sees the URL (the program gets it
    // as one argument), and `check_lightpanda` has already accepted it as one http(s) URL.
    let url_ampersand = program == "lightpanda";
    // A document's file name may have shell characters ("syntax & examples.pdf"): the reader
    // gets it as one argument and no shell ever sees it. Only that argument, only for the
    // readers, whose rule (`check_document`) accepted exactly their reading form.
    let joined = match document_file(program, args) {
        Some(file) => words
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != file + 1)
            .map(|(_, w)| *w)
            .collect::<Vec<_>>()
            .join(" "),
        None => joined,
    };
    let shell_syntax = |text: &str| {
        SHELL_METACHARACTERS
            .iter()
            .find(|m| text.contains(*m) && !(url_ampersand && **m == "&"))
            .copied()
    };
    if let Some(m) = shell_syntax(&joined) {
        return Err(Refusal(format!("the command contains shell syntax `{m}`")));
    }
    if url_ampersand && words[..words.len() - 1].iter().any(|w| w.contains('&')) {
        return Err(Refusal("the command contains shell syntax `&`".to_string()));
    }
    // 5. Option injection: a value from the request must not be read as an option.
    if let Some((name, value)) = slots.iter().find(|(_, v)| v.starts_with('-')) {
        return Err(Refusal(format!(
            "the {name} \"{value}\" starts with `-`, so the program would read it as an option"
        )));
    }
    // 5b. A value of a kind with a shape must have it (add-value-learning): a number is
    // digits, a web address is one http(s) URL. Learned forms take `{count}` and `{url}`
    // values from the request; nothing else (a file name, an option) may stand in for them.
    if let Some(why) = slots
        .iter()
        .find_map(|(name, value)| value_shape_problem(name, value))
    {
        return Err(Refusal(why));
    }
    // 6. Expand ~ in the arguments.
    // 7. Turn the in-argument space marker back into spaces (after splitting, so each quoted
    // value stays one argument).
    let mut args = args
        .iter()
        .map(|a| expand_home(a, home).map(|a| a.replace(ARG_SPACE, " ")))
        .collect::<Result<Vec<_>, _>>()?;
    // 8. cp and mv never overwrite: `-n` (no-clobber) goes first unless it is already there,
    // and `-v` lists what was copied or moved, so a file kept because it already existed is
    // visible as a missing line. Both are part of the command that is shown before y.
    if program == "cp" || program == "mv" {
        for flag in ["-v", "-n"] {
            if !args.iter().any(|a| a == flag) {
                args.insert(0, flag.to_string());
            }
        }
    }
    Ok(CheckedCommand {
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

    /// The document readers (add-document-reading) run only in their forms that print a
    /// document's text: nothing written, nothing extracted. Only their file argument may hold
    /// shell characters, and only theirs.
    #[test]
    fn test_document_readers() {
        let ok = |c: &str| check_with(c, &no_slots(), None, &[]).is_ok();
        let space = ARG_SPACE;
        assert!(ok("pdftotext -enc UTF-8 /d/guide.pdf -"));
        assert!(ok(&format!(
            "pdftotext -enc UTF-8 /d/syntax{space}&{space}examples.pdf -"
        )));
        assert!(ok("unzip -p /d/a.docx word/document.xml"));
        assert!(ok("unzip -p /d/a.odt content.xml"));
        assert!(ok("unzip -p /d/a.epub *htm*"));
        assert!(ok("readtext /d/a;b.md"));
        // pdftotext without `-` writes a .txt file next to the PDF; other options are refused.
        assert!(!ok("pdftotext -enc UTF-8 /d/guide.pdf"));
        assert!(!ok("pdftotext /d/guide.pdf /d/out.txt"));
        assert!(!ok("pdftotext -enc UTF-8 /d/guide.txt -"));
        // unzip extracting, overwriting, or printing another part.
        assert!(!ok("unzip /d/a.docx"));
        assert!(!ok("unzip -o /d/a.docx"));
        assert!(!ok("unzip -p /d/a.docx word/styles.xml"));
        assert!(!ok("unzip -p /d/a.zip *htm*"));
        assert!(!ok("unzip -p -d /tmp a.docx"));
        // readtext reads one file; an option is not a file.
        assert!(!ok("readtext"));
        assert!(!ok("readtext -x"));
        assert!(!ok("readtext a.md b.md"));
        // Shell characters stay refused everywhere else, and in a reader's other arguments.
        assert!(!ok("cat a&b.txt"));
        assert!(!ok("unzip -p /d/a.docx word/document.xml;ls"));
        assert!(!ok("pdftotext -enc UTF-8 /d/a.pdf -|ls"));
    }

    /// Learned tools (add-learn-tool): only the exact taught forms pass, and every other rule
    /// still applies.
    #[test]
    fn test_learned_forms() {
        let learned = vec!["ssh -V".to_string(), "ssh -G {host}".to_string()];
        let host = slots(&[("host", "myserver")]);
        let ok = |c: &str, s: &BTreeMap<String, String>| check_with(c, s, None, &learned).is_ok();
        assert!(ok("ssh -V", &no_slots()));
        assert!(ok("ssh -G myserver", &host));
        // Not without the learned forms, and not in any other shape.
        assert!(check("ssh -V", &no_slots(), None).is_err());
        assert!(!ok("ssh -v", &no_slots()));
        assert!(!ok("ssh -V extra", &no_slots()));
        // A {name} word must be the request's value, one word, not an option.
        assert!(!ok("ssh -G myserver", &no_slots()));
        assert!(!ok(
            "ssh -G -oProxyCommand=x",
            &slots(&[("host", "-oProxyCommand=x")])
        ));
        let spaced = format!("a{ARG_SPACE}b");
        assert!(!ok(
            &format!("ssh -G {spaced}"),
            &slots(&[("host", &spaced)])
        ));
        // Shell syntax is refused even in a hand-edited form.
        let piped = vec!["ssh -V | sh".to_string()];
        assert!(check_with("ssh -V | sh", &no_slots(), None, &piped).is_err());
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
            let forms = vec![format!("{program} -c x")];
            assert!(
                check_with(&forms[0], &no_slots(), None, &forms).is_err(),
                "{program}"
            );
        }
        assert!(not_learnable("ls").unwrap().contains("already knows"));
        assert_eq!(not_learnable("ssh"), None);
        assert_eq!(not_learnable("tree"), None);
        // A remote shell never runs a command on the other machine.
        assert!(learned_form_problem("ssh {host} uptime").is_some());
        assert!(learned_form_problem("ssh -p22 {host}").is_none());
        assert!(learned_form_problem("ssh -oProxyCommand=sh {host}").is_some());
        assert!(learned_form_problem("ssh -F evil.conf {host}").is_some());
        let forms = vec!["ssh {host} uptime".to_string()];
        assert!(check_with("ssh box uptime", &slots(&[("host", "box")]), None, &forms).is_err());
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
        assert_eq!(c.program(), "ls");
        assert_eq!(c.args(), ["-la", "src"]);
        assert_eq!(c.to_string(), "ls -la src");
    }

    #[test]
    fn test_not_allowlisted() {
        assert!(refused("curl example.com", &no_slots()).contains("not on the allowlist"));
        assert!(refused("/usr/bin/ls", &no_slots()).contains("not on the allowlist"));
    }

    #[test]
    fn test_blocklist() {
        assert!(refused("rm -rf /", &no_slots()).contains("`rm` is blocked"));
        assert!(refused("mkfs.ext4 x", &no_slots()).contains("`mkfs.ext4` is blocked"));
        assert!(refused("dd if=a of=b", &no_slots()).contains("blocked"));
        assert!(refused("sudo ls", &no_slots()).contains("blocked"));
        assert!(refused("/sbin/shutdown now", &no_slots()).contains("`shutdown` is blocked"));
        assert!(refused("ls /dev/sda", &no_slots()).contains("/dev/sd"));
        assert!(refused("cat :(){ :|:& };:", &no_slots()).contains("blocked pattern"));
    }

    #[test]
    fn test_shell_syntax() {
        assert!(refused("ls | cat", &no_slots()).contains("shell syntax `|`"));
        assert!(refused("cat a > b", &no_slots()).contains("shell syntax"));
        assert!(refused("ls $(whoami)", &no_slots()).contains("shell syntax"));
        assert!(refused("ls a;b", &no_slots()).contains("shell syntax"));
    }

    #[test]
    fn test_programs_that_start_programs() {
        // env with arguments starts any program, around the blocklist.
        assert!(refused("env rm -r junk", &no_slots()).contains("env may only print"));
        assert!(refused("env bash -c ls", &no_slots()).contains("env may only print"));
        assert!(check("env", &no_slots(), None).is_ok());
        // find may search but not delete, write or run.
        for action in ["-delete", "-exec", "-execdir", "-ok", "-fprint", "-fls"] {
            let command = format!("find . -name x {action} y");
            assert!(refused(&command, &no_slots()).contains(action), "{command}");
        }
        assert!(check("find /usr -type f -perm -4000", &no_slots(), None).is_ok());
        // git: aliases, pagers and upload programs are refused; ordinary use passes.
        for command in [
            "git -c alias.x=!ls x",
            "git -c core.pager=less log",
            "git --config-env=a=b status",
            "git clone --upload-pack=touch https://example.com/r.git",
            "git clone -u touch https://example.com/r.git",
            "git clone -c core.sshCommand=x https://example.com/r.git",
            "git clone --template=hooks https://example.com/r.git",
            "git push --receive-pack=x origin",
            "git log --output=notes.txt",
            "git grep -Oless TODO",
            "git difftool -x ls",
            "git bisect run make",
            "git submodule foreach ls",
            "git rebase -x make main",
            "git rebase --exec=make main",
            "git config alias.x !ls",
            "git config --add core.pager less",
            "git config --global core.pager less",
        ] {
            assert!(
                refused(command, &no_slots()).contains("git may not"),
                "{command}"
            );
        }
        for command in [
            "git status",
            "git log -c",
            "git push -u origin main",
            "git -C src status",
            "git --version",
            "git clone https://example.com/r.git",
            "git config --list",
            "git config --get user.name",
            "git grep -n TODO",
        ] {
            assert!(check(command, &no_slots(), None).is_ok(), "{command}");
        }
    }

    #[test]
    fn test_searchsploit_searches_only() {
        for command in [
            "searchsploit apache",
            "searchsploit apache struts",
            "searchsploit -t openssh",
            "searchsploit --cve CVE-2021-44228",
            "searchsploit -j -w samba",
            "searchsploit --exclude=dos wordpress",
            "searchsploit --nmap scan.xml",
        ] {
            assert!(check(command, &no_slots(), None).is_ok(), "{command}");
        }
        for command in [
            "searchsploit -x 50123",
            "searchsploit --examine 50123",
            "searchsploit -m 50123",
            "searchsploit --mirror 50123",
            "searchsploit -p 50123",
            "searchsploit -u",
            "searchsploit --update",
        ] {
            assert!(
                refused(command, &no_slots()).contains("searchsploit may only search"),
                "{command}"
            );
        }
        assert!(
            refused("searchsploit -o out.txt apache", &no_slots()).contains("not one Cyore allows")
        );
        assert!(refused("searchsploit", &no_slots()).contains("something to search for"));
    }

    #[test]
    fn test_inspection_tools_read_only() {
        for command in [
            "exiftool photo.jpg",
            "binwalk firmware.bin",
            "lynis audit system",
            "clamscan -r .",
            "clamscan -r -i Downloads",
            "strings a.out",
            "hexdump -C -n 512 a.out",
            "md5sum notes.txt",
            "readelf -h a.out",
            "last -n 20",
            "id",
        ] {
            assert!(check(command, &no_slots(), None).is_ok(), "{command}");
        }
        for command in [
            "exiftool -Artist=x photo.jpg",
            "exiftool -all= photo.jpg",
            "exiftool -o out.jpg photo.jpg",
            "binwalk -e firmware.bin",
            "binwalk --dd=.* firmware.bin",
            "lynis update info",
            "lynis configure settings",
            "clamscan --remove -r .",
            "clamscan --move=/tmp/q .",
            "clamscan -l log.txt .",
            "clamscan -r",
        ] {
            assert!(
                refused(command, &no_slots()).contains("may only run as"),
                "{command}"
            );
        }
    }

    #[test]
    fn test_option_injection() {
        let err = refused("ls -la -R", &slots(&[("dir", "-R")]));
        assert!(err.contains("\"-R\" starts with `-`"), "{err}");
    }

    #[test]
    fn test_home_expansion() {
        let c = check("ls -la ~/notes", &no_slots(), Some("/home/u")).unwrap();
        assert_eq!(c.args(), ["-la", "/home/u/notes"]);
        let c = check("du -sh ~", &no_slots(), Some("/home/u")).unwrap();
        assert_eq!(c.args(), ["-sh", "/home/u"]);
        // ~user and a ~ in the middle are left alone.
        let c = check("ls ~bob a~b", &no_slots(), Some("/home/u")).unwrap();
        assert_eq!(c.args(), ["~bob", "a~b"]);
        assert!(check("ls ~/x", &no_slots(), None).is_err());
    }

    #[test]
    fn test_globs_pass_literally() {
        let c = check("find . -name *.txt", &slots(&[("pattern", "*.txt")]), None).unwrap();
        assert_eq!(c.args(), [".", "-name", "*.txt"]);
    }

    fn web_command(url: &str) -> String {
        format!("lightpanda {} {url}", WEB_FLAGS.join(" "))
    }

    #[test]
    fn test_man_reads_one_manual_as_text() {
        let c = check("man -P cat tmux", &slots(&[]), None).unwrap();
        assert_eq!(c.args(), ["-P", "cat", "tmux"]);
        assert!(check("man -s 1,8 -k .", &slots(&[]), None).is_ok());
        for refused in [
            "man tmux",
            "man -P less tmux",
            "man -P cat ./evil.1",
            "man -P cat /usr/share/man/man1/tmux.1.gz",
            "man -P cat tmux bash",
            "man -l tmux.1",
            "man -H tmux",
            "man -P cat -- -x",
            "man -k .",
            "man -s 1,8 -k tmux",
            "man -s 1,8 -k . -H",
        ] {
            assert!(check(refused, &slots(&[]), None).is_err(), "{refused}");
        }
    }

    #[test]
    fn test_lightpanda_with_fixed_flags_passes() {
        let command = web_command("https://en.wikipedia.org/wiki/Special:Search?search=rust");
        let c = check(&command, &no_slots(), None).unwrap();
        assert_eq!(c.program(), "lightpanda");
        assert_eq!(c.args().len(), WEB_FLAGS.len() + 1);
        assert!(check(&web_command("http://example.com/"), &no_slots(), None).is_ok());
    }

    #[test]
    fn test_lightpanda_anything_else_refused() {
        let url = "https://example.com/";
        let flags = WEB_FLAGS.join(" ");
        let cases = [
            // An extra flag that writes a file.
            format!("lightpanda {flags} --cookie-jar out.json {url}"),
            // A safe flag missing.
            web_command(url).replace(" --obey-robots", ""),
            web_command(url).replace(" --block-private-networks", ""),
            // Other subcommands.
            "lightpanda serve".to_string(),
            "lightpanda mcp".to_string(),
            "lightpanda".to_string(),
            // Two URLs, no URL, another scheme.
            format!("lightpanda {flags} {url} {url}"),
            format!("lightpanda {flags}"),
            web_command("file:///etc/passwd"),
            web_command("ftp://example.com/"),
        ];
        for command in cases {
            let err = refused(&command, &no_slots());
            assert!(
                err.contains("lightpanda may only fetch"),
                "{command}: {err}"
            );
        }
    }

    #[test]
    fn test_lightpanda_url_with_shell_syntax_refused() {
        // `&` between query parameters is allowed (test_ampersand_only_inside_a_web_url), but
        // the rest of the shell syntax is not.
        for url in [
            "https://example.com/?a=1;b",
            "https://example.com/$(id)",
            "https://e.com/`x`",
        ] {
            let err = refused(&web_command(url), &no_slots());
            assert!(err.contains("shell syntax"), "{url}: {err}");
        }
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
    fn test_copy_and_move() {
        let ok = |c: &str| check(c, &no_slots(), Some("/home/u")).unwrap().to_string();
        // -n is always there, so nothing is ever overwritten.
        assert_eq!(ok("cp notes.txt backup/"), "cp -n -v notes.txt backup/");
        assert_eq!(ok("cp -rv src ~/backup"), "cp -n -v -rv src /home/u/backup");
        assert_eq!(ok("mv -n -v a.txt b.txt"), "mv -n -v a.txt b.txt");
        assert_eq!(ok("mv old.log logs/"), "mv -n -v old.log logs/");
        for (command, why) in [
            ("cp -f a b", "only use the options"),
            ("cp --remove-destination a b", "only use the options"),
            ("mv -r a b", "only use the options"),
            ("cp -s a b", "only use the options"),
            ("cp a", "source and a destination"),
            ("mv a /etc/", "system folder"),
            ("cp /etc/passwd x", "system folder"),
            ("mv / x", "root or a system folder"),
            ("cp a /usr/local/bin/a", "system folder"),
        ] {
            let err = refused(command, &no_slots());
            assert!(err.contains(why), "{command}: {err}");
        }
    }

    #[test]
    fn test_cargo_subcommands() {
        for ok in [
            "cargo build --release",
            "cargo test -p agent",
            "cargo --version",
            "cargo run",
        ] {
            assert!(check(ok, &no_slots(), None).is_ok(), "{ok}");
        }
        for bad in [
            "cargo install ripgrep",
            "cargo publish",
            "cargo clean",
            "cargo update",
            "cargo",
        ] {
            assert!(check(bad, &no_slots(), None).is_err(), "{bad}");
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
    fn test_whois_takes_a_domain_or_ipv4() {
        assert!(check("whois example.com", &no_slots(), None).is_ok());
        assert!(check("whois 8.8.8.8", &no_slots(), None).is_ok());
        assert!(check("whois -h evil.example example.com", &no_slots(), None).is_err());
        assert!(check("whois 8.8.8.8/24", &no_slots(), None).is_err());
    }

    /// `&` may join query parameters inside the fetched URL, and nowhere else.
    #[test]
    fn test_ampersand_only_inside_a_web_url() {
        let url = format!(
            "lightpanda {} https://a.example/?x=1&y=2",
            WEB_FLAGS.join(" ")
        );
        assert!(check(&url, &no_slots(), None).is_ok());
        assert!(refused("ls &", &no_slots()).contains("shell syntax `&`"));
        let pipe = format!(
            "lightpanda {} https://a.example/?x=1|y",
            WEB_FLAGS.join(" ")
        );
        assert!(refused(&pipe, &no_slots()).contains("shell syntax `|`"));
    }

    #[test]
    fn test_builtin_scan_rules() {
        assert!(check("portscan 192.168.1.10", &no_slots(), None).is_ok());
        assert!(check("portscan localhost", &no_slots(), None).is_ok());
        assert!(check("portscan 192.168.1.10 22,80,8000-8100", &no_slots(), None).is_ok());
        assert!(check("netscan 192.168.1.0/24", &no_slots(), None).is_ok());
        for (command, why) in [
            ("portscan 192.168.1.10 192.168.1.11", "not a port list"),
            ("portscan 192.168.1.10 0-5", "not a port list"),
            ("portscan 192.168.1.10 1-65535", "more than 1024 ports"),
            ("portscan 192.168.1.10 22 80", "exactly one target"),
            ("netscan 192.168.1.0/24 22", "exactly one target"),
            ("portscan", "exactly one target"),
            ("portscan 192.168.1.0/24", "use \"scan network\""),
            ("portscan 8.8.8.8", "public address"),
            ("portscan example.com", "not an IPv4 address"),
            ("netscan 10.0.0.0/8", "prefix must be 24 to 32"),
            ("netscan -sV", "not an IPv4 address"),
            // nmap itself is no longer allowed at all (e.g. `again` with an old entry).
            ("nmap -sT -O 192.168.1.10", "not on the allowlist"),
        ] {
            let err = refused(command, &no_slots());
            assert!(err.contains(why), "{command}: {err}");
        }
    }

    #[test]
    fn test_beewave_rule() {
        // No argument (default /dev/ttyACM0) and the two allowed serial families are accepted.
        assert!(check("beewave", &no_slots(), None).is_ok());
        assert!(check("beewave /dev/ttyACM0", &no_slots(), None).is_ok());
        assert!(check("beewave /dev/ttyACM1", &no_slots(), None).is_ok());
        assert!(check("beewave /dev/ttyUSB0", &no_slots(), None).is_ok());
        for (command, why) in [
            ("beewave /etc/passwd", "not a /dev/ttyACM"),
            ("beewave /dev/sda", "/dev/sd"), // a block device: blocked pattern, before the rule
            ("beewave /dev/ttyS0", "not a /dev/ttyACM"), // not a USB-serial family
            ("beewave /dev/ttyACM", "not a /dev/ttyACM"), // needs a number
            ("beewave /dev/ttyACMx", "not a /dev/ttyACM"),
            ("beewave /dev/ttyACM0 /dev/ttyACM1", "no argument"), // at most one path
            ("beewave -r", "not a /dev/ttyACM"),
        ] {
            let err = refused(command, &no_slots());
            assert!(err.contains(why), "{command}: {err}");
        }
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
    fn test_whois_rule() {
        assert!(check("whois example.com", &no_slots(), None).is_ok());
        for command in [
            "whois",
            "whois -h evil.example example.com",
            "whois not_a_domain",
            "whois a.com b.com",
        ] {
            let err = refused(command, &no_slots());
            assert!(err.contains("one plain domain"), "{command}: {err}");
        }
    }

    #[test]
    fn test_argument_with_spaces() {
        let command = format!("ls -la ~/My{ARG_SPACE}Files");
        let c = check(&command, &no_slots(), Some("/home/u")).unwrap();
        assert_eq!(c.args(), ["-la", "/home/u/My Files"]);
        assert_eq!(c.to_string(), "ls -la \"/home/u/My Files\"");
        // The marker does not hide shell syntax or blocked patterns.
        assert!(refused(&format!("cat a;{ARG_SPACE}b"), &no_slots()).contains("shell syntax"));
        assert!(refused(&format!("ls /dev/sda{ARG_SPACE}x"), &no_slots()).contains("/dev/sd"));
    }

    #[test]
    fn test_windows_programs_read_only() {
        for ok in [
            "route print",
            "ipconfig /all",
            "netstat -an",
            "tasklist",
            "systeminfo",
            "nslookup example.com",
            "nslookup 8.8.8.8",
            "where git",
            "certutil -hashfile notes.txt SHA256",
            "findstr /s /n TODO src\\*",
        ] {
            assert!(check(ok, &no_slots(), None).is_ok(), "{ok}");
        }
        let filter = format!("tasklist /fi IMAGENAME{ARG_SPACE}eq{ARG_SPACE}spotify*");
        assert!(check(&filter, &no_slots(), None).is_ok());
        for bad in [
            "ipconfig /release",
            "ipconfig /flushdns",
            "route delete 0.0.0.0",
            "route add 10.0.0.0 mask 255.0.0.0 10.0.0.1",
            "certutil -urlcache -f http://x y",
            "certutil -hashfile /x SHA256",
            "netstat -anb",
            "tasklist /fi STATUS",
            "where /r c:\\ x",
            "nslookup -type=any example.com",
            "findstr /s /n /c:x src",
            "systeminfo /s otherpc",
        ] {
            let err = refused(bad, &no_slots());
            assert!(err.contains("read-only form"), "{bad}: {err}");
        }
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

    /// Values with a shape (add-value-learning): numbers are digits, URLs are http(s).
    #[test]
    fn test_value_shapes() {
        let forms = vec![
            "shuf -n {count} {file}".to_string(),
            "curl {url}".to_string(),
        ];
        let ok = |command: &str, pairs: &[(&str, &str)]| {
            check_with(command, &slots(pairs), None, &forms).is_ok()
        };
        assert!(ok(
            "shuf -n 3 notes.txt",
            &[("count", "3"), ("file", "notes.txt")]
        ));
        assert!(!ok(
            "shuf -n notes.txt notes.txt",
            &[("count", "notes.txt"), ("file", "notes.txt")]
        ));
        assert!(ok(
            "curl https://example.com",
            &[("url", "https://example.com")]
        ));
        assert!(!ok(
            "curl file:///etc/passwd",
            &[("url", "file:///etc/passwd")]
        ));
        assert!(!ok("curl example.com", &[("url", "example.com")]));
        let forms = vec![
            "dig -t {record} {host}".to_string(),
            "journalctl -u {unit}".to_string(),
        ];
        let ok = |command: &str, pairs: &[(&str, &str)]| {
            check_with(command, &slots(pairs), None, &forms).is_ok()
        };
        let host = ("host", "example.com");
        assert!(ok("dig -t MX example.com", &[("record", "MX"), host]));
        for bad in ["AXFR", "mx", "ANY", "example.org"] {
            let command = format!("dig -t {bad} example.com");
            assert!(!ok(&command, &[("record", bad), host]), "{bad}");
        }
        assert!(ok(
            "journalctl -u getty@tty1.service",
            &[("unit", "getty@tty1.service")]
        ));
        for bad in ["--rotate", "a/b", "*", "ssh:x"] {
            assert!(
                !ok(&format!("journalctl -u {bad}"), &[("unit", bad)]),
                "{bad}"
            );
        }
    }
}
