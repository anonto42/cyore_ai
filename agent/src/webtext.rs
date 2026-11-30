// Making web answers readable (add-tool-help). Lightpanda prints a page as Markdown, which is
// full of link targets, escaped punctuation, citation marks and table pipes, and Shodan's
// InternetDB answers with one line of JSON. This module turns both into plain text for the
// terminal. It only changes what is *shown*: the command, its check and its exit status are
// decided before it runs, and nothing here can make anything run.

use crate::runner::{Captured, RunOutcome};

/// Where `shodan` looks things up (the URL prefix of its Lightpanda fetch).
pub const INTERNETDB: &str = "https://internetdb.shodan.io/";

/// Rewrite a finished `lightpanda` run for display: Shodan answers become a summary, other pages
/// readable text, and HTTP errors a plain sentence. Other programs are returned unchanged.
pub fn present(program: &str, args: &[String], outcome: RunOutcome) -> RunOutcome {
    if program != "lightpanda" {
        return outcome;
    }
    let url = args.last().map(String::as_str).unwrap_or("");
    let shodan = url.strip_prefix(INTERNETDB);
    match outcome {
        RunOutcome::Finished {
            code,
            stdout,
            stderr,
        } => {
            // A Shodan answer, even "No information available", is a result, not a failure.
            if let Some(text) = shodan.and_then(|ip| shodan_summary(ip, &stdout.text)) {
                return RunOutcome::Finished {
                    code: Some(0),
                    stdout: Captured {
                        text,
                        ..Captured::default()
                    },
                    stderr: Captured::default(),
                };
            }
            let stderr = match code {
                Some(0) => stderr,
                _ => Captured {
                    text: http_error(&stderr.text).unwrap_or(stderr.text),
                    ..stderr
                },
            };
            RunOutcome::Finished {
                code,
                stdout: Captured {
                    text: clean_markdown(&stdout.text),
                    ..stdout
                },
                stderr,
            }
        }
        other => other,
    }
}

/// Lightpanda logs a failed page as `… msg="page http error" … status=404`. Turn that into a
/// sentence; `None` if there is no status in the log.
fn http_error(log: &str) -> Option<String> {
    let status: u16 = log
        .split_whitespace()
        .find_map(|w| w.strip_prefix("status="))?
        .parse()
        .ok()?;
    let meaning = match status {
        400 => "the request was not understood",
        401 | 403 => "the site refused access",
        404 => "the page does not exist",
        410 => "the page was removed",
        429 => "too many requests: wait a little and try again",
        500..=599 => "the site has a problem on its side",
        _ => "the site did not return the page",
    };
    Some(format!("The site answered HTTP {status}: {meaning}.\n"))
}

/// Shodan InternetDB's JSON as a short summary, or `None` if `text` holds no JSON object.
pub fn shodan_summary(ip: &str, text: &str) -> Option<String> {
    let start = text.find('{')?;
    let end = text.rfind('}')?;
    let value: serde_json::Value = serde_json::from_str(text.get(start..=end)?).ok()?;
    if let Some(detail) = value.get("detail").and_then(|d| d.as_str()) {
        return Some(format!(
            "Shodan has no information on {ip} ({detail}): its scans have not found anything open there.\n"
        ));
    }
    let list = |key: &str, clean: fn(&str) -> String| -> String {
        let items: Vec<String> = value
            .get(key)
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .map(|x| match x {
                        serde_json::Value::String(s) => clean(s),
                        other => other.to_string(),
                    })
                    .collect()
            })
            .unwrap_or_default();
        if items.is_empty() {
            "none".to_string()
        } else {
            items.join(", ")
        }
    };
    // `cpe:/a:cloudflare:cloudflare` → `cloudflare:cloudflare` (vendor:product).
    let software = |s: &str| {
        s.trim_start_matches("cpe:/")
            .trim_start_matches("cpe:2.3:")
            .split_once(':')
            .map_or(s, |(_, rest)| rest)
            .to_string()
    };
    let same = |s: &str| s.to_string();
    Some(format!(
        "Shodan InternetDB on {ip} (from Shodan's own earlier scans; {ip} was not contacted):\n\
         Open ports:   {}\n\
         Hostnames:    {}\n\
         Software:     {}\n\
         Tags:         {}\n\
         Known vulns:  {}\n",
        list("ports", same),
        list("hostnames", same),
        list("cpes", software),
        list("tags", same),
        list("vulns", same),
    ))
}

/// Markdown as plain text: links become their text, images and code fences go, escaped
/// punctuation is unescaped, citation marks (`[1]`, `[note 2]`) are dropped, table rows become
/// `name: value` lines, and runs of blank lines become one.
pub fn clean_markdown(text: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    for raw in text.lines() {
        let trimmed = raw.trim();
        if trimmed.starts_with("```") {
            continue;
        }
        let line = if trimmed.starts_with('|') {
            // Separator rows (`|---|`) and empty cells leave nothing: no blank line either.
            let row = table_row(trimmed);
            if row.is_empty() {
                continue;
            }
            row
        } else {
            // A list item that ended a table cell keeps the cell's closing `|`: drop it.
            drop_citations(&unescape(&strip_links(raw)))
                .trim_end()
                .trim_end_matches('|')
                .trim_end()
                .to_string()
        };
        // Lines with nothing left but list or table marks say nothing.
        if !line.is_empty() && line.chars().all(|c| matches!(c, '-' | '|' | ' ' | '*')) {
            continue;
        }
        if line.trim().is_empty() && out.last().is_none_or(|l| l.trim().is_empty()) {
            continue;
        }
        out.push(line);
    }
    while out.last().is_some_and(|l| l.trim().is_empty()) {
        out.pop();
    }
    if out.is_empty() {
        String::new()
    } else {
        out.join("\n") + "\n"
    }
}

/// `| [Paradigms](…) | Multi-paradigm |` → `Paradigms: Multi-paradigm`; a separator row
/// (`|---|`) or an empty row → "".
fn table_row(row: &str) -> String {
    let cells: Vec<String> = row
        .trim_matches('|')
        .split('|')
        .map(|c| {
            drop_citations(&unescape(&strip_links(c)))
                .trim()
                .to_string()
        })
        .filter(|c| !c.is_empty() && !c.chars().all(|ch| matches!(ch, '-' | ':')))
        .collect();
    match cells.as_slice() {
        [] => String::new(),
        [only] => only.clone(),
        [name, rest @ ..] => format!("{name}: {}", rest.join(" · ")),
    }
}

/// `[text](url)` → `text`, `![alt](url)` and `[](url)` → nothing. Brackets and parentheses
/// may nest (`[C\#](…/C_Sharp_(programming_language))`).
fn strip_links(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let image = chars[i] == '!' && chars.get(i + 1) == Some(&'[');
        let start = if image { i + 1 } else { i };
        // `[text](url)`: the closing `]`, then `(`, then the closing `)`.
        let link = (chars[start] == '[' && (start == 0 || chars[start - 1] != '\\'))
            .then(|| matching(&chars, start, '[', ']'))
            .flatten()
            .filter(|&close| chars.get(close + 1) == Some(&'('))
            .and_then(|close| Some((close, matching(&chars, close + 1, '(', ')')?)));
        if let Some((close, end)) = link {
            if !image {
                let inner: String = chars[start + 1..close].iter().collect();
                out.push_str(&strip_links(&inner));
            }
            i = end + 1;
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

/// The index of the bracket that closes the one at `open`, skipping escaped (`\]`) ones.
fn matching(chars: &[char], open: usize, left: char, right: char) -> Option<usize> {
    let mut depth = 0;
    let mut i = open;
    while i < chars.len() {
        match chars[i] {
            '\\' => i += 1, // skip the escaped character
            c if c == left => depth += 1,
            c if c == right => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// `\-` → `-`, `\[` → `[`, …: Markdown escapes of punctuation.
fn unescape(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' && chars.peek().is_some_and(|n| n.is_ascii_punctuation()) {
            continue;
        }
        out.push(c);
    }
    out
}

/// Drop Wikipedia citation marks: `[1]`, `[23]`, `[note 1]`, `[a]`, `[citation needed]`.
fn drop_citations(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(open) = rest.find('[') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        match after.find(']') {
            Some(close) if is_citation(&after[..close]) => rest = &after[close + 1..],
            _ => {
                out.push('[');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

fn is_citation(mark: &str) -> bool {
    let number = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    number(mark)
        || mark.strip_prefix("note ").is_some_and(number)
        || (mark.len() == 1 && mark.bytes().all(|b| b.is_ascii_lowercase()))
        || mark == "citation needed"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_links_images_and_escapes() {
        assert_eq!(
            strip_links("see [Rust](https://x/Rust_(lang)) now"),
            "see Rust now"
        );
        assert_eq!(strip_links("[](https://x/logo.svg)logo"), "logo");
        assert_eq!(strip_links("![alt](https://x/a.png)"), "");
        assert_eq!(strip_links("[C\\#](https://x/C_Sharp_(p))"), "C\\#");
        assert_eq!(strip_links("an [unclosed bracket"), "an [unclosed bracket");
        assert_eq!(
            unescape("Multi\\-paradigm \\(2012\\)"),
            "Multi-paradigm (2012)"
        );
        assert_eq!(
            drop_citations("born 1990[1][note 2] in X[a][citation needed]. [Keep] this"),
            "born 1990 in X. [Keep] this"
        );
    }

    #[test]
    fn test_clean_markdown() {
        let page = "\n\n| Rust |\n|---|\n| [Paradigms](https://x) | [Multi\\-paradigm](https://y): [concurrent](https://z) |\n| First appeared | 2012[\\[1\\]](https://c) |\n\n\n\nRust is a language.[2]\n```\n-\n";
        assert_eq!(
            clean_markdown(page),
            "Rust\nParadigms: Multi-paradigm: concurrent\nFirst appeared: 2012\n\nRust is a language.\n"
        );
        assert_eq!(clean_markdown("\n\n"), "");
    }

    #[test]
    fn test_shodan_summary() {
        let json = "```\n{\"cpes\":[\"cpe:/a:cloudflare:cloudflare\"],\"hostnames\":[\"one.one.one.one\"],\"ip\":\"1.1.1.1\",\"ports\":[53,443],\"tags\":[],\"vulns\":[]}\n```";
        let text = shodan_summary("1.1.1.1", json).unwrap();
        assert!(text.contains("Open ports:   53, 443"), "{text}");
        assert!(text.contains("Hostnames:    one.one.one.one"), "{text}");
        assert!(
            text.contains("Software:     cloudflare:cloudflare"),
            "{text}"
        );
        assert!(text.contains("Tags:         none"), "{text}");
        let none = shodan_summary("1.2.3.4", "{\"detail\":\"No information available\"}").unwrap();
        assert!(none.contains("no information on 1.2.3.4"), "{none}");
        assert_eq!(shodan_summary("1.1.1.1", "not json"), None);
    }

    #[test]
    fn test_present() {
        let url = format!("{INTERNETDB}1.2.3.4");
        let failed = RunOutcome::Finished {
            code: Some(22),
            stdout: Captured {
                text: "{\"detail\":\"No information available\"}".into(),
                ..Captured::default()
            },
            stderr: Captured {
                text: "$level=error status=404\n".into(),
                ..Captured::default()
            },
        };
        // No data is an answer, not a failure.
        match present("lightpanda", &[url], failed.clone()) {
            RunOutcome::Finished { code, stdout, .. } => {
                assert_eq!(code, Some(0));
                assert!(stdout.text.contains("no information"));
            }
            other => panic!("{other:?}"),
        }
        // Another page's HTTP error becomes a sentence.
        match present("lightpanda", &["https://x/404".into()], failed.clone()) {
            RunOutcome::Finished { code, stderr, .. } => {
                assert_eq!(code, Some(22));
                assert_eq!(
                    stderr.text,
                    "The site answered HTTP 404: the page does not exist.\n"
                );
            }
            other => panic!("{other:?}"),
        }
        // Other programs are untouched.
        assert_eq!(present("ls", &[], failed.clone()), failed);
    }
}
