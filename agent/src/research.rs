// Research and everyday requests that work as typed (improve-research-and-basics).
//
// The tiny model cannot carry every way of asking for research or for a look at this computer,
// so these rules sit in front of it, like follow-ups and reports already do:
//
// - `rewrite` fixes what a request *says* before any tool reads it: a misspelled search verb
//   ("serch", "reserch"), "learn about X" (research, or learning the tool when Cyore should operate
//   it), and comparisons ("compare X and Y", "X vs Y").
// - `clean_topic` turns the words after "research"/"search" into a topic: no "about", "this",
//   "the … tool", politeness, or a clause addressed to Cyore ("… that you can operate it").
// - `PageTool` reads a web address the request names, as a report, instead of searching for it.
// - `ResultTool` reads result N of the last web search ("open 2", "read the first result").
// - `StructureTool` and `PackagesTool` propose the read-only built-ins `folders` and `packages`.
// - `expand_notes` turns "make a note about X after a web search" into two steps: research X,
//   then `remember X`.
//
// None of this runs anything: every tool here proposes a command (shown, checked, needs `y`) or a
// web search (shown, needs `y`), exactly like the tools it stands in front of.

use std::collections::BTreeMap;
use std::path::Path;

use crate::memory::Memory;
use crate::tools::{Decision, Proposal, Tool, page_proposal, report_size};

/// The words of `text`, lowercase, with punctuation and quotes trimmed from their ends.
fn words(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|w| trim_word(w).to_ascii_lowercase())
        .filter(|w| !w.is_empty())
        .collect()
}

/// A word without the quotes, brackets and sentence punctuation around it.
fn trim_word(word: &str) -> &str {
    word.trim_matches(|c: char| "'\"`()[]{}<>,;:!?".contains(c))
        .trim_end_matches('.')
}

/// The optimal-string-alignment distance: insertions, deletions, substitutions and swaps of two
/// neighbouring letters each cost 1 ("sreach" is 1 away from "search").
fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut d = vec![vec![0; b.len() + 1]; a.len() + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in d[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            d[i][j] = (d[i - 1][j] + 1)
                .min(d[i][j - 1] + 1)
                .min(d[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                d[i][j] = d[i][j].min(d[i - 2][j - 2] + 1);
            }
        }
    }
    d[a.len()][b.len()]
}

/// The search verb a misspelled word stands for ("serch" → search, "reserch" → research), or
/// `None` for a correct or unrelated word. One letter off only: "reach" and "starch" stay.
fn search_verb(word: &str) -> Option<&'static str> {
    // Real words one letter away are what they say.
    if matches!(word, "search" | "research" | "starch") || word.len() < 5 {
        return None;
    }
    if distance(word, "research") <= 1 || matches!(word, "reaserch" | "reasearch" | "reseaarch") {
        Some("research")
    } else if distance(word, "search") <= 1 || matches!(word, "sreach" | "saerch" | "serach") {
        Some("search")
    } else {
        None
    }
}

/// Little words that may come before the search verb ("web serch …", "do some reserch on …").
const BEFORE_VERB: &[&str] = &[
    "web", "do", "some", "a", "quick", "deep", "please", "pls", "now", "then", "and", "make",
];

/// Clause openers that start something addressed to Cyore rather than the topic: "… that you
/// can operate", "… so I can learn", "… and make a note".
const CLAUSE: &[&str] = &[
    "that", "which", "so", "because", "and", "then", "where", "to",
];
const CLAUSE_NEXT: &[&str] = &[
    "you", "u", "i", "we", "it", "can", "could", "will", "would", "should", "must", "have", "has",
    "need", "make", "take", "write", "save", "remember", "note", "tell", "give", "show", "keep",
    "create", "put", "send", "learn", "operate", "use",
];
/// Words at the start of a topic that are not the topic.
const LEAD: &[&str] = &[
    "search",
    "research",
    "about",
    "on",
    "regarding",
    "into",
    "of",
    "for",
    "the",
    "a",
    "an",
    "this",
    "that",
    "these",
    "those",
    "some",
    "more",
    "info",
    "information",
    "details",
    "web",
    "internet",
    "online",
    "me",
    "please",
    "pls",
    "quick",
    "detailed",
    "deep",
    "short",
    "brief",
    "full",
    "up",
];
/// Words at the end of a topic that are not the topic. "tool", "program" and the like are
/// dropped only after another word ("the tmux tool" → "tmux"; "tool" alone stays).
const TRAIL: &[&str] = &[
    "please",
    "pls",
    "now",
    "online",
    "web",
    "internet",
    "for",
    "me",
    "on",
    "the",
    "in",
    "detail",
    "details",
    "quickly",
    "too",
    "also",
    "a",
    "an",
    "of",
    "about",
    "and",
    "it",
    "this",
    "tool",
    "program",
    "app",
    "application",
    "software",
    "package",
    "website",
    "site",
    "page",
    "today",
];

/// The topic of a search or research request: the words after the verb without their
/// scaffolding. Original spelling and quoted values are kept; only the edges are trimmed.
pub fn clean_topic(text: &str) -> String {
    let original: Vec<&str> = text
        .split_whitespace()
        .map(trim_word)
        .filter(|w| !w.is_empty())
        .collect();
    let lower: Vec<String> = original.iter().map(|w| w.to_ascii_lowercase()).collect();
    // Cut at a clause addressed to Cyore.
    let mut end = original.len();
    for i in 1..original.len() {
        let next = lower.get(i + 1).map(String::as_str).unwrap_or("");
        if CLAUSE.contains(&lower[i].as_str()) && CLAUSE_NEXT.contains(&next) {
            end = i;
            break;
        }
    }
    // Scaffolding before the topic ("about", "this", a search verb); "the" is decided below.
    let mut start = 0;
    while start < end
        && lower[start] != "the"
        && (LEAD.contains(&lower[start].as_str()) || search_verb(&lower[start]).is_some())
    {
        start += 1;
    }
    while end > start + 1 && TRAIL.contains(&lower[end - 1].as_str()) {
        end -= 1;
    }
    // "the tmux", "the IELTS exam" → without "the"; "the capital of France", "the Beatles" (a
    // name, not an acronym) keep it.
    if start + 1 < end && lower[start] == "the" {
        let next = original[start + 1];
        let name = next.chars().next().is_some_and(char::is_uppercase)
            && next.chars().any(char::is_lowercase);
        if end - start - 1 <= 2 && !name {
            start += 1;
        }
    }
    original[start..end].join(" ")
}

/// Does the request say Cyore should be able to operate the thing ("so you can use it", "that
/// you can operate tmux", "to run it")?
fn wants_operate(lower: &[String]) -> bool {
    lower.windows(2).any(|w| {
        matches!(w[0].as_str(), "you" | "u" | "can" | "to" | "could" | "will")
            && matches!(
                w[1].as_str(),
                "operate" | "use" | "run" | "control" | "drive" | "handle"
            )
    }) || lower.iter().any(|w| w == "operate")
}

/// A word that names a program: letters, digits, `-`, `_`, `.`, `+`.
/// The program in a topic such as "tmux commands" or "tmux subcommands".
fn commands_of(topic: &str) -> Option<String> {
    let lower = topic.to_ascii_lowercase();
    let program = lower
        .strip_suffix(" commands")
        .or_else(|| lower.strip_suffix(" subcommands"))?;
    (!program.contains(' ') && program_like(program)).then(|| program.to_string())
}

fn program_like(word: &str) -> bool {
    !word.is_empty()
        && word
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_.+".contains(c))
}

/// Is `side` of a comparison a file or folder (then "compare" means `diff`, not research)?
fn file_like(side: &str, cwd: &Path) -> bool {
    side.contains('/') || side.contains('~') || cwd.join(side).exists() || {
        // "main.rs", "notes.txt": a name with an extension.
        let words: Vec<&str> = side.split_whitespace().collect();
        words.len() == 1
            && side
                .rsplit_once('.')
                .is_some_and(|(a, b)| !a.is_empty() && b.len() <= 4)
    }
}

/// "compare X and Y", "difference between X and Y", "X vs Y": the two sides, if both are things
/// to read about (not files).
fn comparison(step: &str, cwd: &Path) -> Option<(String, String)> {
    let lower = step.trim().to_ascii_lowercase();
    let rest = [
        "compare ",
        "what is the difference between ",
        "what's the difference between ",
        "difference between ",
        "the difference between ",
    ]
    .iter()
    .find_map(|p| lower.strip_prefix(p).map(|r| (p.len(), r)));
    let (body, separators): (&str, &[&str]) = match rest {
        Some((n, _)) => (
            &step.trim()[n..],
            &[" and ", " with ", " to ", " vs ", " vs. ", " versus "],
        ),
        None => (step.trim(), &[" vs ", " vs. ", " versus "]),
    };
    let body_lower = body.to_ascii_lowercase();
    let (at, sep) = separators
        .iter()
        .filter_map(|s| body_lower.find(s).map(|i| (i, s.len())))
        .min()?;
    let (a, b) = (clean_topic(&body[..at]), clean_topic(&body[at + sep..]));
    let short = |s: &str| (1..=4).contains(&s.split_whitespace().count());
    // A bare "X vs Y" must be short on both sides; "compare" may be a little longer.
    let ok = short(&a) && short(&b) && !file_like(&a, cwd) && !file_like(&b, cwd);
    ok.then_some((a, b))
}

/// The request as the tools should read it: a misspelled search verb fixed, "learn about X" as
/// research (or as `learn X` when Cyore should operate it), and comparisons as research on
/// "X vs Y". Anything else is returned unchanged.
pub fn rewrite(step: &str, cwd: &Path) -> String {
    let mut tokens: Vec<String> = step.split_whitespace().map(String::from).collect();
    // 1. "serch", "reserch": the first word, or after "web", "do some", ….
    for i in 0..tokens.len().min(3) {
        let lower = trim_word(&tokens[i]).to_ascii_lowercase();
        if let Some(verb) = search_verb(&lower) {
            tokens[i] = verb.to_string();
            break;
        }
        if !BEFORE_VERB.contains(&lower.as_str()) {
            break;
        }
    }
    let step = tokens.join(" ");
    let lower = words(&step);
    // 2. "learn about X", "learn more about X", "learn how to use X".
    let learn_rest = [
        "learn about ",
        "learn more about ",
        "learn everything about ",
        "learn all about ",
        "learn how to use ",
        "learn how to operate ",
    ]
    .iter()
    .find_map(|p| {
        step.to_ascii_lowercase()
            .starts_with(p)
            .then(|| (p.contains("how to"), step[p.len()..].to_string()))
    });
    if let Some((how_to, rest)) = learn_rest {
        let topic = clean_topic(&rest);
        // "learn about the tmux commands": an installed program's commands, which Cyore learns
        // from its manual (add-self-learning). "learn about linux commands" stays research.
        if let Some(program) = commands_of(&topic)
            && crate::skills::installed_at(&program).is_some()
        {
            return format!("learn the {program} commands");
        }
        if !topic.is_empty() {
            let one_program = !topic.contains(' ') && program_like(&topic);
            if one_program && (how_to || wants_operate(&lower)) {
                return format!("learn {}", topic.to_ascii_lowercase());
            }
            return format!("research {topic}");
        }
    }
    // 3. Comparisons.
    if let Some((a, b)) = comparison(&step, cwd) {
        return format!("research {a} vs {b}");
    }
    // 4. One site: "search tmux on github" → a web search limited to github.com.
    if let Some((query, domain)) = site_search(&step) {
        return format!("web {query} site:{domain}");
    }
    // 5. News: "latest news about rust" → a web search for its news.
    if let Some(topic) = news_topic(&step) {
        return format!("web {topic} news");
    }
    step
}

/// Sites people search by name, and their domains.
const SITES: &[(&str, &str)] = &[
    ("github", "github.com"),
    ("stackoverflow", "stackoverflow.com"),
    ("stack overflow", "stackoverflow.com"),
    ("reddit", "reddit.com"),
    ("youtube", "youtube.com"),
    ("crates.io", "crates.io"),
    ("docs.rs", "docs.rs"),
    ("arxiv", "arxiv.org"),
    ("hacker news", "news.ycombinator.com"),
    ("medium", "medium.com"),
    ("dev.to", "dev.to"),
];

/// "search tmux on github", "find rust tutorials on youtube", "look up borrow checker on stack
/// overflow": the words and the site's domain.
fn site_search(step: &str) -> Option<(String, String)> {
    let lower = step.trim().to_ascii_lowercase();
    let verb = [
        "search for ",
        "search ",
        "find ",
        "look up ",
        "look for ",
        "research ",
    ]
    .iter()
    .find(|v| lower.starts_with(**v))?;
    let rest = &step.trim()[verb.len()..];
    let rest_lower = rest.to_ascii_lowercase();
    SITES.iter().find_map(|(name, domain)| {
        let ending = [" on ", " in ", " at ", " from "].iter().find_map(|p| {
            let tail = format!("{p}{name}");
            rest_lower
                .trim_end_matches(['?', '.', '!'])
                .strip_suffix(&tail)
                .map(|_| tail.len())
        })?;
        let words = rest.trim_end_matches(['?', '.', '!']);
        let query = clean_topic(&words[..words.len() - ending]);
        (!query.is_empty()).then(|| (query, domain.to_string()))
    })
}

/// "latest news about rust", "news on bangladesh", "what's new in rust": the topic.
fn news_topic(step: &str) -> Option<String> {
    let lower = step.trim().to_ascii_lowercase();
    let start = [
        "latest news about ",
        "latest news on ",
        "latest news for ",
        "news about ",
        "news on ",
        "recent news about ",
        "show me news about ",
        "any news about ",
        "what's new in ",
        "whats new in ",
        "what is new in ",
    ]
    .iter()
    .find(|p| lower.starts_with(**p))?;
    let topic = clean_topic(&step.trim()[start.len()..]);
    (!topic.is_empty()).then_some(topic)
}

// ---------------------------------------------------------------------------------------------
// Web pages.

/// Top-level domains accepted for a bare address ("sohidul.site"). Not file extensions that are
/// also country codes (`.rs`, `.md`, `.sh`, `.py`, `.pl`), so "main.rs" is never a website.
const TLDS: &[&str] = &[
    "com", "net", "org", "io", "dev", "app", "site", "ai", "co", "edu", "gov", "info", "me", "xyz",
    "tech", "online", "blog", "page", "link", "live", "store", "shop", "cloud", "news", "us", "uk",
    "ca", "au", "in", "bd", "de", "fr", "jp", "cn", "ru", "br", "nl", "eu", "tv", "fm", "gg", "so",
    "to", "wiki", "website", "space", "world", "pro", "biz",
];

/// The web address in a request, as a full http(s) URL: an `http(s)://` link, or a bare domain
/// with a well-known ending ("sohidul.site", "example.com/docs").
pub fn find_url(step: &str) -> Option<String> {
    for raw in step.split_whitespace() {
        let word = trim_word(raw);
        let lower = word.to_ascii_lowercase();
        if lower.starts_with("https://") || lower.starts_with("http://") {
            return (word.len() > "https://".len()).then(|| word.to_string());
        }
        let host = lower.split(['/', '?', '#']).next().unwrap_or("");
        let labels: Vec<&str> = host.split('.').collect();
        let domain = labels.len() >= 2
            && labels
                .iter()
                .all(|l| !l.is_empty() && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
            && TLDS.contains(labels.last().unwrap_or(&""));
        if domain && !lower.contains('@') {
            return Some(format!("https://{word}"));
        }
    }
    None
}

/// Words that make a request with an address a request to read it.
const READING: &[&str] = &[
    "research",
    "search",
    "read",
    "summarize",
    "summarise",
    "summary",
    "open",
    "visit",
    "check",
    "about",
    "content",
    "contents",
    "what",
    "what's",
    "whats",
    "explain",
    "tell",
    "look",
    "browse",
    "see",
    "show",
    "page",
    "website",
    "site",
    "analyze",
    "analyse",
    "review",
    "info",
    "information",
    "details",
    "learn",
];
/// Words that make a request with an address about the host, not its page: reachability, DNS,
/// ports ("see if google.com is up", "look up google.com").
const ABOUT_HOST: &[&str] = &[
    "up",
    "online",
    "reachable",
    "down",
    "alive",
    "responding",
    "ip",
    "dns",
    "resolve",
    "ping",
    "latency",
    "certificate",
    "ssl",
    "port",
    "ports",
    "headers",
    "registered",
    "owner",
];
/// First words of requests that do something else with an address (their own tools).
const OTHER_USES: &[&str] = &[
    "scan",
    "whois",
    "shodan",
    "dork",
    "map",
    "ping",
    "nmap",
    "curl",
    "wget",
    "dig",
    "host",
    "nslookup",
    "traceroute",
    "tracert",
    "whatweb",
    "nikto",
    "lightpanda",
    "git",
    "cd",
    "web",
    "save",
    "remember",
    "recall",
    "teach",
    "learn",
    "download",
    "ssh",
    "scp",
    "mtr",
];

/// "research about this 'https://sohidul.site/'", "what is on example.com", "summarize
/// https://…": read the page and make a report of it, instead of searching for the address.
pub struct PageTool;

impl PageTool {
    fn url(step: &str) -> Option<String> {
        let url = find_url(step)?;
        let lower = words(step);
        let first = lower.first()?;
        // "what address does google.com have" is DNS; "this web address" is the page.
        let host_address = lower.iter().any(|w| w == "address")
            && !lower.windows(2).any(|p| p[0] == "web" && p[1] == "address");
        if OTHER_USES.contains(&first.as_str())
            || host_address
            || lower.iter().any(|w| ABOUT_HOST.contains(&w.as_str()))
        {
            return None;
        }
        // The address alone, or with a reading word.
        let alone = lower.len() == 1;
        (alone || lower.iter().any(|w| READING.contains(&w.as_str()))).then_some(url)
    }
}

impl Tool for PageTool {
    fn name(&self) -> &str {
        "page"
    }
    fn help(&self) -> &str {
        "research <web address> / summarize <web address>: read that page and report on it (needs Lightpanda)"
    }
    fn claims(&self, step: &str) -> bool {
        Self::url(step).is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        let Some(url) = Self::url(step) else {
            return Decision::Say("Which page? Give its address, e.g. https://example.com.".into());
        };
        read_page(&url, step)
    }
}

/// The report on one page: fetched with the web tool (shown, needs `y`), then summarised.
fn read_page(url: &str, step: &str) -> Decision {
    let host = url
        .split_once("://")
        .map_or(url, |(_, rest)| rest)
        .split(['/', '?', '#'])
        .next()
        .unwrap_or(url)
        .to_string();
    Decision::Report {
        proposal: page_proposal(url, format!("read the page {url} and report on it")),
        topic: host,
        size: report_size(step),
        after: None,
    }
}

// ---------------------------------------------------------------------------------------------
// Results of the last web search.

const ORDINALS: &[&str] = &[
    "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth",
];

/// The result number in "open 2", "open result 2", "read the first result", "open the 3rd
/// link", "visit #4". Only these short shapes: "open the door" is not one.
pub fn result_number(step: &str) -> Option<usize> {
    let mut w = words(step);
    while w
        .last()
        .is_some_and(|x| matches!(x.as_str(), "please" | "pls" | "now"))
    {
        w.pop();
    }
    let verb = w.first()?;
    if !matches!(
        verb.as_str(),
        "open" | "read" | "visit" | "show" | "summarize" | "summarise" | "check"
    ) {
        return None;
    }
    let rest: Vec<&str> = w[1..]
        .iter()
        .map(String::as_str)
        .filter(|x| {
            !matches!(
                *x,
                "the" | "result" | "results" | "link" | "number" | "one" | "page" | "no"
            )
        })
        .collect();
    let [n] = rest.as_slice() else {
        return None;
    };
    // "open result 2" or "open 2" need a number; an ordinal needs "result"/"link"/"one" around it
    // so "read the first" alone is not claimed... unless the words say what it is.
    let n = n.trim_start_matches('#');
    let number = n
        .trim_end_matches(|c: char| c.is_ascii_alphabetic())
        .parse::<usize>()
        .ok()
        .or_else(|| ORDINALS.iter().position(|o| *o == n).map(|i| i + 1))?;
    let named = w[1..]
        .iter()
        .any(|x| matches!(x.as_str(), "result" | "link" | "one"));
    let digits = n.chars().all(|c| c.is_ascii_digit());
    ((digits || named) && (1..=10).contains(&number)).then_some(number)
}

/// "open 2", "read the first result": read that result of the last web search, as a report.
pub struct ResultTool;

impl Tool for ResultTool {
    fn name(&self) -> &str {
        "result"
    }
    fn help(&self) -> &str {
        "open 2 / read the first result: read a result of the last web search (needs Lightpanda)"
    }
    fn claims(&self, step: &str) -> bool {
        result_number(step).is_some()
    }
    fn decide(&self, step: &str, memory: &Memory) -> Decision {
        let n = result_number(step).unwrap_or(1);
        let links = memory.links();
        match links.get(n - 1) {
            Some(url) => read_page(url, step),
            None if links.is_empty() => Decision::Say(
                "There are no search results to open yet: search first, e.g. web IELTS.".into(),
            ),
            None => Decision::Say(format!(
                "The last search had {} result(s); pick one of 1–{}.",
                links.len(),
                links.len()
            )),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// This computer: folder structure and installed software.

/// Pieces of words that mean structure, misspellings included ("folderstacter", "stucture").
const STRUCTURE: &[&str] = &[
    "struct", "stuct", "strct", "stract", "stacter", "stucter", "tree", "layout", "hierarch",
];
const PLACE: &[&str] = &[
    "folder", "director", "dir", "file", "project", "system", "repo",
];
/// Requests about something else that happen to have these words (mounts, processes, git).
const NOT_STRUCTURE: &[&str] = &[
    "mount",
    "mounted",
    "filesystem",
    "filesystems",
    "systems",
    "disk",
    "partition",
    "process",
    "processes",
    "pstree",
    "working",
    "git",
    "cargo",
    "npm",
    "dependency",
    "dependencies",
    "commit",
];

/// The folder of a structure request: `Some(None)` for the current folder, `Some(Some(dir))`
/// for a named one ("of src", "the whole system" → `/`), `None` if it is not one.
pub fn structure_request(step: &str) -> Option<Option<String>> {
    let w = words(step);
    // A request to teach, learn or run something else that mentions a tree.
    if w.first().is_some_and(|f| {
        matches!(
            f.as_str(),
            "teach"
                | "learn"
                | "unlearn"
                | "forget"
                | "remember"
                | "recall"
                | "tree"
                | "find"
                | "ls"
                | "du"
                | "cd"
                | "web"
                | "git"
                | "cargo"
        )
    }) {
        return None;
    }
    // `folders` or `folders src`, typed.
    match w.as_slice() {
        [only] if only == "folders" => return Some(None),
        [first, dir] if first == "folders" => {
            return Some(Some(trim_word(step.split_whitespace().nth(1)?).to_string()));
        }
        _ => {}
    }
    if w.iter().any(|x| NOT_STRUCTURE.contains(&x.as_str())) {
        return None;
    }
    let joined = w.concat();
    let structure = STRUCTURE.iter().any(|s| joined.contains(s));
    let place = PLACE.iter().any(|p| joined.contains(p));
    if !(structure && place) {
        return None;
    }
    let whole_system = w.windows(2).any(|p| {
        matches!(p[0].as_str(), "whole" | "entire" | "full" | "root")
            && matches!(
                p[1].as_str(),
                "system" | "computer" | "machine" | "filesystem"
            )
    }) || w.iter().any(|x| x == "/");
    if whole_system {
        return Some(Some("/".to_string()));
    }
    // "of src", "in ~/Downloads", "for the docs folder".
    let original: Vec<&str> = step.split_whitespace().map(trim_word).collect();
    let skip = [
        "my",
        "the",
        "this",
        "current",
        "system",
        "project",
        "folder",
        "folders",
        "directory",
        "here",
        "a",
        "it",
        "me",
        "like",
        "tree",
        "structure",
        "that",
        "i",
        "can",
        "see",
    ];
    for (i, x) in w.iter().enumerate() {
        if matches!(x.as_str(), "of" | "in" | "for" | "under" | "inside")
            && let Some(dir) = original.get(i + 1)
            && !skip.contains(&dir.to_ascii_lowercase().as_str())
            && !dir.is_empty()
        {
            return Some(Some(dir.to_string()));
        }
    }
    Some(None)
}

/// "show the folder structure", "understand my folderstacter like tree", "project layout of
/// src": the read-only built-in `folders`, two levels deep.
pub struct StructureTool;

impl Tool for StructureTool {
    fn name(&self) -> &str {
        "folders"
    }
    fn help(&self) -> &str {
        "folder structure (of <folder>): the folders and files as a tree, two levels deep"
    }
    fn claims(&self, step: &str) -> bool {
        structure_request(step).is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        let dir = structure_request(step).flatten();
        let (command, slots) = match &dir {
            Some(dir) => (
                format!("folders {dir}"),
                BTreeMap::from([("dir".to_string(), dir.clone())]),
            ),
            None => ("folders".to_string(), BTreeMap::new()),
        };
        Decision::Propose(Proposal {
            command,
            slots,
            why: "the folder structure as a tree, two levels deep (Cyore's own, read-only)".into(),
        })
    }
}

const SOFTWARE: &[&str] = &[
    "package",
    "packages",
    "tool",
    "tools",
    "program",
    "programs",
    "app",
    "apps",
    "application",
    "applications",
    "software",
    "softwares",
    "binaries",
    "commands",
];
const ON_SYSTEM: &[&str] = &[
    "installed",
    "install",
    "downloaded",
    "download",
    "system",
    "computer",
    "pc",
    "laptop",
    "machine",
    "box",
    "linux",
    "ubuntu",
    "debian",
];
const ASKING: &[&str] = &[
    "how", "many", "count", "number", "list", "what", "which", "show", "tell", "all",
];

/// "how many tools are downloaded on my system", "what packages are installed": the read-only
/// built-in `packages`. Never a question about Cyore itself ("how many tools do you have").
pub fn packages_request(step: &str) -> bool {
    let w = words(step);
    if w.len() == 1 && w[0] == "packages" {
        return true;
    }
    let has = |list: &[&str]| w.iter().any(|x| list.contains(&x.as_str()));
    let about_cyore = w
        .iter()
        .any(|x| matches!(x.as_str(), "you" | "your" | "cyore" | "u"));
    // Updates, removals and one named program have their own commands.
    let other = w.iter().any(|x| {
        matches!(
            x.as_str(),
            "update"
                | "updates"
                | "upgrade"
                | "upgradable"
                | "upgradeable"
                | "outdated"
                | "remove"
                | "uninstall"
                | "where"
                | "is"
                | "version"
        )
    }) && !w.iter().any(|x| x == "many");
    // "how many tools i have", "what programs do i have": the user's own machine, said
    // without naming it (fix-tablet-findings: answered with Cyore's tool overview). Only "i"
    // right before "have"/"got", so "which tools have i learned" stays about learned tools.
    let mine = w
        .windows(2)
        .any(|p| p[0] == "i" && matches!(p[1].as_str(), "have" | "got"))
        || w.iter().any(|x| matches!(x.as_str(), "i've" | "ive"));
    has(SOFTWARE) && (has(ON_SYSTEM) || mine) && has(ASKING) && !about_cyore && !other
}

pub struct PackagesTool;

impl Tool for PackagesTool {
    fn name(&self) -> &str {
        "packages"
    }
    fn help(&self) -> &str {
        "how many packages are installed: count installed software per package manager (read-only)"
    }
    fn claims(&self, step: &str) -> bool {
        packages_request(step)
    }
    fn decide(&self, _: &str, _: &Memory) -> Decision {
        Decision::Propose(Proposal {
            command: "packages".to_string(),
            slots: BTreeMap::new(),
            why: "count installed software from the package managers' records (Cyore's own, read-only)"
                .into(),
        })
    }
}

// ---------------------------------------------------------------------------------------------
// Notes after research.

/// Openings of a request to make a note.
const NOTE_STARTS: &[&str] = &[
    "make a note about",
    "make a note on",
    "make a note of",
    "make a note",
    "make notes about",
    "make notes on",
    "make notes",
    "make note about",
    "make note on",
    "make note",
    "take a note about",
    "take a note on",
    "take a note of",
    "take a note",
    "take notes about",
    "take notes on",
    "take notes",
    "write a note about",
    "write a note on",
    "write a note",
    "write notes about",
    "write notes on",
    "create a note about",
    "create a note on",
    "create a note",
    "add a note about",
    "add a note on",
    "add a note",
    "save a note about",
    "save a note on",
    "save a note",
    "note down",
    "note about",
    "note",
];
/// Openings of the clause that says the note should come from the web.
const FROM_WEB: &[&str] = &[
    "after a web search",
    "after the web search",
    "after web search",
    "after a search",
    "after the search",
    "after searching the web",
    "after searching online",
    "after searching",
    "after search",
    "after research",
    "after researching",
    "after you search",
    "after you research",
    "from the web",
    "from a web search",
    "from web search",
    "from the internet",
    "by searching",
    "by searching the web",
    "using the web",
    "using web search",
    "online",
];
/// Endings of a research request that ask for a note ("… and make a note").
const AND_NOTE: &[&str] = &[
    "and make a note of it",
    "and make a note",
    "and make notes",
    "and take a note",
    "and take notes",
    "and write a note",
    "and note it down",
    "and note it",
    "and note",
    "and remember it",
    "and remember that",
    "and save it as a note",
    "and save it to my notes",
    "and save it in my notes",
    "and keep it as a note",
    "and keep a note",
];

/// Is `text` research or a web search (after `rewrite`)?
fn is_research(text: &str) -> bool {
    let w = words(text);
    let first = w.first().map(String::as_str).unwrap_or("");
    matches!(
        first,
        "research" | "search" | "google" | "find" | "look" | "web"
    ) || (first == "do" && w.iter().any(|x| x == "research"))
}

/// Remove the first of `endings` found in `lower` (and everything after it) from `text`; returns
/// the text before it, if one was found.
fn before_any(text: &str, endings: &[&str]) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    endings
        .iter()
        .filter_map(|e| {
            let at = lower.find(e)?;
            // Whole words only.
            let starts = at == 0 || lower.as_bytes()[at - 1] == b' ';
            let ends = lower[at + e.len()..]
                .chars()
                .next()
                .is_none_or(|c| !c.is_ascii_alphanumeric());
            (starts && ends).then_some(at)
        })
        .min()
        .map(|at| text[..at].trim().to_string())
}

/// The steps with every note request made explicit: "make a note about X after a web search" →
/// `research X`, `remember X`; "research X and make a note" → the same; "make a note about X"
/// alone → `remember X` when the last answer is about X, else research first. `last_output` is
/// what the last command printed.
pub fn expand_notes(steps: Vec<String>, last_output: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for step in steps {
        // "after web serch": the misspelled verb is read as meant here too.
        let step: String = step
            .split_whitespace()
            .map(|w| search_verb(&trim_word(w).to_ascii_lowercase()).unwrap_or(w))
            .collect::<Vec<_>>()
            .join(" ");
        let lower = step.trim().to_ascii_lowercase();
        // "research X and make a note"
        if is_research(&step)
            && let Some(research) = before_any(&step, AND_NOTE)
        {
            let topic = clean_topic(research.split_once(' ').map_or("", |(_, r)| r));
            if !topic.is_empty() {
                out.push(research);
                out.push(format!("remember {topic}"));
                continue;
            }
        }
        // "make a note about X (after a web search)"
        let start = NOTE_STARTS
            .iter()
            .find(|s| lower == **s || lower.starts_with(&format!("{s} ")));
        let Some(start) = start else {
            out.push(step);
            continue;
        };
        let rest = step.trim()[start.len()..].trim().to_string();
        let from_web = before_any(&format!(" {rest}"), FROM_WEB);
        let topic = clean_topic(from_web.as_deref().unwrap_or(&rest));
        // "make a note" after a research step in the same request: that topic.
        let previous = out
            .last()
            .filter(|s| is_research(s))
            .map(|s| clean_topic(s.split_once(' ').map_or("", |(_, r)| r)));
        let topic = if topic.is_empty() {
            match previous {
                Some(t) if !t.is_empty() => t,
                _ => {
                    out.push(step);
                    continue;
                }
            }
        } else {
            topic
        };
        let about_it = last_output
            .to_ascii_lowercase()
            .contains(&topic.to_ascii_lowercase());
        let researched = out.last().is_some_and(|s| is_research(s));
        if from_web.is_some() || (!about_it && !researched) {
            out.push(format!("research {topic}"));
        }
        out.push(format!("remember {topic}"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn here() -> &'static Path {
        Path::new("/nonexistent-cyore-dir")
    }

    #[test]
    fn test_search_verb_typos() {
        for (typed, verb) in [
            ("serch", "search"),
            ("seach", "search"),
            ("searh", "search"),
            ("sreach", "search"),
            ("reserch", "research"),
            ("reseach", "research"),
            ("resarch", "research"),
            ("reasearch", "research"),
            ("reaserch", "research"),
        ] {
            assert_eq!(search_verb(typed), Some(verb), "{typed}");
        }
        for word in [
            "search",
            "research",
            "reach",
            "starch",
            "searches",
            "researcher",
            "seat",
        ] {
            assert_eq!(search_verb(word), None, "{word}");
        }
    }

    #[test]
    fn test_clean_topic() {
        for (text, topic) in [
            (
                "the tmux tool that you have to use the tmux all the commands",
                "tmux",
            ),
            ("about the IELTS", "IELTS"),
            ("serch about the IELTS", "IELTS"),
            ("search about rust please", "rust"),
            ("on black holes in detail", "black holes"),
            ("the impact that AI has", "the impact that AI has"),
            ("the capital of France", "the capital of France"),
            ("the Beatles", "the Beatles"),
            ("how to cook rice", "how to cook rice"),
            ("'Alan Turing'", "Alan Turing"),
            ("tool", "tool"),
            ("tmux and make a note", "tmux"),
        ] {
            assert_eq!(clean_topic(text), topic, "{text}");
        }
    }

    #[test]
    fn test_commands_of() {
        assert_eq!(commands_of("tmux commands").as_deref(), Some("tmux"));
        assert_eq!(commands_of("Docker subcommands").as_deref(), Some("docker"));
        assert_eq!(commands_of("linux shell commands"), None);
        assert_eq!(commands_of("tmux"), None);
        // An installed program (sh is everywhere on Unix): its commands, from its manual.
        if cfg!(unix) {
            assert_eq!(
                rewrite("learn about the sh commands", Path::new(".")),
                "learn the sh commands"
            );
        }
    }

    #[test]
    fn test_rewrite() {
        for (step, rewritten) in [
            ("web serch about the IELTS", "web search about the IELTS"),
            ("reserch tmux", "research tmux"),
            ("do some reserch on rust", "do some research on rust"),
            (
                "learn about the tmux that you can operate the tmux",
                "learn tmux",
            ),
            ("learn how to use jq", "learn jq"),
            // Not a program on this computer: research, not its manual.
            (
                "learn about the cyore-no-such-tool commands",
                "research cyore-no-such-tool commands",
            ),
            ("learn about black holes", "research black holes"),
            ("learn more about the IELTS exam", "research IELTS exam"),
            ("compare rust and go", "research rust vs go"),
            (
                "what is the difference between tcp and udp",
                "research tcp vs udp",
            ),
            ("python vs javascript", "research python vs javascript"),
            // Files are compared with diff (the model), not researched.
            ("compare main.rs and lib.rs", "compare main.rs and lib.rs"),
            ("search tmux on github", "web tmux site:github.com"),
            (
                "find rust tutorials on youtube",
                "web rust tutorials site:youtube.com",
            ),
            (
                "look up borrow checker on stack overflow",
                "web borrow checker site:stackoverflow.com",
            ),
            ("latest news about rust", "web rust news"),
            ("what's new in python?", "web python news"),
            // A local search stays local.
            ("search src for TODO", "search src for TODO"),
            ("compare ~/a and ~/b", "compare ~/a and ~/b"),
            // Nothing to fix.
            ("show the files in src", "show the files in src"),
            ("reach the server", "reach the server"),
        ] {
            assert_eq!(rewrite(step, here()), rewritten, "{step}");
        }
    }

    #[test]
    fn test_find_url_and_page_tool() {
        assert_eq!(
            find_url("research about this 'https://sohidul.site/'").as_deref(),
            Some("https://sohidul.site/")
        );
        assert_eq!(
            find_url("what is on sohidul.site?").as_deref(),
            Some("https://sohidul.site")
        );
        assert_eq!(find_url("show main.rs and notes.md"), None);
        assert_eq!(find_url("mail me at a@b.com"), None);
        for step in [
            "research about this 'https://sohidul.site/'",
            "research about this side what is on this website content 'https://sohidul.site/'",
            "summarize https://example.com/docs",
            "sohidul.site",
            "what is on example.org",
        ] {
            assert!(PageTool.claims(step), "{step}");
            match PageTool.decide(step, &Memory::default()) {
                Decision::Report {
                    proposal, topic, ..
                } => {
                    assert!(proposal.command.starts_with("lightpanda "), "{proposal:?}");
                    assert!(topic.contains('.'), "{topic}");
                }
                other => panic!("{step}: {other:?}"),
            }
        }
        for step in [
            "whois sohidul.site",
            "scan ports 192.168.1.1",
            "ping google.com",
            "git clone https://github.com/x/y",
            "web open https://example.com",
            "download https://example.com/file.iso",
            "show the files in src",
        ] {
            assert!(!PageTool.claims(step), "{step}");
        }
    }

    #[test]
    fn test_result_numbers() {
        for (step, n) in [
            ("open 2", 2),
            ("open result 3", 3),
            ("read the first result", 1),
            ("open the 3rd link", 3),
            ("visit #4", 4),
            ("open the second one", 2),
            ("read result 1 please", 1),
        ] {
            assert_eq!(result_number(step), Some(n), "{step}");
        }
        for step in [
            "open the door",
            "read the first",
            "open 99",
            "show the files",
            "open src",
        ] {
            assert_eq!(result_number(step), None, "{step}");
        }
        let mut memory = Memory::default();
        assert!(
            matches!(ResultTool.decide("open 1", &memory), Decision::Say(s) if s.contains("no search results"))
        );
        memory.set_links(vec!["https://ielts.org/".into(), "https://idp.com/".into()]);
        match ResultTool.decide("open the second result", &memory) {
            Decision::Report {
                proposal, topic, ..
            } => {
                assert!(proposal.command.ends_with("https://idp.com/"));
                assert_eq!(topic, "idp.com");
            }
            other => panic!("{other:?}"),
        }
        assert!(
            matches!(ResultTool.decide("open 5", &memory), Decision::Say(s) if s.contains("1–2"))
        );
    }

    #[test]
    fn test_structure_requests() {
        for (step, dir) in [
            (
                "understand my curent system folderstacter like tree that i can see if i need any think",
                None,
            ),
            ("show the folder structure", None),
            ("project tree", None),
            ("directory layout of src", Some("src")),
            ("show the file tree in ~/Downloads", Some("~/Downloads")),
            ("folder structure of the whole system", Some("/")),
            ("folders", None),
            ("folders docs", Some("docs")),
        ] {
            assert_eq!(
                structure_request(step),
                Some(dir.map(String::from)),
                "{step}"
            );
        }
        for step in [
            "display the tree of mounted file systems",
            "is my working tree clean",
            "show the process tree",
            "cargo tree",
            "show the files in src",
        ] {
            assert_eq!(structure_request(step), None, "{step}");
        }
    }

    #[test]
    fn test_packages_requests() {
        for step in [
            "how many tools currently downloaded on my system or the packages",
            "what packages are installed",
            "how many programs are installed on this computer",
            "list all installed software",
            "how many tools i have",
            "how many programs do i have",
            "what apps i've got",
            "packages",
        ] {
            assert!(packages_request(step), "{step}");
        }
        for step in [
            "how many tools do you have",
            "what tools does cyore have",
            "how many tools do you have that i have not used",
            "which tools have i learned",
            "is git installed",
            "where is python installed",
            "list upgradable packages",
            "update my packages",
        ] {
            assert!(!packages_request(step), "{step}");
        }
    }

    #[test]
    fn test_expand_notes() {
        let steps = |s: &[&str]| s.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        for (input, output, expected) in [
            (
                &["make a note about the tmux after web search"][..],
                "",
                &["research tmux", "remember tmux"][..],
            ),
            (
                &["make a note about the tmux after web serch"][..],
                "",
                &["research tmux", "remember tmux"][..],
            ),
            (
                &["research tmux and make a note"][..],
                "",
                &["research tmux", "remember tmux"][..],
            ),
            (
                &["search rust online and remember it"][..],
                "",
                &["search rust online", "remember rust"][..],
            ),
            // The last answer is about tmux: it is noted as it is.
            (
                &["make a note about tmux"][..],
                "tmux is a terminal multiplexer",
                &["remember tmux"][..],
            ),
            // It is not: research first.
            (
                &["take notes on rust"][..],
                "total 8",
                &["research rust", "remember rust"][..],
            ),
            // "research X, then make a note": the topic of the step before.
            (
                &["research IELTS", "make a note"][..],
                "",
                &["research IELTS", "remember IELTS"][..],
            ),
            (
                &["show the files in src"][..],
                "",
                &["show the files in src"][..],
            ),
            (&["notes"][..], "", &["notes"][..]),
        ] {
            assert_eq!(
                expand_notes(steps(input), output),
                steps(expected),
                "{input:?}"
            );
        }
    }

    /// The new rules never take a sentence of the command dataset from the intent it belongs to
    /// (only research, Cyore questions and unknown requests may be rewritten or claimed).
    #[test]
    fn test_rules_leave_the_dataset_alone() {
        use dataset::catalog::{ABOUT_CYORE, INTENTS, POOLS, WEB_RESEARCH};
        use dataset::grammar::expand;
        let mut taken = Vec::new();
        for intent in INTENTS {
            if [WEB_RESEARCH, ABOUT_CYORE].contains(&intent.name) {
                continue;
            }
            let mut sentences: Vec<String> = Vec::new();
            for line in intent.phrasings {
                let body = line
                    .strip_prefix("do: ")
                    .or_else(|| line.strip_prefix("ask: "))
                    .unwrap_or(line);
                sentences.extend(expand(body).unwrap());
            }
            sentences.extend(intent.dev.iter().map(|s| s.to_string()));
            for sentence in sentences {
                let mut filled = sentence.clone();
                for pool in POOLS {
                    filled = filled.replace(&format!("{{{}}}", pool.name), pool.train[0]);
                }
                let claimed = [
                    (
                        "rewrite",
                        rewrite(&filled, here())
                            != filled.split_whitespace().collect::<Vec<_>>().join(" "),
                    ),
                    ("page", PageTool.claims(&filled)),
                    ("result", ResultTool.claims(&filled)),
                    ("structure", StructureTool.claims(&filled)),
                    ("packages", PackagesTool.claims(&filled)),
                    (
                        "notes",
                        expand_notes(vec![filled.clone()], "") != vec![filled.clone()],
                    ),
                ];
                for (rule, yes) in claimed {
                    if yes {
                        taken.push(format!("{rule}: {} \"{filled}\"", intent.name));
                    }
                }
            }
        }
        taken.sort();
        taken.dedup();
        assert!(
            taken.is_empty(),
            "{} taken:\n{}",
            taken.len(),
            taken.join("\n")
        );
    }
}
