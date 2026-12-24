// Reading logs by rules (add-log-reading): "what does this mean?" after `tail /var/log/auth.log`.
//
// A GPT trained on explained logs named the wrong disk and missed a break-in, so no model is
// used here. Each rule looks for lines a program always writes the same way, and every name,
// address and count in the answer is taken from those lines. What no rule knows is said so.

use std::collections::{BTreeMap, BTreeSet};

/// Questions about a log, besides the ones about any output ("what does this mean?").
const ASKS: &[&str] = &[
    "what does this log say",
    "what does the log say",
    "explain this log",
    "explain the log",
    "is there a problem in this log",
    "is there a problem here",
    "anything suspicious here",
    "is there anything suspicious",
    "anything suspicious",
    "should i worry about this",
    "should i worry",
    "what happened",
    "what happened here",
];

pub fn asks(step: &str) -> bool {
    let low = step.trim().trim_end_matches(['?', '!', '.']).to_lowercase();
    ASKS.contains(&low.as_str())
}

/// Did `command` show a log? By the file it read: in /var/log, or ending in `.log`.
fn shows_log(command: &str) -> bool {
    let mut words = command.split_whitespace();
    let program = words.next().unwrap_or("");
    program == "journalctl"
        || (matches!(program, "tail" | "head" | "cat" | "grep" | "less")
            && words.any(|w| w.starts_with("/var/log/") || w.ends_with(".log")))
}

/// The word after `key` ("… from 10.0.0.1 port" after " from " is "10.0.0.1").
fn after<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let rest = line.split_once(key)?.1;
    let word = rest.split_whitespace().next()?;
    Some(word.trim_end_matches([',', ';', ':']))
}

/// The program that wrote a syslog line: "sshd" in "… orion sshd[812]: Accepted …".
fn writer(line: &str) -> Option<&str> {
    let tag = line
        .split_whitespace()
        .find(|w| w.ends_with(':') && !w.starts_with('['))?;
    Some(tag.trim_end_matches(':').split('[').next().unwrap_or(tag))
}

fn times(n: usize, one: &str) -> String {
    format!("{n} {one}{}", if n == 1 { "" } else { "s" })
}

fn names<'a>(set: impl IntoIterator<Item = &'a &'a str>) -> String {
    let all: Vec<&str> = set.into_iter().copied().collect();
    match all.len() {
        0..=3 => all.join(", "),
        n => format!("{} and {} more", all[..3].join(", "), n - 3),
    }
}

fn is_private(address: &str) -> bool {
    match address.parse::<std::net::IpAddr>() {
        Ok(std::net::IpAddr::V4(a)) => a.is_private() || a.is_loopback() || a.is_link_local(),
        Ok(std::net::IpAddr::V6(a)) => a.is_loopback() || a.is_unique_local(),
        Err(_) => false,
    }
}

/// What the log says, or `None` when `command` did not show a log.
pub fn explain(command: &str, output: &str) -> Option<String> {
    if !shows_log(command) || output.trim().is_empty() {
        return None;
    }
    // Per address: failed logins (count, users), unknown names, firewall ports, missing pages.
    let mut failed: BTreeMap<&str, (usize, BTreeSet<&str>)> = BTreeMap::new();
    let mut unknown: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut blocked: BTreeMap<&str, (usize, BTreeSet<&str>)> = BTreeMap::new();
    let mut missing: BTreeMap<&str, (usize, BTreeSet<&str>)> = BTreeMap::new();
    let mut broken: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    let mut disks: BTreeMap<&str, usize> = BTreeMap::new();
    let (mut services, mut full, mut killed) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    let (mut refused, mut sudo) = (BTreeSet::new(), BTreeSet::new());
    // (user, address, how, failures from that address before it)
    let mut logins: BTreeSet<(&str, &str, &str, usize)> = BTreeSet::new();

    for line in output.lines() {
        let from = after(line, " from ");
        if let (Some(rest), Some(from)) = (line.split_once("Failed password for "), from) {
            match rest.1.strip_prefix("invalid user ") {
                Some(rest) => {
                    let user = rest.split_whitespace().next().unwrap_or("");
                    unknown.entry(from).or_default().insert(user);
                }
                None => {
                    let entry = failed.entry(from).or_default();
                    entry.0 += 1;
                    entry.1.extend(rest.1.split_whitespace().next());
                }
            }
        } else if let (Some(user), Some(from)) = (after(line, "Invalid user "), from) {
            unknown.entry(from).or_default().insert(user);
        } else if let (Some(how), Some(user), Some(from)) =
            (after(line, ": Accepted "), after(line, " for "), from)
        {
            let guesses = failed.get(from).map_or(0, |(n, _)| *n);
            let names = unknown.get(from).map_or(0, BTreeSet::len);
            logins.insert((user, from, how, guesses + names));
        } else if line.contains("[UFW BLOCK]") {
            if let (Some(from), Some(port)) = (after(line, " SRC="), after(line, " DPT=")) {
                let entry = blocked.entry(from).or_default();
                entry.0 += 1;
                entry.1.insert(port);
            }
        } else if let Some(disk) = after(line, "I/O error, dev ") {
            *disks.entry(disk).or_default() += 1;
        } else if line.contains("Killed process ") {
            let name = line
                .split_once("Killed process ")
                .and_then(|(_, r)| r.split_once('('));
            killed.extend(name.and_then(|(_, r)| r.split(')').next()));
        } else if line.contains("No space left on device") {
            full.insert(writer(line).unwrap_or("a program"));
        } else if let Some(unit) = after(line, "Failed to start ") {
            services.insert(unit.trim_end_matches('.').trim_end_matches(".service"));
        } else if let Some((unit, _)) = line.split_once(": Failed with result") {
            let unit = unit.split_whitespace().last().unwrap_or("");
            services.insert(unit.trim_end_matches(".service"));
        } else if let Some((_, command)) = line.split_once("COMMAND=") {
            let user = after(line, "sudo: ").unwrap_or("someone");
            if line.contains("NOT in sudoers") || line.contains("incorrect password") {
                refused.insert((user, command));
            } else {
                sudo.insert((user, command));
            }
        } else if let Some((from, page, status)) = web(line) {
            match status.as_bytes()[0] {
                b'4' if status == "404" => {
                    let entry = missing.entry(from).or_default();
                    entry.0 += 1;
                    entry.1.insert(page);
                }
                b'5' => *broken.entry((page, status)).or_default() += 1,
                _ => {}
            }
        }
    }

    // The most urgent first.
    let mut found: Vec<String> = Vec::new();
    for (user, from, _, before) in logins.iter().filter(|l| l.3 >= 3) {
        found.push(format!("Look at this first: after {} from {from}, a login as {user} from the same address worked. If that was not you or {user}, someone guessed the password: change it and check what they did.", times(*before, "failed login")));
    }
    for (disk, n) in &disks {
        found.push(format!("The disk {disk} could not read or write some data ({}). It may be failing, or its cable is loose. Back up what is on it before anything else.", times(*n, "error")));
    }
    if !full.is_empty() {
        found.push(format!("A disk is full: {} could not save anything. Free some space; `df -h` shows which disk.", names(&full)));
    }
    if !killed.is_empty() {
        found.push(format!("The computer ran out of memory, so the system stopped {}. If it happens again, run less at once or add memory or swap.", names(&killed)));
    }
    if !services.is_empty() {
        found.push(format!("A service failed: {}. The reason is usually in the lines just before, or in its own log.", names(&services)));
    }
    for (from, (n, users)) in &failed {
        if logins.iter().any(|l| l.1 == *from && l.3 >= 3) {
            continue;
        }
        let who = names(users);
        found.push(if *n >= 3 {
            format!("{} for {who} from {from}, and none from there worked in these lines. That looks like password guessing: block the address if you don't know it, and use SSH keys instead of passwords.", times(*n, "failed SSH login"))
        } else {
            format!("{} for {who} from {from}. A few can be a typing mistake.", times(*n, "failed SSH login"))
        });
    }
    for (from, users) in &unknown {
        found.push(format!("{from} tried {} that do not exist here ({}). That is usually an automated scan guessing accounts.", times(users.len(), "user name"), names(users)));
    }
    for (user, command) in &refused {
        found.push(format!("{user} tried to run `{command}` with sudo and was refused. Ask {user} about it if you did not expect that."));
    }
    for ((page, status), n) in &broken {
        found.push(format!("{} for {page} failed with status {status}: an error on the server, not the visitor. The web application's own log should say why.", times(*n, "request")));
    }
    for (from, (n, ports)) in &blocked {
        let place = if is_private(from) {
            "That address is on a private network like yours, so find out which device it is."
        } else {
            "Scans like this are common on the internet."
        };
        found.push(format!(
            "Your firewall blocked {} from {from} (port {}). {place}",
            times(*n, "connection"),
            names(ports)
        ));
    }
    for (from, (n, pages)) in &missing {
        found.push(if pages.len() >= 3 {
            format!("{from} asked for {} that do not exist ({}). That looks like a scanner searching for weak spots.", times(pages.len(), "page"), names(pages))
        } else {
            format!("{} from {from} for a page that does not exist ({}).", times(*n, "request"), names(pages))
        });
    }
    for (user, from, how, before) in &logins {
        if *before < 3 {
            let how = if *how == "publickey" {
                "an SSH key"
            } else {
                "a password"
            };
            found.push(format!(
                "{user} logged in over SSH from {from} with {how}. That is normal if you expect it."
            ));
        }
    }
    for (user, command) in &sudo {
        found.push(format!("{user} ran `{command}` as root with sudo. That is normal if {user} looks after this computer."));
    }

    let lines = times(output.lines().count(), "line");
    if found.is_empty() {
        return Some(format!(
            "I found none of the problems I know in these {lines}: failed or unexpected logins, refused sudo, blocked connections, failed services, web errors, or a full disk, failing disk or lack of memory. Other problems are possible; I only know these."
        ));
    }
    let more = found.len().saturating_sub(5);
    found.truncate(5);
    let mut out = if found.len() == 1 {
        found.remove(0)
    } else {
        format!("In these {lines}:\n- {}", found.join("\n- "))
    };
    if more > 0 {
        out.push_str(&format!("\n({more} less urgent not listed.)"));
    }
    Some(out)
}

/// A web server's access line: who asked, for which page, and the status.
fn web(line: &str) -> Option<(&str, &str, &str)> {
    let mut parts = line.split('"');
    let from = parts.next()?.split_whitespace().next()?;
    from.parse::<std::net::IpAddr>().ok()?;
    let page = parts.next()?.split_whitespace().nth(1)?;
    let status = parts.next()?.split_whitespace().next()?;
    (status.len() == 3 && status.bytes().all(|b| b.is_ascii_digit()))
        .then_some((from, page, status))
}

#[cfg(test)]
mod tests {
    use super::*;
    use dataset::gpt::logs::{KINDS, sample};
    use dataset::gpt::outputs::Split;
    use dataset::random::Rng;

    /// Every kind of generated log is recognised, and every name in the generator's true answer
    /// that must be right (address, user, disk, program) is in ours.
    #[test]
    fn test_every_generated_log_is_read_right() {
        let says = [
            "password guessing",
            "someone guessed the password",
            "logged in over SSH",
            "user names that do not exist",
            "as root with sudo",
            "was refused",
            "firewall blocked",
            "scanner searching",
            "error on the server",
            "service failed",
            "ran out of memory",
            "disk is full",
            "may be failing",
            "none of the problems",
        ];
        let mut rng = Rng::new(9);
        for (kind, says) in says.iter().enumerate() {
            for split in [Split::Train, Split::Dev] {
                for _ in 0..200 {
                    let s = sample(kind, split, &mut rng);
                    let got = explain(&s.command, &s.output).unwrap();
                    let context = format!("{}\n{}\n-> {got}", KINDS[kind], s.output);
                    assert!(got.contains(says), "{context}");
                    assert!(
                        !got.contains("In these"),
                        "more than one finding: {context}"
                    );
                    // Words of the true answer with a digit or slash, or a disk's name.
                    for word in s.answer.split_whitespace() {
                        let word = word.trim_matches(['.', ',', ';', ':', '(', ')']);
                        let name = word.contains("..") || word.parse::<std::net::IpAddr>().is_ok();
                        let disk = word.len() == 3 && word.starts_with("sd");
                        assert!(!(name || disk) || got.contains(word), "{word}: {context}");
                    }
                    // Our own names come from the log.
                    let who = s.answer.split_whitespace().next().unwrap();
                    if matches!(kind, 2 | 4 | 5) {
                        assert!(got.starts_with(who), "{who}: {context}");
                    }
                }
            }
        }
    }

    #[test]
    fn test_several_things_most_urgent_first() {
        let log = "May  1 10:00:00 pc sshd[1]: Accepted publickey for ana from 10.0.0.5 port 1 ssh2\n\
                   May  1 10:01:00 pc kernel: blk_update_request: I/O error, dev sdc, sector 1";
        let got = explain("tail -n 20 /var/log/syslog", log).unwrap();
        assert!(
            got.starts_with("In these 2 lines:\n- The disk sdc"),
            "{got}"
        );
        assert!(got.contains("- ana logged in"));
    }

    #[test]
    fn test_failures_after_a_login_are_not_a_break_in() {
        let failure = "x sshd[1]: Failed password for bob from 10.0.0.9 port 1 ssh2\n".repeat(4);
        let login = "x sshd[1]: Accepted password for bob from 10.0.0.9 port 1 ssh2\n";
        let got = explain("cat /var/log/auth.log", &(login.to_string() + &failure)).unwrap();
        assert!(!got.contains("Look at this first"), "{got}");
        let got = explain("cat /var/log/auth.log", &(failure + login)).unwrap();
        assert!(
            got.starts_with("Look at this first: after 4 failed logins"),
            "{got}"
        );
    }

    #[test]
    fn test_only_logs() {
        assert_eq!(explain("cat notes.txt", "error"), None);
        assert_eq!(explain("df -h", "/dev/sda1 50G"), None);
        assert!(asks("Anything suspicious here?") && !asks("what is phishing"));
    }
}
