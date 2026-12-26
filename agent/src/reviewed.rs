// Options with a value, checked by hand (add-option-values).
//
// An option that takes a value is never learned from a manual: the value may be a file to write
// or a program to run (`sort -o`, `tar --to-command`), and a manual does not reliably say which.
// The few forms here were each checked by a person: their options only choose what is printed.
// They are offered with a tool's other commands when it is learned, only if its manual describes
// those options, and run like any learned form: exactly in this shape, each with its own y.
//
// Adding one: every option in `args` must only select, sort or format what is printed, and every
// value must be a word that cannot change that.

use std::collections::BTreeMap;

pub struct Reviewed {
    pub tool: &'static str,
    /// The phrase after the tool's name.
    pub words: &'static str,
    /// The command after the tool's name; each value is a word of its own.
    pub args: &'static str,
    /// What it does, shown in the list before the y.
    pub summary: &'static str,
}

const fn form(
    tool: &'static str,
    words: &'static str,
    args: &'static str,
    summary: &'static str,
) -> Reviewed {
    Reviewed {
        tool,
        words,
        args,
        summary,
    }
}

pub const REVIEWED: &[Reviewed] = &[
    form(
        "cut",
        "comma column {count} in {file}",
        "-d , -f {count} {file}",
        "one column of a comma-separated file",
    ),
    form(
        "cut",
        "tab column {count} in {file}",
        "-f {count} {file}",
        "one column of a tab-separated file",
    ),
    form(
        "sort",
        "by comma column {count} in {file}",
        "-t , -k {count} {file}",
        "sort a comma-separated file from a column on",
    ),
    form(
        "sort",
        "by column {count} in {file}",
        "-k {count} {file}",
        "sort from a column on",
    ),
    form(
        "dig",
        "{record} records of {host}",
        "-t {record} {host}",
        "one kind of DNS record of a name",
    ),
    form(
        "lsof",
        "network connections",
        "-i",
        "the open network connections",
    ),
    form(
        "journalctl",
        "errors only",
        "-p err",
        "messages of errors and worse",
    ),
    form(
        "journalctl",
        "messages of service {unit}",
        "-u {unit}",
        "the messages of one service",
    ),
];

/// The DNS record types a `{record}` may be.
pub const RECORDS: &[&str] = &["A", "AAAA", "CNAME", "MX", "NS", "SOA", "TXT"];

/// A systemd service name: `ssh`, `getty@tty1.service`.
pub fn is_unit(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 100
        && !name.starts_with('-')
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._-@".contains(c))
}

/// Is `command` (`cut -d , -f {count} {file}`) one of these forms? They are matched by `read`
/// below and not by likeness of words: "the first 2 columns" must not become column 2.
pub fn is_reviewed(command: &str) -> bool {
    REVIEWED.iter().any(|r| {
        command
            .strip_prefix(r.tool)
            .and_then(|rest| rest.strip_prefix(' '))
            == Some(r.args)
    })
}

/// The forms of `tool` whose options are all in its manual (`flags`).
pub fn forms_of<'a>(
    tool: &'a str,
    flags: &'a [crate::cards::Flag],
) -> impl Iterator<Item = &'static Reviewed> + 'a {
    REVIEWED.iter().filter(move |r| {
        r.tool == tool
            && r.args
                .split_whitespace()
                .filter(|w| w.starts_with('-'))
                .all(|w| flags.iter().any(|f| f.names.iter().any(|n| n == w)))
    })
}

/// Words that say nothing about which form is meant.
const SMALL: &[&str] = &[
    "a", "all", "an", "any", "are", "ask", "by", "can", "check", "could", "dns", "do", "does",
    "file", "find", "for", "from", "get", "give", "has", "have", "in", "is", "it", "just", "list",
    "look", "lookup", "me", "my", "of", "on", "only", "open", "order", "please", "print", "record",
    "records", "see", "show", "sort", "tell", "the", "there", "to", "up", "use", "using", "via",
    "what", "which", "with", "you",
];

const ORDINALS: &[&str] = &[
    "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth",
];

/// The form a request for `tool` means, with its values: "the first column of people.csv" → cut's
/// `-d , -f {count} {file}`, count 1. `None` when any word is left that it does not understand
/// ("sort people.csv by column 2 backwards"), so nothing asked for is dropped.
pub fn read(tool: &str, step: &str) -> Option<(&'static Reviewed, BTreeMap<String, String>)> {
    let words: Vec<&str> = step
        .split_whitespace()
        .map(|w| w.trim_end_matches([',', '?', '!', '.', ':']))
        .filter(|w| !w.is_empty() && !w.eq_ignore_ascii_case(tool))
        .collect();
    let lower: Vec<String> = words.iter().map(|w| w.to_ascii_lowercase()).collect();
    let small = |w: &str| SMALL.contains(&w);
    let pick = |args: &str| REVIEWED.iter().find(|r| r.tool == tool && r.args == args);
    let values = |pairs: &[(&str, &str)]| -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    };
    match tool {
        "cut" | "sort" => {
            // "column 2", "the 2nd column", "the second column".
            let at = lower.iter().position(|w| w == "column" || w == "field")?;
            let number = |w: &str| -> Option<String> {
                if let Some(i) = ORDINALS.iter().position(|o| *o == w) {
                    return Some((i + 1).to_string());
                }
                let digits = ["st", "nd", "rd", "th"]
                    .iter()
                    .find_map(|end| w.strip_suffix(end))
                    .unwrap_or(w);
                (digits.parse::<u16>().ok()? > 0).then(|| digits.to_string())
            };
            let after = lower.get(at + 1).and_then(|w| Some((at + 1, number(w)?)));
            let before = at
                .checked_sub(1)
                .and_then(|i| Some((i, number(&lower[i])?)));
            let (used, count) = after.or(before)?;
            let mut file = None;
            for (i, word) in words.iter().enumerate() {
                if i == at || i == used || small(&lower[i]) {
                    continue;
                }
                let path = word.contains(['.', '/']) || std::path::Path::new(word).exists();
                if !path || file.replace(*word).is_some() {
                    return None;
                }
            }
            let file = file?;
            let comma = file.to_ascii_lowercase().ends_with(".csv");
            let form = pick(match (tool, comma) {
                ("cut", true) => "-d , -f {count} {file}",
                ("cut", false) => "-f {count} {file}",
                (_, true) => "-t , -k {count} {file}",
                (_, false) => "-k {count} {file}",
            })?;
            Some((form, values(&[("count", &count), ("file", file)])))
        }
        "dig" => {
            let (mut record, mut host) = (None, None);
            let mut i = 0;
            while i < words.len() {
                let word = lower[i].as_str();
                let next = lower.get(i + 1).map(String::as_str).unwrap_or("");
                let server = matches!(next, "server" | "servers");
                let kind = match word {
                    "mail" if server => Some(("MX", 2)),
                    "name" if server => Some(("NS", 2)),
                    "nameserver" | "nameservers" => Some(("NS", 1)),
                    "ipv6" if matches!(next, "address" | "addresses") => Some(("AAAA", 2)),
                    // "a" is a small word unless it is the record.
                    "a" if next != "record" && next != "records" => None,
                    w => RECORDS
                        .iter()
                        .find(|r| r.eq_ignore_ascii_case(w))
                        .map(|r| (*r, 1)),
                };
                if let Some((kind, used)) = kind {
                    if record.replace(kind).is_some() {
                        return None;
                    }
                    i += used;
                    continue;
                }
                if word.contains('.') && !word.contains(['/', '@']) {
                    if host.replace(words[i]).is_some() {
                        return None;
                    }
                } else if !small(word) {
                    return None;
                }
                i += 1;
            }
            Some((
                pick("-t {record} {host}")?,
                values(&[("record", record?), ("host", host?)]),
            ))
        }
        "lsof" => {
            let network = lower.iter().any(|w| w == "network" || w == "internet");
            let known = |w: &String| {
                small(w)
                    || [
                        "network",
                        "internet",
                        "connection",
                        "connections",
                        "files",
                        "sockets",
                        "program",
                        "programs",
                        "process",
                        "processes",
                    ]
                    .contains(&w.as_str())
            };
            (network && lower.iter().all(known))
                .then(|| Some((pick("-i")?, BTreeMap::new())))
                .flatten()
        }
        "journalctl" => {
            const LOG: &[&str] = &[
                "journal", "log", "logs", "message", "messages", "entries", "system",
            ];
            let skip = |w: &str| small(w) || LOG.contains(&w);
            if lower.iter().any(|w| w == "error" || w == "errors") {
                let known = |w: &String| skip(w) || w == "error" || w == "errors";
                return lower
                    .iter()
                    .all(known)
                    .then(|| Some((pick("-p err")?, BTreeMap::new())))
                    .flatten();
            }
            // "the logs of the ssh service", "messages of service ssh".
            let service = |w: &str| w == "service" || w == "unit";
            if !lower.iter().any(|w| service(w)) {
                return None;
            }
            let mut names = words
                .iter()
                .zip(&lower)
                .filter(|(_, l)| !skip(l) && !service(l));
            let (Some((unit, _)), None) = (names.next(), names.next()) else {
                return None;
            };
            is_unit(unit)
                .then(|| Some((pick("-u {unit}")?, values(&[("unit", unit)]))))
                .flatten()
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn command(tool: &str, step: &str) -> Option<String> {
        read(tool, step)
            .map(|(r, values)| format!("{} {}", r.tool, crate::shortcuts::fill(r.args, &values)))
    }

    #[test]
    fn test_requests() {
        for (tool, step, want) in [
            (
                "cut",
                "show the first column of people.csv with cut",
                "cut -d , -f 1 people.csv",
            ),
            (
                "cut",
                "get column 3 of data.tsv using cut",
                "cut -f 3 data.tsv",
            ),
            (
                "cut",
                "print the 2nd field in a.csv with cut",
                "cut -d , -f 2 a.csv",
            ),
            (
                "sort",
                "sort people.csv by column 2",
                "sort -t , -k 2 people.csv",
            ),
            (
                "sort",
                "sort notes.txt by the third column",
                "sort -k 3 notes.txt",
            ),
            (
                "dig",
                "get the mail servers of example.com with dig",
                "dig -t MX example.com",
            ),
            (
                "dig",
                "show the TXT records for example.com with dig",
                "dig -t TXT example.com",
            ),
            (
                "dig",
                "dig the a record of example.com",
                "dig -t A example.com",
            ),
            (
                "dig",
                "find the name servers of example.com with dig",
                "dig -t NS example.com",
            ),
            ("lsof", "show the network connections with lsof", "lsof -i"),
            (
                "lsof",
                "which programs are using the internet, use lsof",
                "lsof -i",
            ),
            (
                "dig",
                "which mail server does example.com use, ask dig",
                "dig -t MX example.com",
            ),
            (
                "journalctl",
                "are there any errors in the log, use journalctl",
                "journalctl -p err",
            ),
            (
                "journalctl",
                "show only errors with journalctl",
                "journalctl -p err",
            ),
            (
                "journalctl",
                "show the logs of the ssh service with journalctl",
                "journalctl -u ssh",
            ),
        ] {
            assert_eq!(command(tool, step).as_deref(), Some(want), "{step}");
        }
    }

    /// Nothing asked for is dropped: a word it does not understand means no command.
    #[test]
    fn test_what_is_not_understood_is_refused() {
        for (tool, step) in [
            ("cut", "show the first 2 columns of people.csv with cut"),
            ("cut", "show column 2 and 3 of people.csv with cut"),
            ("cut", "show the first column with cut"),
            ("cut", "delete the first column of people.csv with cut"),
            ("sort", "sort people.csv by column 2 backwards"),
            ("sort", "sort people.csv by column 0"),
            ("dig", "look up example.com with dig"),
            (
                "dig",
                "get the mail servers of example.com and example.org with dig",
            ),
            (
                "dig",
                "get the mail servers of example.com from @8.8.8.8 with dig",
            ),
            ("lsof", "kill the network connections with lsof"),
            ("journalctl", "show the last 10 errors with journalctl"),
            ("journalctl", "restart the ssh service with journalctl"),
        ] {
            assert_eq!(command(tool, step), None, "{step}");
        }
    }

    /// Every form can be learned and passes the safety check in its own shape, and none has an
    /// option known to write or run something.
    #[test]
    fn test_forms_pass_the_check() {
        for r in REVIEWED {
            let form = format!("{} {}", r.tool, r.args);
            assert!(is_reviewed(&form));
            assert!(
                crate::safety::learned_form_problem(&form).is_none(),
                "{form}"
            );
            let pairs = [
                ("count", "2"),
                ("file", "a.csv"),
                ("record", "MX"),
                ("host", "example.com"),
                ("unit", "ssh"),
            ];
            let values: BTreeMap<String, String> = pairs
                .iter()
                .filter(|(n, _)| r.args.contains(&format!("{{{n}}}")))
                .map(|(n, v)| (n.to_string(), v.to_string()))
                .collect();
            let filled = crate::shortcuts::fill(&form, &values);
            let forms = [form.clone()];
            crate::safety::check_with(&filled, &values, None, &forms)
                .unwrap_or_else(|e| panic!("{filled}: {e}"));
            for bad in ["-o", "-T", "--compress-program", "-f file", "--files0-from"] {
                assert!(!r.args.contains(bad) || r.tool == "cut", "{form}");
            }
        }
    }
}
