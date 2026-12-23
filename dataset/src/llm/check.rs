// Check fine-tuning files before they are uploaded anywhere (add-llm-data, design.md section 4).
//
// A fine-tuning service rejects a whole file for one broken line, and accepts without a word a
// file that leaks an API key or tests on its own training prompts. These checks catch both kinds
// here, with line numbers.
//
// Errors (the file should not be used):     Warnings (look, then decide):
//   not JSON / not an object                  an email address or a phone number
//   missing, empty or wrong fields            the same prompt twice in one file
//   wrong turn order                          a line longer than --max-chars
//   a secret (API key, token, private key)
//   the same line twice in a file
//   a prompt in two of the files (a leak between train and validation)
//
// No regex crate: each pattern is a small scanner with its own tests. They prefer missing an odd
// case to crying wolf: a check that flags every `ps` output would soon be ignored.

use std::collections::HashMap;

use serde_json::Value;

use crate::llm::format::{self, Format, Record};
use crate::llm::normalise_prompt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Warning,
    Error,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Issue {
    pub severity: Severity,
    /// A short name for the kind of problem (for the summary counts).
    pub kind: &'static str,
    pub file: String,
    /// 1-based line number.
    pub line: usize,
    pub message: String,
}

/// What one file held.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FileSummary {
    pub file: String,
    pub format: Option<Format>,
    /// Non-empty lines read.
    pub rows: usize,
    /// Rows that passed the format's checks.
    pub good_rows: usize,
    /// Exchanges in the good rows (more than rows when conversations have several turns).
    pub turns: usize,
    pub longest_line: usize,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Report {
    pub files: Vec<FileSummary>,
    pub issues: Vec<Issue>,
}

impl Report {
    pub fn count(&self, severity: Severity) -> usize {
        self.issues
            .iter()
            .filter(|i| i.severity == severity)
            .count()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    /// None: tell each file's format from its first line.
    pub format: Option<Format>,
    /// Lines longer than this (in characters) get a warning.
    pub max_chars: usize,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            format: None,
            max_chars: 32_000,
        }
    }
}

/// Check files given as (name, contents). Prompts are compared across all of them, so pass
/// train and validation together to find leaks between them.
pub fn check(files: &[(String, String)], options: &Options) -> Report {
    let mut report = Report::default();
    // Normalised first prompt → (file index, line) where it was first seen.
    let mut prompts_seen: HashMap<String, (usize, usize)> = HashMap::new();

    for (index, (name, contents)) in files.iter().enumerate() {
        let mut summary = FileSummary {
            file: name.clone(),
            format: options.format,
            ..FileSummary::default()
        };
        let mut issue = |severity, kind, line, message: String| {
            report.issues.push(Issue {
                severity,
                kind,
                file: name.clone(),
                line,
                message,
            })
        };
        let mut lines_seen: HashMap<&str, usize> = HashMap::new();

        for (n, raw) in contents.lines().enumerate() {
            let n = n + 1;
            let line = raw.trim();
            if line.is_empty() {
                continue;
            }
            summary.rows += 1;
            summary.longest_line = summary.longest_line.max(line.chars().count());

            if line.chars().count() > options.max_chars {
                issue(
                    Severity::Warning,
                    "long line",
                    n,
                    format!("longer than {} characters", options.max_chars),
                );
            }
            if let Some(first) = lines_seen.insert(line, n) {
                issue(
                    Severity::Error,
                    "duplicate line",
                    n,
                    format!("the same line as line {first}"),
                );
            }

            let value: Value = match serde_json::from_str(line) {
                Ok(v) => v,
                Err(e) => {
                    issue(Severity::Error, "not JSON", n, e.to_string());
                    // Still look for secrets: a broken line can leak as well as a good one.
                    scan_text(line, &mut |sev, kind, msg| issue(sev, kind, n, msg));
                    continue;
                }
            };
            let format = match summary.format.or_else(|| Format::detect(&value)) {
                Some(f) => {
                    summary.format = Some(f);
                    f
                }
                None => {
                    issue(
                        Severity::Error,
                        "unknown format",
                        n,
                        "cannot tell the format from this line's keys; pass --format".into(),
                    );
                    continue;
                }
            };
            let record = match format::read(&value, format) {
                Ok(r) => r,
                Err(e) => {
                    issue(Severity::Error, "bad row", n, e);
                    scan_text(line, &mut |sev, kind, msg| issue(sev, kind, n, msg));
                    continue;
                }
            };
            summary.good_rows += 1;
            summary.turns += match &record {
                Record::Chat(c) => c.turns.len(),
                Record::Preference { .. } => 1,
            };
            for text in record.texts() {
                scan_text(text, &mut |sev, kind, msg| issue(sev, kind, n, msg));
            }

            let prompt = normalise_prompt(record.first_prompt());
            match prompts_seen.get(&prompt) {
                Some(&(file, line)) if file == index => issue(
                    Severity::Warning,
                    "repeated prompt",
                    n,
                    format!("the same first prompt as line {line}"),
                ),
                Some(&(file, line)) => issue(
                    Severity::Error,
                    "leak",
                    n,
                    format!(
                        "this prompt is also in {} line {line}: a model would be tested on \
                         what it trained on",
                        files[file].0
                    ),
                ),
                None => {
                    prompts_seen.insert(prompt, (index, n));
                }
            }
        }
        report.files.push(summary);
    }
    report
}

/// Report the secrets and personal data in one piece of text (each kind once per text).
fn scan_text(text: &str, issue: &mut impl FnMut(Severity, &'static str, String)) {
    if let Some(what) = find_secret(text) {
        issue(
            Severity::Error,
            "secret",
            format!("looks like {what}: remove it, and revoke it if it is real"),
        );
    }
    if let Some(email) = find_email(text) {
        issue(
            Severity::Warning,
            "personal data",
            format!("an email address ({email}); use one at example.com if it is made up"),
        );
    }
    if let Some(phone) = find_phone(text) {
        issue(
            Severity::Warning,
            "personal data",
            format!("a phone number ({phone})"),
        );
    }
}

// ----- Secrets -----

/// Token prefixes of well-known services, and how many key characters must follow.
const KEY_PREFIXES: &[(&str, usize, &str)] = &[
    ("sk-ant-", 20, "an Anthropic API key"),
    ("sk-", 20, "an OpenAI-style API key"),
    ("ghp_", 30, "a GitHub token"),
    ("gho_", 30, "a GitHub token"),
    ("ghs_", 30, "a GitHub token"),
    ("github_pat_", 30, "a GitHub token"),
    ("glpat-", 20, "a GitLab token"),
    ("hf_", 30, "a Hugging Face token"),
    ("xoxb-", 20, "a Slack token"),
    ("xoxp-", 20, "a Slack token"),
    ("AIza", 35, "a Google API key"),
];

fn is_key_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

/// What kind of secret `text` seems to hold, if any.
pub fn find_secret(text: &str) -> Option<&'static str> {
    if text.contains("-----BEGIN ") && text.contains("PRIVATE KEY-----") {
        return Some("a private key");
    }
    for &(prefix, min_len, what) in KEY_PREFIXES {
        for (at, _) in text.match_indices(prefix) {
            // The prefix must start a word: "task-" is not "sk-".
            if text[..at].chars().next_back().is_some_and(is_key_char) {
                continue;
            }
            let body: String = text[at + prefix.len()..]
                .chars()
                .take_while(|&c| is_key_char(c))
                .collect();
            // Real keys are long and mix letters with digits; "sk-learn-is-a-python-library"
            // is long but has no digit.
            let has_digit = body.chars().any(|c| c.is_ascii_digit());
            let has_letter = body.chars().any(|c| c.is_ascii_alphabetic());
            if body.len() >= min_len && has_digit && has_letter {
                return Some(what);
            }
        }
    }
    // AWS access key ids: AKIA + exactly 16 capitals or digits.
    for (at, _) in text.match_indices("AKIA") {
        let before_ok = !text[..at].chars().next_back().is_some_and(is_key_char);
        let body: String = text[at + 4..]
            .chars()
            .take_while(|&c| is_key_char(c))
            .collect();
        if before_ok
            && body.len() == 16
            && body
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        {
            return Some("an AWS access key");
        }
    }
    None
}

// ----- Personal data -----

/// Domains that are reserved for examples (RFC 2606) or are not a person: an address there is
/// not personal data.
fn is_example_domain(domain: &str) -> bool {
    let d = domain.to_lowercase();
    ["example.com", "example.org", "example.net"].contains(&d.as_str())
        || [".example", ".test", ".invalid", ".localhost", ".local"]
            .iter()
            .any(|end| d.ends_with(end))
        || d.ends_with("users.noreply.github.com")
}

/// The first email-like address in `text` that could be a real person's.
pub fn find_email(text: &str) -> Option<String> {
    let local_char = |c: char| c.is_ascii_alphanumeric() || "._%+-".contains(c);
    let domain_char = |c: char| c.is_ascii_alphanumeric() || c == '.' || c == '-';
    for (at, _) in text.match_indices('@') {
        let local: String = {
            let mut l: Vec<char> = text[..at]
                .chars()
                .rev()
                .take_while(|&c| local_char(c))
                .collect();
            l.reverse();
            l.into_iter().collect()
        };
        let domain: String = text[at + 1..]
            .chars()
            .take_while(|&c| domain_char(c))
            .collect();
        let domain = domain.trim_end_matches(['.', '-']);
        let Some((_, tld)) = domain.rsplit_once('.') else {
            continue;
        };
        // `git@github.com:me/repo` is an SSH remote, not a mailbox.
        if local.is_empty()
            || local == "git"
            || tld.len() < 2
            || !tld.chars().all(|c| c.is_ascii_alphabetic())
            || is_example_domain(domain)
        {
            continue;
        }
        return Some(format!("{local}@{domain}"));
    }
    None
}

/// The first phone number in `text`, in one of the shapes people write them:
///   555-123-4567, 555.123.4567, (555) 123-4567, +44 20 7946 0958, +1-555-123-4567.
/// Dates, times, IP addresses, versions and columns of numbers do not have these shapes.
pub fn find_phone(text: &str) -> Option<String> {
    let b = text.as_bytes();
    let digits_at = |i: usize| {
        b[i.min(b.len())..]
            .iter()
            .take_while(|c| c.is_ascii_digit())
            .count()
    };
    // A number must not continue a word, a path or another number on either side.
    let free_before =
        |i: usize| i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b"._-/:+".contains(&b[i - 1]));
    let free_after = |i: usize| {
        i >= b.len()
            || !(b[i].is_ascii_alphanumeric()
                || (b"._-/".contains(&b[i]) && b.get(i + 1).is_some_and(u8::is_ascii_digit)))
    };
    let found = |start: usize, end: usize| Some(text[start..end].to_string());

    for i in 0..b.len() {
        // 555-123-4567 or 555.123.4567 (the same separator twice).
        if b[i].is_ascii_digit() && free_before(i) && digits_at(i) == 3 {
            let sep = b.get(i + 3).copied();
            if matches!(sep, Some(b'-' | b'.'))
                && digits_at(i + 4) == 3
                && b.get(i + 7).copied() == sep
                && digits_at(i + 8) == 4
                && free_after(i + 12)
            {
                return found(i, i + 12);
            }
        }
        // (555) 123-4567
        if b[i] == b'(' && free_before(i) && digits_at(i + 1) == 3 && b.get(i + 4) == Some(&b')') {
            let mut j = i + 5;
            if b.get(j) == Some(&b' ') {
                j += 1;
            }
            if digits_at(j) == 3
                && matches!(b.get(j + 3), Some(b'-' | b'.' | b' '))
                && digits_at(j + 4) == 4
                && free_after(j + 8)
            {
                return found(i, j + 8);
            }
        }
        // +44 20 7946 0958: a +, then groups of digits split by single spaces or dashes,
        // 10 to 15 digits in all (the international limit), at least two groups.
        if b[i] == b'+' && free_before(i) && digits_at(i + 1) > 0 {
            let mut j = i + 1;
            let (mut digits, mut groups) = (0, 0);
            loop {
                let run = digits_at(j);
                if run == 0 {
                    break;
                }
                digits += run;
                groups += 1;
                j += run;
                if matches!(b.get(j), Some(b' ' | b'-')) && digits_at(j + 1) > 0 {
                    j += 1;
                } else {
                    break;
                }
            }
            if (10..=15).contains(&digits) && groups >= 2 && free_after(j) {
                return found(i, j);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str, lines: &[&str]) -> (String, String) {
        (name.to_string(), lines.join("\n"))
    }

    fn chat(user: &str, answer: &str) -> String {
        serde_json::json!({"messages": [
            {"role": "user", "content": user},
            {"role": "assistant", "content": answer}
        ]})
        .to_string()
    }

    fn kinds(report: &Report) -> Vec<&'static str> {
        report.issues.iter().map(|i| i.kind).collect()
    }

    #[test]
    fn test_clean_file_passes() {
        let r = check(
            &[file(
                "t",
                &[
                    &chat("show files", "ls -la"),
                    "",
                    &chat("disk use", "df -h"),
                ],
            )],
            &Options::default(),
        );
        assert!(r.issues.is_empty(), "{:?}", r.issues);
        assert_eq!(r.files[0].rows, 2);
        assert_eq!(r.files[0].good_rows, 2);
        assert_eq!(r.files[0].format, Some(Format::Messages));
    }

    #[test]
    fn test_broken_and_bad_lines_are_errors() {
        let r = check(
            &[file(
                "t",
                &[
                    "{not json",
                    r#"{"messages":[{"role":"user","content":"x"}]}"#,
                    r#"{"what":"ever"}"#,
                ],
            )],
            &Options {
                format: Some(Format::Messages),
                ..Options::default()
            },
        );
        assert_eq!(kinds(&r), ["not JSON", "bad row", "bad row"]);
        assert_eq!(r.issues[1].line, 2);
        assert_eq!(r.count(Severity::Error), 3);
    }

    #[test]
    fn test_unknown_format_is_reported() {
        let r = check(&[file("t", &[r#"{"text":"x"}"#])], &Options::default());
        assert_eq!(kinds(&r), ["unknown format"]);
    }

    #[test]
    fn test_duplicates_and_leaks() {
        let a = chat("show files", "ls -la");
        let r = check(
            &[
                file("train", &[&a, &a, &chat("Show  FILES", "ls")]),
                file("validation", &[&chat("show files", "ls -l")]),
            ],
            &Options::default(),
        );
        assert_eq!(
            kinds(&r),
            [
                "duplicate line",
                "repeated prompt",
                "repeated prompt",
                "leak"
            ]
        );
        let leak = r.issues.last().unwrap();
        assert_eq!(
            (leak.file.as_str(), leak.severity),
            ("validation", Severity::Error)
        );
        assert!(leak.message.contains("train line 1"));
    }

    #[test]
    fn test_long_line_warning() {
        let r = check(
            &[file("t", &[&chat("x", &"y".repeat(100))])],
            &Options {
                max_chars: 50,
                ..Options::default()
            },
        );
        assert_eq!(kinds(&r), ["long line"]);
        assert_eq!(r.issues[0].severity, Severity::Warning);
    }

    #[test]
    fn test_secret_in_a_row_is_an_error() {
        let r = check(
            &[file(
                "t",
                &[&chat("my key", "sk-abc123def456ghi789jkl012mno")],
            )],
            &Options::default(),
        );
        assert_eq!(kinds(&r), ["secret"]);
        assert_eq!(r.count(Severity::Error), 1);
    }

    #[test]
    fn test_find_secret() {
        assert_eq!(
            find_secret("key: sk-abc123def456ghi789jkl012mno"),
            Some("an OpenAI-style API key")
        );
        assert_eq!(
            find_secret("sk-ant-api03-AbCdEf1234567890AbCdEf"),
            Some("an Anthropic API key")
        );
        assert_eq!(
            find_secret("token ghp_aBcDeF1234567890aBcDeF1234567890ab"),
            Some("a GitHub token")
        );
        assert_eq!(
            find_secret("AKIAIOSFODNN7EXAMPLE"),
            Some("an AWS access key")
        );
        assert_eq!(
            find_secret("-----BEGIN OPENSSH PRIVATE KEY-----\nabc"),
            Some("a private key")
        );
        // Not secrets.
        for clean in [
            "task-runner-with-a-very-long-name-12345",
            "pip install sk-learn-is-a-python-library-for-ml",
            "sk-short1",
            "the hf_ prefix",
            "AKIA is how AWS key ids start",
            "-----BEGIN CERTIFICATE-----",
        ] {
            assert_eq!(find_secret(clean), None, "{clean}");
        }
    }

    #[test]
    fn test_find_email() {
        assert_eq!(
            find_email("mail jane.doe+x@company.co.uk today").as_deref(),
            Some("jane.doe+x@company.co.uk")
        );
        for clean in [
            "git clone git@github.com:me/repo.git",
            "write to user@example.com",
            "ssh admin@server.test",
            "123+me@users.noreply.github.com",
            "ssh root@192.168.1.10",
            "scp file me@host:/tmp",
            "a lone @ sign",
        ] {
            assert_eq!(find_email(clean), None, "{clean}");
        }
    }

    #[test]
    fn test_find_phone() {
        for (text, phone) in [
            ("call 555-123-4567 now", "555-123-4567"),
            ("555.123.4567", "555.123.4567"),
            ("tel (555) 123-4567.", "(555) 123-4567"),
            ("office +44 20 7946 0958", "+44 20 7946 0958"),
            ("+1-555-123-4567", "+1-555-123-4567"),
        ] {
            assert_eq!(find_phone(text).as_deref(), Some(phone), "{text}");
        }
        for clean in [
            "2024-01-15 10:30:45",
            "ip 192.168.100.1 and 10.0.0.254",
            "kali 8845 9.7 22.7 11497188 1904214 pts/1",
            "find . -size +100M",
            "version 1.2.3",
            "uuid 123e4567-e89b-12d3-a456-426614174000",
            "555-123-45678",
            "1555-123-4567",
            "chmod +x run.sh",
            "+1 2",
        ] {
            assert_eq!(find_phone(clean), None, "{clean}");
        }
    }
}
