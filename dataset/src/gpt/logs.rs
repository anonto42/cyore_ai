// Explained log files for the GPT corpus (add-security-knowledge): "what does this mean?" after
// `tail -n 20 /var/log/auth.log`.
//
// The same rule as outputs.rs: the values are picked first, then the log and the answer are both
// written from them, so every number in an answer is in the log (`outputs::faithful`), and counts
// Cyore works out itself are words ("five failed logins"). The logs are invented, never copied
// from a machine; addresses are private ones or the ranges reserved for documentation
// (RFC 5737), so no real address is ever called an attacker. Many logs are ordinary: Cyore must
// also learn to say that nothing is wrong.

use crate::gpt::outputs::{self, HOSTS, Sample, Split, USERS, between, count_of, span};
use crate::random::Rng;

/// What each kind of log shows, in the order `sample` takes them.
pub const KINDS: &[&str] = &[
    "ssh failures",
    "ssh failures, then a login",
    "ssh login",
    "ssh unknown users",
    "sudo",
    "sudo refused",
    "firewall blocks",
    "web not found",
    "web errors",
    "service failed",
    "out of memory",
    "disk full",
    "disk errors",
    "nothing wrong",
];

const QUESTIONS: &[&str] = &[
    "what does this log say?",
    "is there a problem in this log?",
    "anything suspicious here?",
    "should I worry about this?",
    "what happened?",
];

/// Names not found on both sides, so dev measures copying.
fn pick(split: Split, rng: &mut Rng, train: &[&'static str], dev: &[&'static str]) -> &'static str {
    rng.choose(match split {
        Split::Train => train,
        Split::Dev => dev,
    })
}

/// Syslog lines with a clock that moves on.
struct Log {
    host: &'static str,
    day: String,
    second: u64,
    lines: Vec<String>,
}

impl Log {
    fn new(split: Split, rng: &mut Rng) -> Log {
        let month = pick(
            split,
            rng,
            &["Jan", "Mar", "Jun", "Oct"],
            &["Feb", "May", "Nov"],
        );
        Log {
            host: HOSTS.pick(split, rng),
            day: format!("{month} {:>2}", between(rng, 1, 28)),
            second: between(rng, 3600, 80_000),
            lines: Vec::new(),
        }
    }

    fn clock(&mut self, rng: &mut Rng) -> String {
        self.second += between(rng, 1, 40);
        let s = self.second;
        format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    }

    fn add(&mut self, rng: &mut Rng, text: &str) {
        let clock = self.clock(rng);
        self.lines
            .push(format!("{} {clock} {} {text}", self.day, self.host));
    }

    /// An ordinary line, as every log has between the interesting ones.
    fn noise(&mut self, rng: &mut Rng) {
        let pid = between(rng, 700, 30_000);
        let line = match between(rng, 0, 3) {
            0 => format!("CRON[{pid}]: (root) CMD (run-parts /etc/cron.hourly)"),
            1 => "systemd[1]: Started Daily apt download activities.".to_string(),
            2 => "systemd[1]: Finished Rotate log files.".to_string(),
            _ => format!("CRON[{pid}]: pam_unix(cron:session): session closed for user root"),
        };
        self.add(rng, &line);
    }
}

fn address(split: Split, rng: &mut Rng) -> String {
    let last = span(split, rng, (2, 120), (121, 250));
    match between(rng, 0, 4) {
        0 => format!("203.0.113.{last}"),
        1 => format!("198.51.100.{last}"),
        2 => format!("192.0.2.{last}"),
        3 => format!(
            "10.{}.{}.{last}",
            between(rng, 0, 250),
            between(rng, 0, 250)
        ),
        _ => format!("192.168.{}.{last}", between(rng, 0, 250)),
    }
}

/// A random explained log of one of KINDS (by index).
pub fn sample(index: usize, split: Split, rng: &mut Rng) -> Sample {
    let mut log = Log::new(split, rng);
    let mut file = "/var/log/syslog";
    if between(rng, 0, 1) == 1 {
        log.noise(rng);
    }
    let user = USERS.pick(split, rng);
    let from = address(split, rng);
    let n = between(rng, 3, 9) as usize;
    let mut port = between(rng, 30_000, 60_000);
    let pid = between(rng, 700, 30_000);
    let host = log.host;
    let answer = match index {
        0 | 1 => {
            file = "/var/log/auth.log";
            let user = if index == 0 && between(rng, 0, 1) == 0 {
                "root"
            } else {
                user
            };
            for _ in 0..n {
                port += between(rng, 1, 90);
                let line =
                    format!("sshd[{pid}]: Failed password for {user} from {from} port {port} ssh2");
                log.add(rng, &line);
            }
            let tries = count_of(n, "failed SSH login", "failed SSH logins");
            if index == 0 {
                format!(
                    "There were {tries} for {user} from {from}, and none got in. That looks like password guessing. Block that address if you don't know it, and use SSH keys instead of passwords."
                )
            } else {
                let line = format!(
                    "sshd[{pid}]: Accepted password for {user} from {from} port {port} ssh2"
                );
                log.add(rng, &line);
                format!(
                    "After {tries} from {from}, a login as {user} worked. If that was not you or {user} mistyping, someone guessed the password: change it and check what they did."
                )
            }
        }
        2 => {
            file = "/var/log/auth.log";
            let how = *rng.choose(&["publickey", "password"]);
            let line =
                format!("sshd[{pid}]: Accepted {how} for {user} from {from} port {port} ssh2");
            log.add(rng, &line);
            let line = format!(
                "sshd[{pid}]: pam_unix(sshd:session): session opened for user {user}(uid=1000) by (uid=0)"
            );
            log.add(rng, &line);
            let with = if how == "password" {
                "a password"
            } else {
                "an SSH key"
            };
            format!(
                "{user} logged in to {host} over SSH from {from} with {with}. That is normal if it was you or someone you expect."
            )
        }
        3 => {
            file = "/var/log/auth.log";
            let mut names = vec![
                "admin", "test", "oracle", "ubuntu", "guest", "postgres", "ftp", "git", "user",
            ];
            rng.shuffle(&mut names);
            names.truncate(n);
            for name in &names {
                port += between(rng, 1, 90);
                let line = format!("sshd[{pid}]: Invalid user {name} from {from} port {port}");
                log.add(rng, &line);
            }
            let tries = count_of(n, "user name", "user names");
            format!(
                "{from} tried {tries} that do not exist here, such as {} and {}. That is an automated scan guessing accounts. None got in; you can block that address.",
                names[0], names[1]
            )
        }
        4 => {
            file = "/var/log/auth.log";
            let command = pick(
                split,
                rng,
                &[
                    "/usr/bin/apt update",
                    "/usr/bin/systemctl restart nginx",
                    "/usr/bin/cat /etc/hosts",
                ],
                &["/usr/bin/apt upgrade", "/usr/sbin/ufw status"],
            );
            let line = format!(
                "sudo: {user} : TTY=pts/0 ; PWD=/home/{user} ; USER=root ; COMMAND={command}"
            );
            log.add(rng, &line);
            let line = format!(
                "sudo: pam_unix(sudo:session): session opened for user root(uid=0) by {user}(uid=1000)"
            );
            log.add(rng, &line);
            format!(
                "{user} ran {command} as root with sudo on {host}. That is normal if {user} looks after this computer."
            )
        }
        5 => {
            file = "/var/log/auth.log";
            let command = pick(
                split,
                rng,
                &["/usr/bin/su", "/usr/sbin/visudo", "/usr/bin/bash"],
                &["/usr/bin/passwd root", "/usr/sbin/useradd eve"],
            );
            let line = format!(
                "sudo: {user} : user NOT in sudoers ; TTY=pts/1 ; PWD=/home/{user} ; USER=root ; COMMAND={command}"
            );
            log.add(rng, &line);
            format!(
                "{user} tried to run {command} as root and was refused, because {user} is not allowed to use sudo. Nothing ran. Ask {user} about it if you did not expect that."
            )
        }
        6 => {
            let door = *rng.choose(&[23u64, 445, 3389, 5900, 8080, 3306]);
            for _ in 0..n {
                port += between(rng, 1, 90);
                let line = format!(
                    "kernel: [UFW BLOCK] IN=eth0 OUT= SRC={from} DST=192.168.1.10 PROTO=TCP SPT={port} DPT={door}"
                );
                log.add(rng, &line);
            }
            let tries = count_of(n, "connection", "connections");
            // A private address is a device at home or at work, not someone on the internet.
            let private = from.starts_with("10.") || from.starts_with("192.168.");
            let who = if private {
                "That address is on your own network, so find out which device it is."
            } else {
                "Scans like this are common on the internet."
            };
            format!(
                "Your firewall blocked {tries} from {from} to port {door}. It did its job, so nothing got through. {who}"
            )
        }
        7 | 8 => {
            file = "/var/log/nginx/access.log";
            log.lines.clear();
            let (month, day) = log.day.split_once(' ').unwrap_or(("Jan", "1"));
            let day = format!("{:0>2}/{month}/2026", day.trim());
            let mut paths = if index == 7 {
                vec![
                    "/wp-login.php",
                    "/.env",
                    "/admin",
                    "/phpmyadmin",
                    "/.git/config",
                    "/backup.zip",
                    "/config.php",
                    "/old",
                    "/test.php",
                ]
            } else {
                vec![
                    pick(
                        split,
                        rng,
                        &["/api/orders", "/login", "/search"],
                        &["/checkout", "/api/users"]
                    );
                    n
                ]
            };
            rng.shuffle(&mut paths);
            paths.truncate(n);
            let status = if index == 7 {
                404
            } else {
                *rng.choose(&[500, 502, 503])
            };
            for path in &paths {
                let clock = log.clock(rng);
                let size = between(rng, 150, 900);
                log.lines.push(format!(
                    "{from} - - [{day}:{clock} +0000] \"GET {path} HTTP/1.1\" {status} {size}"
                ));
            }
            let asks = count_of(n, "request", "requests");
            if index == 7 {
                format!(
                    "{from} asked for {} that do not exist (status {status}), such as {} and {}. That is a scanner looking for weak spots. It found nothing in these lines.",
                    count_of(n, "page", "pages"),
                    paths[0],
                    paths[1]
                )
            } else {
                format!("{asks} for {} failed with status {status}, which is an error on the server, not the visitor. Check the web application's own log for the cause.", paths[0])
                    .replacen(|c: char| c.is_ascii_lowercase(), &asks[..1].to_uppercase(), 1)
            }
        }
        9 => {
            let service = pick(
                split,
                rng,
                &["nginx", "postgresql", "docker", "redis-server"],
                &["mysql", "apache2", "grafana-server"],
            );
            let code = between(rng, 1, 3);
            for line in [
                format!(
                    "systemd[1]: {service}.service: Main process exited, code=exited, status={code}/FAILURE"
                ),
                format!("systemd[1]: {service}.service: Failed with result 'exit-code'."),
                format!("systemd[1]: Failed to start {service}.service."),
            ] {
                log.add(rng, &line);
            }
            format!(
                "The {service} service failed to start on {host}: it stopped with exit status {code}. The reason is usually in the lines before this or in {service}'s own log, often a mistake in its settings."
            )
        }
        10 => {
            let program = pick(
                split,
                rng,
                &["java", "node", "python3", "chrome"],
                &["mysqld", "firefox", "ffmpeg"],
            );
            let kb = span(split, rng, (900_000, 4_000_000), (4_100_000, 9_000_000));
            let line = format!(
                "kernel: {program} invoked oom-killer: gfp_mask=0x140cca, order=0, oom_score_adj=0"
            );
            log.add(rng, &line);
            let line =
                format!("kernel: Out of memory: Killed process {pid} ({program}) total-vm:{kb}kB");
            log.add(rng, &line);
            format!(
                "{host} ran out of memory, so the system killed {program} (process {pid}) to keep running. If it happens again, give {program} less to do or add memory or swap."
            )
        }
        11 => {
            let program = pick(
                split,
                rng,
                &["postgres", "rsyslogd", "dockerd"],
                &["mysqld", "nginx"],
            );
            for _ in 0..n.min(4) {
                let line = format!("{program}[{pid}]: write failed: No space left on device");
                log.add(rng, &line);
            }
            format!(
                "The disk {program} writes to on {host} is full, so it cannot save anything. Free some space soon: old logs, caches and backups are good places to look."
            )
        }
        12 => {
            let disk = pick(split, rng, &["sda", "sdb"], &["sdc", "sdd"]);
            for _ in 0..n.min(5) {
                let sector = between(rng, 100_000, 99_999_999);
                let line = format!(
                    "kernel: blk_update_request: I/O error, dev {disk}, sector {sector} op 0x0:(READ)"
                );
                log.add(rng, &line);
            }
            format!(
                "The disk {disk} could not read some of its data. That often means it is failing or its cable is loose. Back up what is on it now, before checking anything else."
            )
        }
        13 => {
            for _ in 0..n {
                log.noise(rng);
            }
            "Nothing here looks wrong. These are routine messages: scheduled jobs that ran and system tasks that started or finished.".to_string()
        }
        _ => panic!(
            "logs::sample: index {index} is out of range (0..{})",
            KINDS.len()
        ),
    };
    if !matches!(index, 7 | 8) && between(rng, 0, 1) == 1 {
        log.noise(rng);
    }
    let general = between(rng, 0, 1) == 0;
    let questions = if general {
        outputs::GENERAL_QUESTIONS
    } else {
        QUESTIONS
    };
    Sample {
        command: format!("tail -n {} {file}", *rng.choose(&[10, 20, 50])),
        output: log.lines.join("\n"),
        question: rng.choose(questions).to_string(),
        answer,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpt::corpus::check_command;
    use crate::gpt::outputs::faithful;

    #[test]
    fn test_every_log_answer_is_true_and_short() {
        for split in [Split::Train, Split::Dev] {
            let mut rng = Rng::new(7);
            for (index, kind) in KINDS.iter().enumerate() {
                for _ in 0..200 {
                    let s = sample(index, split, &mut rng);
                    let context = format!("{kind}\n{}\n-> {}", s.output, s.answer);
                    assert!(faithful(&s.answer, &s.output), "unfaithful: {context}");
                    assert!(s.answer.len() <= 300, "{} long: {context}", s.answer.len());
                    assert!(s.answer.starts_with(|c: char| !c.is_whitespace()));
                    assert!(s.output.is_ascii() && s.output.len() <= 1_500, "{context}");
                    assert!(check_command(&s.command).is_ok(), "{}", s.command);
                }
            }
        }
    }

    #[test]
    fn test_same_seed_same_logs() {
        let all = |seed| {
            let mut rng = Rng::new(seed);
            let one = |i| sample(i, Split::Train, &mut rng);
            (0..KINDS.len()).map(one).collect::<Vec<_>>()
        };
        assert_eq!(all(3), all(3));
        assert_ne!(all(3), all(4));
    }
}
