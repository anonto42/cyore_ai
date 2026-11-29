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
    // Only with the exact arguments in `WEB_FLAGS` + one http(s) URL; see `check_lightpanda`.
    "lightpanda",
    // Only `SCAN_FLAGS` or `DISCOVER_FLAGS` + one private target; see `check_nmap`.
    "nmap",
    // Only one plain domain name; see `check_whois`.
    "whois",
];

/// `scan ports <target>`: a TCP connect scan of the 100 most common ports.
/// - `-sT`: connect scan, works without root (no raw packets).
/// - `--top-ports 100`: fast, and short output.
/// - `-T3`: nmap's normal timing, nothing aggressive.
/// - `--host-timeout 60s`: one slow host cannot hold the scan.
pub const SCAN_FLAGS: &[&str] = &["-sT", "--top-ports", "100", "-T3", "--host-timeout", "60s"];

/// `scan network <cidr>`: host discovery only (which addresses answer), no port scan.
pub const DISCOVER_FLAGS: &[&str] = &["-sn"];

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
    "--dump-max-bytes",
    "20000",
];

/// Always refused as a program, whatever the allowlist says (defence in depth).
const BLOCKED_PROGRAMS: &[&str] = &[
    "rm", "mkfs", "dd", "shutdown", "reboot", "halt", "poweroff", "sudo", "su",
];
/// Always refused anywhere in the command.
const BLOCKED_PATTERNS: &[&str] = &["/dev/sd", ":(){", "chmod -R 777 /", "rm -rf /"];
/// Shell syntax. There is no shell, but a command containing these was not produced by any
/// template we wrote, so something is wrong: refuse rather than guess.
const SHELL_METACHARACTERS: &[&str] = &["|", ">", "<", ";", "&", "$(", "`"];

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
            write!(f, " {arg}")?;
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
/// most. So it can never be read as an option.
pub fn is_domain(name: &str) -> bool {
    let labels: Vec<&str> = name.split('.').collect();
    name.len() <= 253
        && labels.len() >= 2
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

/// `nmap` can scan anyone, run scripts and write files, so it may only run as
/// `nmap <SCAN_FLAGS…> <target>` or `nmap <DISCOVER_FLAGS…> <target>`, with a private target.
fn check_nmap(args: &[&str]) -> Result<(), Refusal> {
    let Some((target, flags)) = args.split_last() else {
        return Err(Refusal("nmap needs a target".to_string()));
    };
    if flags != SCAN_FLAGS && flags != DISCOVER_FLAGS {
        return Err(Refusal(
            "nmap may only run with Cyore's fixed scan flags and one target".to_string(),
        ));
    }
    match private_target_problem(target) {
        Some(problem) => Err(Refusal(problem)),
        None => Ok(()),
    }
}

/// `whois` takes options such as `-h <server>`, so it may only run with one plain domain name.
fn check_whois(args: &[&str]) -> Result<(), Refusal> {
    match args {
        [domain] if is_domain(domain) => Ok(()),
        _ => Err(Refusal(
            "whois may only look up one plain domain name, such as example.com".to_string(),
        )),
    }
}

/// Check a proposed command. `slots` are the values taken from the user's request; `home` is
/// the home directory used for `~` expansion.
pub fn check(
    command: &str,
    slots: &BTreeMap<String, String>,
    home: Option<&str>,
) -> Result<CheckedCommand, Refusal> {
    // 1. Split into program and arguments.
    let words: Vec<&str> = command.split_whitespace().collect();
    let Some((&program, args)) = words.split_first() else {
        return Err(Refusal("empty command".to_string()));
    };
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
    // 3. Allowlist (by exact name; a path like /usr/bin/ls is not on the list).
    if !ALLOWLIST.contains(&program) {
        return Err(Refusal(format!(
            "`{program}` is not on the allowlist of programs Cyore may run"
        )));
    }
    // 3b. Programs with an argument rule: they can do far more than Cyore needs, so only the
    // exact argument shapes its tools write are accepted.
    match program {
        "lightpanda" => check_lightpanda(args)?,
        "nmap" => check_nmap(args)?,
        "whois" => check_whois(args)?,
        _ => {}
    }
    // 4. No shell syntax.
    if let Some(m) = SHELL_METACHARACTERS.iter().find(|m| joined.contains(*m)) {
        return Err(Refusal(format!("the command contains shell syntax `{m}`")));
    }
    // 5. Option injection: a value from the request must not be read as an option.
    if let Some((name, value)) = slots.iter().find(|(_, v)| v.starts_with('-')) {
        return Err(Refusal(format!(
            "the {name} \"{value}\" starts with `-`, so the program would read it as an option"
        )));
    }
    // 6. Expand ~ in the arguments.
    let args = args
        .iter()
        .map(|a| expand_home(a, home))
        .collect::<Result<Vec<_>, _>>()?;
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
    fn test_option_injection() {
        let err = refused("find -delete -name x", &slots(&[("dir", "-delete")]));
        assert!(err.contains("\"-delete\" starts with `-`"), "{err}");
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
        let err = refused(&web_command("https://example.com/?a=1&b=2"), &no_slots());
        assert!(err.contains("shell syntax `&`"), "{err}");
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
        ] {
            assert!(!is_domain(bad), "{bad}");
        }
    }

    #[test]
    fn test_nmap_rule() {
        let scan = format!("nmap {} 192.168.1.10", SCAN_FLAGS.join(" "));
        assert!(check(&scan, &no_slots(), None).is_ok());
        assert!(check("nmap -sn 192.168.1.0/24", &no_slots(), None).is_ok());
        let flags = SCAN_FLAGS.join(" ");
        for (command, why) in [
            (format!("nmap {flags} -O 192.168.1.10"), "fixed scan flags"),
            (
                format!("nmap {flags} --script vuln 192.168.1.10"),
                "fixed scan flags",
            ),
            (
                format!("nmap {flags} 192.168.1.1 192.168.1.2"),
                "fixed scan flags",
            ),
            (format!("nmap {flags} 8.8.8.8"), "public address"),
            (format!("nmap {flags} example.com"), "not an IPv4 address"),
            ("nmap -sn 10.0.0.0/8".to_string(), "prefix must be 24 to 32"),
            ("nmap 192.168.1.1".to_string(), "fixed scan flags"),
            ("nmap".to_string(), "needs a target"),
        ] {
            let err = refused(&command, &no_slots());
            assert!(err.contains(why), "{command}: {err}");
        }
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
