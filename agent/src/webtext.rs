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
/// Lightpanda's own log lines (`$time=… $scope=page_error $level=warn …`: a page's script
/// errors, navigation notes) say nothing about the page; after a successful fetch they are
/// dropped, the rest of stderr is kept.
pub fn without_browser_log(stderr: Captured) -> Captured {
    let kept: Vec<&str> = stderr
        .text
        .lines()
        .filter(|l| !(l.starts_with("$time=") && l.contains("$scope=")))
        .collect();
    let mut text = kept.join("\n");
    if !text.is_empty() {
        text.push('\n');
    }
    Captured { text, ..stderr }
}

/// How much of a page `web open` prints (a report summarises the whole page).
pub const PAGE_SHOWN_LINES: usize = 200;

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
                Some(0) => without_browser_log(stderr),
                _ => Captured {
                    text: http_error(&stderr.text).unwrap_or(stderr.text),
                    ..stderr
                },
            };
            // The page is read whole (runner::WEB_MAX_BYTES); what is printed is its start.
            let text = clean_markdown(&stdout.text);
            let lines: Vec<&str> = text.lines().collect();
            let more = lines.len().saturating_sub(PAGE_SHOWN_LINES);
            let text = if more > 0 {
                lines[..PAGE_SHOWN_LINES].join("\n") + "\n"
            } else {
                text
            };
            RunOutcome::Finished {
                code,
                stdout: Captured {
                    text,
                    omitted_lines: stdout.omitted_lines + more,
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

/// Words too common to say what an article is about (for the summary's scoring).
const STOPWORDS: &[&str] = &[
    "a", "an", "the", "and", "or", "but", "of", "in", "on", "at", "to", "for", "from", "by",
    "with", "as", "is", "was", "are", "were", "be", "been", "being", "it", "its", "this", "that",
    "these", "those", "he", "she", "his", "her", "they", "their", "them", "which", "who", "whom",
    "also", "has", "had", "have", "not", "no", "into", "than", "then", "there", "after", "before",
    "during", "about", "over", "under", "such", "other", "more", "most", "can", "could", "would",
    "may", "one", "two", "first", "new", "s", "while", "both", "all", "some", "many", "between",
];

/// A report on a topic from a Wikipedia article read by Lightpanda (add-web-report), made by
/// Cyore's own code, no AI: the article's first sentence and its most important sentences
/// (extractive summary: a sentence scores by how often its meaningful words appear in the whole
/// article), key facts from the info box, the section headings, and the source.
/// How long a report is: "a short report", a normal one, or "a detailed report".
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum ReportSize {
    Short,
    #[default]
    Normal,
    Detailed,
}

impl ReportSize {
    /// (summary sentences, key facts, section names, read-more topics) for this size.
    fn limits(self) -> (usize, usize, usize, usize) {
        match self {
            ReportSize::Short => (3, 4, 6, 4),
            ReportSize::Normal => (5, 8, 12, 6),
            ReportSize::Detailed => (9, 14, 24, 10),
        }
    }
}

/// Section headings that are navigation or references, not article content, so they are left out of
/// the report's "In the article" list.
const NAV_SECTIONS: &[&str] = &[
    "see also",
    "references",
    "notes",
    "citations",
    "sources",
    "bibliography",
    "external links",
    "further reading",
    "footnotes",
    "works cited",
];

pub fn make_report(markdown: &str, topic: &str, url: &str, size: ReportSize) -> String {
    let (n_sentences, n_facts, n_sections, n_read_more) = size.limits();
    let mut facts: Vec<String> = Vec::new();
    let mut sections: Vec<String> = Vec::new();
    let mut lead: Vec<String> = Vec::new(); // paragraphs before the first section
    let mut body: Vec<String> = Vec::new(); // paragraphs after it
    let mut title = None;
    // The article proper starts with its subject in bold ("**Mount Everest** is …", "The
    // **Eiffel Tower** is …"). Prose before that line is captions and map notes from the info
    // box, so it is skipped (key facts are still read from the tables anywhere). Pages without
    // such a line are read from the top.
    let opens_article = |line: &str| {
        let line = line.trim();
        line.split_whitespace().count() >= 12
            && line
                .split_whitespace()
                .take(4)
                .any(|w| w.starts_with("**") || w.starts_with("\"**"))
    };
    let article_start = markdown.lines().position(opens_article).unwrap_or(0);
    for (index, raw) in markdown.lines().enumerate() {
        let line = raw.trim();
        if let Some(heading) = line
            .strip_prefix("## ")
            .or_else(|| line.strip_prefix("### "))
        {
            let heading = drop_citations(&unescape(&strip_links(heading)))
                .replace(['*', '_'], "")
                .trim()
                .to_string();
            // Navigation and reference sections ("See also", "References", …) are not content.
            if !heading.is_empty()
                && sections.len() < n_sections
                && !NAV_SECTIONS.contains(&heading.to_lowercase().as_str())
            {
                sections.push(heading);
            }
            continue;
        }
        if line.starts_with('|') {
            // Info box: "| Born | 23 June 1912 … |" → "Born: 23 June 1912 …".
            let row = table_row(line).replace('*', "");
            if row.contains(": ")
                && row.len() <= 140
                && facts.len() < n_facts
                && !facts.contains(&row)
            {
                facts.push(row);
            }
            continue;
        }
        if index < article_start {
            continue;
        }
        // List items ("- x", "* x"), other headings, quotes and code are not prose. (Bold text
        // "**Rust** is …" starts with `*` too, so a list item is a marker followed by a space.)
        let list = line.starts_with("- ") || line.starts_with("* ") || line == "-" || line == "*";
        // A project's page often says what it is in a quote under its name ("> A smarter cd
        // command"): on sites other than Wikipedia a quote is prose.
        let line = match line.strip_prefix("> ") {
            Some(quote) if !url.contains("wikipedia.org/") => quote.trim(),
            _ => line,
        };
        if list || line.starts_with(['#', '>']) || line.starts_with("```") {
            continue;
        }
        // The bold name at the start of the article is its real title.
        if title.is_none() {
            title = line.find("**").and_then(|start| {
                let len = line[start + 2..].find("**")?;
                Some(unescape(&line[start + 2..start + 2 + len]))
            });
        }
        let text = drop_citations(&unescape(&strip_links(line)))
            .replace("**", "")
            .replace(['*', '_'], "")
            // What is left of a removed pronunciation: "Turing (; 23 June 1912" → "(23 June".
            .replace("(; ", "(")
            .replace("( ", "(");
        let text = text.trim();
        let text = drop_pronunciation(text);
        // Prose only: real paragraphs, not the notes above an article ("This article is about
        // …", "For other uses, see …", "Not to be confused with …", "… redirects here").
        if text.split_whitespace().count() >= 12 && !is_note(&text) {
            if sections.is_empty() {
                lead.push(text.to_string());
            } else {
                body.push(text.to_string());
            }
        }
    }
    // Any other site (improve-research-and-basics): its bold text is not its title, and an
    // empty page is not a missing article.
    let wikipedia = url.contains("wikipedia.org/");
    // On another site (a program's own page: add-official-sources) bold text is often a link
    // or a slogan ("Download tmux 3.8a here"): it is the title only if it starts with the topic.
    let title = title.map(|t| strip_links(&t).trim().to_string());
    let names_topic = |t: &str| t.to_lowercase().starts_with(&topic.to_lowercase());
    let title = match title {
        Some(t) if wikipedia => t,
        Some(t) if t.split_whitespace().count() <= 8 && names_topic(&t) => t,
        _ => topic.to_string(),
    };
    let mut out = format!("Report: {title}\n\n");
    if lead.is_empty() && body.is_empty() && wikipedia {
        out.push_str(&format!(
            "Wikipedia has no single article for \"{topic}\". Try other words, or `web {topic}` to see its search results.\n"
        ));
    } else if lead.is_empty() && body.is_empty() {
        out.push_str("The page has no paragraphs of text to summarise (it may need JavaScript, or be mostly links).\n");
    } else {
        out.push_str("Summary\n");
        for sentence in summary(&lead, &body, &title, n_sentences) {
            out.push_str(&format!("  {sentence}\n"));
        }
    }
    if !facts.is_empty() {
        out.push_str("\nKey facts\n");
        for fact in &facts {
            out.push_str(&format!("  {fact}\n"));
        }
    }
    if !sections.is_empty() {
        out.push_str(&format!("\nIn the article\n  {}\n", sections.join(" · ")));
    }
    // A trail to follow: the next topics to research (add-deeper-research). Each can be the subject
    // of its own `research <topic>`, and a research session keeps the findings together.
    let more = read_more(markdown, &title, n_read_more);
    if !more.is_empty() {
        out.push_str(&format!("\nRead more\n  {}\n", more.join(" · ")));
    }
    let source = if wikipedia { "Wikipedia, read" } else { "Read" };
    out.push_str(&format!(
        "\nSource: {url}\n({source} with Lightpanda. Made by Cyore's own summary, no AI.)\n"
    ));
    out
}

/// The article's most-referenced other Wikipedia topics, for a "Read more" trail: every internal
/// `/wiki/…` link, keyed by the page it points at (so the subject's own page and non-article
/// namespace pages are left out and two links to the same page count once), the top `n` returned
/// most-referenced first (ties keep the order they appear in the article). The link text is shown.
fn read_more(markdown: &str, title: &str, n: usize) -> Vec<String> {
    if n == 0 {
        return Vec::new();
    }
    let subject = title.replace(' ', "_").to_lowercase();
    let mut counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut label: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    let mut order: Vec<String> = Vec::new(); // target pages, in first-seen order
    for (text, url) in wiki_links(markdown) {
        let Some(target) = article_target(&url) else {
            continue;
        };
        let key = target.to_lowercase();
        if key == subject {
            continue; // a link back to the subject's own page
        }
        let topic = unescape(&text).trim().to_string();
        // Skip stray link text (a lone letter, a number, a fragment).
        if topic.chars().count() < 2 || !topic.chars().next().is_some_and(|c| c.is_alphabetic()) {
            continue;
        }
        if !counts.contains_key(&key) {
            order.push(key.clone());
            label.insert(key.clone(), topic);
        }
        *counts.entry(key).or_insert(0) += 1;
    }
    // Stable sort by count: ties keep first-seen (article) order.
    order.sort_by(|a, b| counts[b].cmp(&counts[a]));
    order
        .into_iter()
        .map(|k| label[&k].clone())
        .take(n)
        .collect()
}

/// Every `[text](url)` link in the Markdown as a `(text, url)` pair (images `![…](…)` skipped).
fn wiki_links(text: &str) -> Vec<(String, String)> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let escaped = i > 0 && chars[i - 1] == '\\';
        let image = i > 0 && chars[i - 1] == '!';
        if chars[i] == '['
            && !escaped
            && !image
            && let Some(close) = matching(&chars, i, '[', ']')
            && chars.get(close + 1) == Some(&'(')
            && let Some(end) = matching(&chars, close + 1, '(', ')')
        {
            let link_text: String = chars[i + 1..close].iter().collect();
            let url: String = chars[close + 2..end].iter().collect();
            out.push((link_text, url));
            i = end + 1;
            continue;
        }
        i += 1;
    }
    out
}

/// The Wikipedia article a URL points at (the page name after `/wiki/`), or `None` when it is not an
/// article link: a File / Category / Help / Template / Portal / Special / Talk … namespace page (a
/// `:` in the name), the main page, or not a `/wiki/` link at all.
fn article_target(url: &str) -> Option<String> {
    let idx = url.find("/wiki/")?;
    let title = url[idx + 6..].split(['#', '?']).next().unwrap_or("");
    (!title.is_empty() && !title.contains(':') && title != "Main_Page").then(|| title.to_string())
}

/// Is this sentence (or paragraph) one of the notes above an article rather than content?
/// "This article is about …", "For other uses, see …", "Not to be confused with …",
/// "X redirects here." / "X and Y redirect here."
fn is_note(text: &str) -> bool {
    [
        "This article is about",
        "For other uses",
        "Not to be confused",
        "For the ",
    ]
    .iter()
    .any(|n| text.starts_with(n))
        || text.contains("redirects here")
        || text.contains("redirect here")
        // A footnote on a project's page ("… use the install script instead. ↩ ↩2").
        || text.contains('↩')
}

/// Drop a bracket that only holds a pronunciation or an audio link: "(EYE-fəl; French: Tour
/// Eiffel [tuʁ ɛfɛl] Play audioⓘ)" goes, "(23 June 1912 – 7 June 1954)" stays.
fn drop_pronunciation(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(open) = rest.find('(') {
        let Some(len) = rest[open..].find(')') else {
            break;
        };
        let inside = &rest[open..=open + len];
        let spoken = inside.contains('ⓘ')
            || inside.contains("audio")
            || inside.contains("listen")
            || inside.contains("pronounced");
        out.push_str(&rest[..open]);
        if !spoken {
            out.push_str(inside);
        }
        rest = &rest[open + len + 1..];
    }
    out.push_str(rest);
    // A dropped bracket leaves a double space ("Tower  is").
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Split a paragraph into sentences at ". ", "! " and "? " (good enough for encyclopedia text;
/// an abbreviation like "St. John" may split a sentence in two).
fn sentences(paragraph: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let words: Vec<&str> = paragraph.split_whitespace().collect();
    for (i, word) in words.iter().enumerate() {
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
        let ends = word.ends_with(['.', '!', '?'])
            && words
                .get(i + 1)
                .is_some_and(|n| n.starts_with(|c: char| c.is_uppercase()));
        if ends {
            out.push(std::mem::take(&mut current));
        }
    }
    if !current.trim().is_empty() {
        out.push(current);
    }
    out
}

/// The extractive summary: the first sentence of the lead (an encyclopedia's definition), then
/// the highest-scoring other sentences, `n` in all, in the order they appear in the article.
/// The subject's own name does not count (every sentence says "Turing"), and sentences of the
/// lead, which encyclopedias write as a summary, get a bonus.
fn summary(lead: &[String], body: &[String], title: &str, n: usize) -> Vec<String> {
    // Notes can share a paragraph with the article's first sentence: drop them one by one. A
    // sentence a page repeats (a site's "see the download page" in two places) is kept once.
    let mut seen = std::collections::HashSet::new();
    let mut keep = |s: &String| !is_note(s) && seen.insert(s.clone());
    let from_lead: Vec<String> = lead
        .iter()
        .flat_map(|p| sentences(p))
        .filter(&mut keep)
        .collect();
    let in_lead = from_lead.len();
    let all: Vec<String> = from_lead
        .into_iter()
        .chain(body.iter().flat_map(|p| sentences(p)).filter(&mut keep))
        .collect();
    let name: Vec<String> = title
        .split(|c: char| !c.is_alphanumeric())
        .map(|w| w.to_lowercase())
        .collect();
    let words = |s: &str| -> Vec<String> {
        s.split(|c: char| !c.is_alphanumeric())
            .map(|w| w.to_lowercase())
            .filter(|w| w.len() > 2 && !STOPWORDS.contains(&w.as_str()) && !name.contains(w))
            .collect()
    };
    // How often each meaningful word appears in the whole article.
    let mut counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for sentence in &all {
        for w in words(sentence) {
            *counts.entry(w).or_default() += 1;
        }
    }
    let top = counts.values().copied().max().unwrap_or(1) as f64;
    let score = |s: &str| -> f64 {
        let ws = words(s);
        if ws.len() < 6 || s.split_whitespace().count() > 60 {
            return 0.0; // too short to say much, or too long to read
        }
        ws.iter().map(|w| counts[w] as f64 / top).sum::<f64>() / ws.len() as f64
    };
    const LEAD_BONUS: f64 = 1.5;
    let mut ranked: Vec<(usize, f64)> = all
        .iter()
        .enumerate()
        .skip(1) // the first sentence is always in
        .map(|(i, s)| (i, score(s) * if i < in_lead { LEAD_BONUS } else { 1.0 }))
        .filter(|(_, sc)| *sc > 0.0)
        .collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut chosen: Vec<usize> = ranked
        .iter()
        .take(n.saturating_sub(1))
        .map(|(i, _)| *i)
        .collect();
    if !all.is_empty() {
        chosen.push(0);
    }
    chosen.sort_unstable();
    chosen.into_iter().map(|i| all[i].clone()).collect()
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

/// How many documentation pages of a program's site are offered after its homepage.
pub const MAX_DOC_PAGES: usize = 3;

/// Words that mark a link to a program's documentation, best first: the page that says what
/// it does and how to start comes before reference material.
const DOC_WORDS: &[&str] = &[
    "getting started",
    "getting-started",
    "introduction",
    "overview",
    "features",
    "tutorial",
    "documentation",
    "docs",
    "manual",
    "usage",
    "guide",
    "examples",
    "how to",
    "howto",
    "faq",
    "reference",
    "wiki",
];

/// Links that are not documentation even when they say "docs" (a download is not read, and
/// a site's own pages about issues, code changes or money say nothing about the program).
const NOT_DOC_WORDS: &[&str] = &[
    "install",
    "download",
    "release",
    "blog",
    "news",
    "login",
    "log in",
    "sign",
    "issues",
    "pull",
    "commit",
    "edit",
    "history",
    "compare",
    "sponsor",
    "donate",
    "merch",
    "shop",
    "contribut",
    "license",
    "changelog",
    "rss",
    ".tar",
    ".zip",
    ".gz",
    ".pdf",
    "raw",
];

/// The documentation pages a program's homepage links to (add-official-sources): links on the
/// same site (on a code host, inside the same repository) whose text or address names
/// documentation (`DOC_WORDS`), best first, at most `max`, each as (link text, address).
/// Relative addresses (`/docs/`, `docs/`) are made whole; anchors on the same page, other sites
/// and the page itself are left out.
pub fn doc_links(markdown: &str, page_url: &str, max: usize) -> Vec<(String, String)> {
    let Some((origin, page_path)) = split_url(page_url) else {
        return Vec::new();
    };
    let host = origin
        .split("://")
        .nth(1)
        .unwrap_or("")
        .to_ascii_lowercase();
    let code_host = ["github.com", "gitlab.com", "codeberg.org"]
        .iter()
        .any(|h| host.trim_start_matches("www.") == *h);
    // On a code host only the repository's own pages count (`/tmux/tmux/wiki/…`).
    let repo: String = page_path
        .split('/')
        .filter(|p| !p.is_empty())
        .take(2)
        .collect::<Vec<_>>()
        .join("/");
    let dir = &page_path[..page_path.rfind('/').map_or(0, |i| i + 1)];
    let mut found: Vec<(usize, usize, String, String)> = Vec::new();
    let chars: Vec<char> = markdown.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let link = (chars[i] == '[' && (i == 0 || chars[i - 1] != '\\'))
            .then(|| matching(&chars, i, '[', ']'))
            .flatten()
            .filter(|&close| chars.get(close + 1) == Some(&'('))
            .and_then(|close| Some((close, matching(&chars, close + 1, '(', ')')?)));
        let Some((close, end)) = link else {
            i += 1;
            continue;
        };
        // `![alt](picture.gif)` is a picture, not a page.
        let image = i > 0 && chars[i - 1] == '!';
        let text: String = chars[i + 1..close].iter().collect();
        let text = unescape(&strip_links(&text))
            .replace(['*', '_', '`'], "")
            .trim()
            .to_string();
        let target: String = chars[close + 2..end].iter().collect();
        // `(url "title")`: the address is the first word.
        let target = target.split_whitespace().next().unwrap_or("").to_string();
        i = end + 1;
        let url = if target.starts_with("https://") || target.starts_with("http://") {
            target
        } else if target.starts_with("//") || target.starts_with('#') || target.contains(':') {
            continue; // another scheme (mailto:), or a place on this page
        } else if let Some(path) = target.strip_prefix('/') {
            format!("{origin}/{path}")
        } else {
            format!("{origin}{dir}{target}")
        };
        let url = url.split('#').next().unwrap_or("").to_string();
        let Some((link_origin, link_path)) = split_url(&url) else {
            continue;
        };
        let file = link_path
            .rsplit('/')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        let media = [
            ".gif", ".png", ".jpg", ".jpeg", ".svg", ".webp", ".mp4", ".webm",
        ]
        .iter()
        .any(|e| file.ends_with(e));
        if image || media {
            continue;
        }
        let same_site = link_origin.eq_ignore_ascii_case(&origin)
            && (!code_host
                || link_path
                    .trim_start_matches('/')
                    .starts_with(&format!("{repo}/")));
        if !same_site
            || url.trim_end_matches('/')
                == page_url
                    .split('#')
                    .next()
                    .unwrap_or("")
                    .trim_end_matches('/')
        {
            continue;
        }
        let words = format!(
            "{} {}",
            text.to_lowercase(),
            link_path.to_lowercase().replace(['-', '_'], " ")
        );
        let raw_words = format!("{} {}", text.to_lowercase(), link_path.to_lowercase());
        if NOT_DOC_WORDS.iter().any(|w| raw_words.contains(w)) {
            continue;
        }
        let Some(rank) = DOC_WORDS
            .iter()
            .position(|w| words.contains(w) || raw_words.contains(w))
        else {
            continue;
        };
        if found.iter().any(|f| f.3 == url) {
            continue;
        }
        let text = if text.is_empty() {
            link_path.to_string()
        } else {
            text
        };
        found.push((rank, found.len(), text, url));
    }
    found.sort();
    found
        .into_iter()
        .take(max)
        .map(|(_, _, text, url)| (text, url))
        .collect()
}

/// `https://host/a/b?x` → (`https://host`, `/a/b`); `None` if it is not an http(s) address.
fn split_url(url: &str) -> Option<(String, String)> {
    let (scheme, rest) = url.split_once("://")?;
    if scheme != "https" && scheme != "http" {
        return None;
    }
    let end = rest.find('/').unwrap_or(rest.len());
    let host = &rest[..end];
    if host.is_empty() {
        return None;
    }
    let path = rest[end..].split(['?', '#']).next().unwrap_or("");
    let path = if path.is_empty() { "/" } else { path };
    Some((format!("{scheme}://{host}"), path.to_string()))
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
    fn test_make_report() {
        let page = "For other uses, see [X](u).\n\
| Rust |\n|---|\n| Developer | Rust Foundation |\n| First appeared | 2012 |\n\n\
**Rust** is a general-purpose programming language emphasizing performance, type safety and concurrency.[1] \
It enforces memory safety without a garbage collector. Rust was designed by Graydon Hoare at Mozilla Research.\n\n\
Rust supports multiple programming paradigms and its memory safety model is enforced by the borrow checker at compile time.\n\n\
## History\n\nRust began as a personal project in 2006 and the language memory safety design changed a lot before the first stable release.\n\
## Syntax\n";
        let report = make_report(
            page,
            "rust",
            "https://en.wikipedia.org/x",
            ReportSize::Normal,
        );
        assert!(report.starts_with("Report: Rust\n"), "{report}");
        assert!(
            report.contains("Summary\n  Rust is a general-purpose programming language"),
            "{report}"
        );
        assert!(!report.contains("[1]"), "{report}");
        assert!(
            report.contains("Key facts\n  Developer: Rust Foundation\n  First appeared: 2012"),
            "{report}"
        );
        assert!(
            report.contains("In the article\n  History · Syntax"),
            "{report}"
        );
        assert!(
            report.contains("Source: https://en.wikipedia.org/x"),
            "{report}"
        );
        // At most 5 summary sentences, first sentence first.
        let summary: Vec<&str> = report
            .split("Summary\n")
            .nth(1)
            .unwrap()
            .split("\n\n")
            .next()
            .unwrap()
            .lines()
            .collect();
        assert!(
            summary.len() <= 5 && summary[0].contains("general-purpose"),
            "{summary:?}"
        );
        // A search page without an article says so.
        let empty = make_report(
            "| a |\n",
            "zzqx",
            "https://en.wikipedia.org/wiki/Special:Search?search=zzqx",
            ReportSize::Normal,
        );
        assert!(empty.contains("no single article for \"zzqx\""), "{empty}");
    }

    #[test]
    fn test_read_more_and_nav_sections() {
        let w = |t: &str| format!("https://en.wikipedia.org/wiki/{t}");
        let page = format!(
            "**Rust** is a programming language designed by [Graydon Hoare]({moz}).\n\n\
It draws on [functional programming]({fp}) and [functional programming]({fp}) ideas, and on [C++]({cpp}).\n\
The [Rust Foundation]({self_link}) stewards it. See the [logo]({file}) and the [category]({cat}).\n\n\
## Design\n\nMore about [C++]({cpp}) here.\n\
## See also\n## References\n## External links\n",
            moz = w("Graydon_Hoare"),
            fp = w("Functional_programming"),
            cpp = w("C%2B%2B"),
            self_link = w("Rust"),
            file = w("File:Rust_logo.svg"),
            cat = w("Category:Programming_languages"),
        );
        let report = make_report(
            &page,
            "Rust",
            "https://en.wikipedia.org/wiki/T",
            ReportSize::Normal,
        );
        // Navigation sections are not listed as content; the real one is.
        assert!(report.contains("In the article\n  Design"), "{report}");
        assert!(
            !report.contains("See also") && !report.contains("References"),
            "{report}"
        );
        // Read more: most-referenced first (C++ twice, functional programming twice but seen
        // later), the subject ("Rust") and namespace pages (File:, Category:) left out.
        let more_line = report
            .lines()
            .skip_while(|l| l.trim() != "Read more")
            .nth(1)
            .unwrap_or("");
        assert!(more_line.contains("C++"), "{report}");
        // The link text is shown verbatim (lowercase mid-sentence, as Wikipedia writes it).
        assert!(more_line.contains("functional programming"), "{report}");
        assert!(more_line.contains("Graydon Hoare"), "{report}");
        // "Rust Foundation" links to /wiki/Rust (the subject's own page), so it is left out.
        assert!(
            !more_line.contains("Rust Foundation"),
            "self link excluded: {report}"
        );
        // File: and Category: namespace pages are left out.
        assert!(
            !more_line.contains("logo") && !more_line.contains("category"),
            "namespace pages excluded: {report}"
        );
        // Most-referenced first: C++ (2) before Graydon Hoare (1).
        let ci = more_line.find("C++").unwrap();
        let gi = more_line.find("Graydon Hoare").unwrap();
        assert!(ci < gi, "most-referenced first: {more_line}");
        // No internal links → no Read more section.
        let plain = make_report(
            "**Zorp** is a made-up thing with at least twelve words in its first sentence here.\n",
            "Zorp",
            "https://en.wikipedia.org/wiki/T",
            ReportSize::Normal,
        );
        assert!(!plain.contains("Read more"), "{plain}");
    }

    /// Try a report on a saved page: `CYORE_PAGE=page.md cargo test -p agent report_on_page --
    /// --ignored --nocapture`.
    #[test]
    #[ignore]
    fn report_on_page() {
        let page = std::fs::read_to_string(std::env::var("CYORE_PAGE").unwrap()).unwrap();
        println!(
            "{}",
            make_report(
                &page,
                "topic",
                "https://example.org/page",
                ReportSize::Normal
            )
        );
    }

    #[test]
    fn test_notes_and_pronunciation_dropped() {
        let page = "\"300-metre tower\" and \"Tour Eiffel\" redirect here. For other uses, see Eiffel Tower disambiguation page here and there.\n\n\
This article is about the landmark in Paris, France. For other uses, see Eiffel Tower disambiguation page here.\n\n\
The **Eiffel Tower** (EYE-fəl; French: Tour Eiffel Play audioⓘ) is a lattice tower on the Champ de Mars in Paris, France, built from 1887 to 1889.\n";
        let report = make_report(
            page,
            "eiffel",
            "https://en.wikipedia.org/wiki/T",
            ReportSize::Normal,
        );
        assert!(
            report.contains("Summary\n  The Eiffel Tower is a lattice tower"),
            "{report}"
        );
        assert!(!report.contains("This article is about"), "{report}");
        assert_eq!(
            drop_pronunciation("born (23 June 1912) here"),
            "born (23 June 1912) here"
        );
    }

    #[test]
    fn test_captions_before_the_article_are_skipped() {
        let page = "| Elevation | 8,849 m |\n\
The major peaks above 7,500 m height in the Himalayas, ranked within the Himalayas alone, are shown on this map.\n\
North Face of Everest as seen from the path to North Base Camp on a clear and sunny morning.\n\n\
**Mount Everest** is the highest mountain on Earth above sea level, in the Mahalangur Himal sub-range of the Himalayas.\n";
        let report = make_report(
            page,
            "everest",
            "https://en.wikipedia.org/wiki/T",
            ReportSize::Normal,
        );
        assert!(
            report.contains("Summary\n  Mount Everest is the highest mountain"),
            "{report}"
        );
        assert!(
            !report.contains("major peaks") && !report.contains("North Face"),
            "{report}"
        );
        assert!(report.contains("Elevation: 8,849 m"), "{report}");
    }

    /// Any site, not only Wikipedia (improve-research-and-basics): the host is the title when
    /// the bold text is a whole sentence, and the source line does not say Wikipedia.
    #[test]
    fn test_report_on_any_site() {
        let page = "**From startups to large corporations, from embedded devices to web services, Rust is a fit.** It is used widely in industry today by teams of every size and kind.\n\nRust is blazingly fast and memory-efficient, with no runtime or garbage collector at all here.\n";
        let report = make_report(
            page,
            "www.rust-lang.org",
            "https://www.rust-lang.org/",
            ReportSize::Normal,
        );
        assert!(
            report.starts_with("Report: www.rust-lang.org\n"),
            "{report}"
        );
        assert!(report.contains("blazingly fast"), "{report}");
        assert!(report.contains("(Read with Lightpanda"), "{report}");
        let empty = make_report(
            "- a link\n- another",
            "x.org",
            "https://x.org/",
            ReportSize::Normal,
        );
        assert!(empty.contains("no paragraphs of text"), "{empty}");
        assert!(!empty.contains("Wikipedia"), "{empty}");
    }

    #[test]
    fn test_report_sizes() {
        let page = (1..=12)
            .map(|i| format!("Sentence number {i} talks about rockets and engines and fuel and space flight here."))
            .collect::<Vec<_>>()
            .join(" ");
        let count = |size| {
            let r = make_report(&page, "rockets", "https://en.wikipedia.org/wiki/T", size);
            r.split("Summary\n")
                .nth(1)
                .unwrap()
                .split("\n\n")
                .next()
                .unwrap()
                .lines()
                .count()
        };
        assert_eq!(count(ReportSize::Short), 3);
        assert_eq!(count(ReportSize::Normal), 5);
        assert_eq!(count(ReportSize::Detailed), 9);
    }

    #[test]
    fn test_sentences() {
        assert_eq!(
            sentences("He was born in 1912. He died in 1954. Version 1.5 is out."),
            [
                "He was born in 1912.",
                "He died in 1954.",
                "Version 1.5 is out."
            ]
        );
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

    #[test]
    fn test_other_site_title_and_browser_log() {
        let page = "**Download [tmux 3.8a here](https://example.org/x.tar.gz)**\n\n\
                    tmux is a terminal multiplexer. It lets you switch easily between several \
                    programs in one terminal and detach them.\n";
        let report = make_report(
            page,
            "tmux",
            "https://github.com/tmux/tmux/wiki",
            ReportSize::Normal,
        );
        assert!(report.starts_with("Report: tmux\n"), "{report}");
        let log = Captured {
            text: "$time=1 $scope=page_error $level=warn $msg=x\nreal error\n".to_string(),
            ..Captured::default()
        };
        assert_eq!(without_browser_log(log).text, "real error\n");
        let page = "tmux is a terminal multiplexer that lets you switch between several programs \
                    in one terminal. See the download page for the installation options and the \
                    release notes.\n\n\
                    Many people use it on servers to keep long jobs running after they log out \
                    of a session. See the download page for the installation options and the \
                    release notes.\n";
        let report = make_report(page, "tmux", "https://tmux.example/", ReportSize::Normal);
        assert_eq!(
            report.matches("See the download page").count(),
            1,
            "{report}"
        );
    }

    #[test]
    fn test_doc_links() {
        let page = "Welcome to tmux! See the [getting started guide](https://github.com/tmux/tmux/wiki/Getting-Started) \
            and the [FAQ](https://github.com/tmux/tmux/wiki/FAQ), [how to install tmux](https://github.com/tmux/tmux/wiki/Installing), \
            [Download tmux 3.8a](https://github.com/tmux/tmux/releases/download/3.8a/tmux-3.8a.tar.gz), \
            [other docs](https://github.com/someone/else/wiki/Docs), [Features](#features), \
            [edit](https://github.com/tmux/tmux/wiki/_edit), [Advanced Use](https://github.com/tmux/tmux/wiki/Advanced-Use)";
        let links = doc_links(page, "https://github.com/tmux/tmux/wiki", 3);
        assert_eq!(
            links,
            [
                (
                    "getting started guide".to_string(),
                    "https://github.com/tmux/tmux/wiki/Getting-Started".to_string()
                ),
                (
                    "FAQ".to_string(),
                    "https://github.com/tmux/tmux/wiki/FAQ".to_string()
                ),
                // Another page of its wiki, after the named documentation.
                (
                    "Advanced Use".to_string(),
                    "https://github.com/tmux/tmux/wiki/Advanced-Use".to_string()
                ),
            ]
        );
        // Relative addresses on an ordinary site; another site and mail are left out.
        let page = "[Docs](/docs/) · [Tutorial](tutorial.html) · [Manual](https://elsewhere.org/manual) · \
                    [Mail](mailto:x@jq.org) · [Download](/download/)";
        assert_eq!(
            doc_links(page, "https://jqlang.github.io/jq/", 5),
            [
                (
                    "Tutorial".to_string(),
                    "https://jqlang.github.io/jq/tutorial.html".to_string()
                ),
                (
                    "Docs".to_string(),
                    "https://jqlang.github.io/docs/".to_string()
                ),
            ]
        );
        assert!(doc_links("no links here", "https://x.org/", 3).is_empty());
        // Pictures are not pages, even when named "tutorial".
        let page = "[![demo](https://x.org/tutorial.gif)](https://x.org/tutorial.gif) \
                    ![tutorial](/tutorial.png) [wiki](https://x.org/wiki)";
        assert_eq!(
            doc_links(page, "https://x.org/", 3),
            [("wiki".to_string(), "https://x.org/wiki".to_string())]
        );
    }
}
