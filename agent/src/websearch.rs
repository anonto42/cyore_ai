// Optional whole-internet web search (add-web-search). The web tool reads pages with Lightpanda
// under `--obey-robots`, and every general search engine closes its results to robots (DuckDuckGo
// and SearXNG bot-CAPTCHA, Mojeek/Marginalia/SerpAPI/Google `Disallow` their search path), so a
// robots-obeying browser can reach none of them. To search the whole internet Cyore instead calls a
// search *API* the user has a key for — which is an authorized client, not a crawler, so robots.txt
// does not apply — and parses its JSON.
//
// Out of the box it uses DuckDuckGo's Instant Answer API, a keyless endpoint reached with just
// `curl` — so web search works automatically, with no setup and no heavy software (no browser, no
// local engine), staying true to Cyore's light footprint. DuckDuckGo answers well-known
// (encyclopedic) topics; for whole-internet results the user points `CYORE_SEARCH_URL` at a search
// API they have a key for (a template with `{query}`, and optionally `{key}`); `CYORE_SEARCH_KEY`
// fills the key, and `CYORE_SEARCH_HEADER` (e.g. `X-Subscription-Token: {key}`) carries a header
// key instead. The design is provider-agnostic (SerpAPI, a self-hosted SearXNG with `format=json`,
// Brave, …) and no key ships in the binary. `web wikipedia <words>` still searches Wikipedia.
//
// The fetch uses `curl` (as `upgrade.rs` does for GitHub) — not Lightpanda, which would obey the
// API's robots.txt and refuse. The request goes only to the one host in the template; the query is
// URL-encoded (one argument, no shell syntax); the key is sent but masked everywhere it is shown.

use std::process::Command;
use std::time::Duration;

use crate::tools::encode_query;

const URL_VAR: &str = "CYORE_SEARCH_URL";
const KEY_VAR: &str = "CYORE_SEARCH_KEY";
const HEADER_VAR: &str = "CYORE_SEARCH_HEADER";

/// DuckDuckGo's Instant Answer API — the built-in, keyless default backend. No signup and just a
/// `curl` call, so web search is automatic out of the box and the binary stays light. It answers
/// well-known (encyclopedic) topics; for whole-internet results set `CYORE_SEARCH_URL`.
const DUCKDUCKGO_URL: &str =
    "https://api.duckduckgo.com/?q={query}&format=json&no_html=1&skip_disambig=1";

/// The search backend. Taken from the environment when set, otherwise the built-in DuckDuckGo
/// default (see `resolve`), so web search always has somewhere to go without any setup.
#[derive(Debug, Clone)]
pub struct Config {
    /// A URL template containing `{query}` and, optionally, `{key}`.
    url_template: String,
    /// The key for `{key}` and for the header; `None` for a keyless backend (e.g. own SearXNG).
    key: Option<String>,
    /// A header template such as `X-Subscription-Token: {key}`, for providers whose key is a header.
    header_template: Option<String>,
}

impl Config {
    /// Read the backend from the environment, or `None` when `CYORE_SEARCH_URL` is unset/empty.
    pub fn from_env() -> Option<Config> {
        let var = |name: &str| std::env::var(name).ok().filter(|s| !s.trim().is_empty());
        Some(Config {
            url_template: var(URL_VAR)?,
            key: var(KEY_VAR),
            header_template: var(HEADER_VAR),
        })
    }

    /// From explicit values (for tests).
    pub fn new(url_template: &str, key: Option<&str>, header_template: Option<&str>) -> Config {
        Config {
            url_template: url_template.to_string(),
            key: key.map(str::to_string),
            header_template: header_template.map(str::to_string),
        }
    }

    /// The built-in default backend: DuckDuckGo, keyless, reached with `curl`. Used when the user
    /// has not set `CYORE_SEARCH_URL`, so searching works with no setup.
    pub fn default_backend() -> Config {
        Config::new(DUCKDUCKGO_URL, None, None)
    }

    /// The backend to actually use for a search: the one from the environment if set, otherwise the
    /// built-in DuckDuckGo default. There is always a backend, so web search is never "off".
    pub fn resolve() -> Config {
        Config::from_env().unwrap_or_else(Config::default_backend)
    }

    /// True when this is the built-in DuckDuckGo default (no `CYORE_SEARCH_URL` set), for `/status`.
    pub fn is_default(&self) -> bool {
        self.url_template == DUCKDUCKGO_URL && self.key.is_none()
    }

    /// The host the search is sent to, for showing the user where their query goes.
    pub fn host(&self) -> String {
        host_of(&self.url_template)
    }

    /// The real URL for `query`, with `{query}` and `{key}` filled in.
    fn url(&self, query: &str) -> String {
        fill(
            &self.url_template,
            &encode_query(query),
            self.key.as_deref(),
        )
    }

    /// The URL with the key hidden, safe to show or save.
    pub fn masked_url(&self, query: &str) -> String {
        mask(&self.url(query), self.key.as_deref())
    }

    /// The HTTP header to send (`name: value` with `{key}` filled), if one is configured.
    fn header(&self) -> Option<String> {
        self.header_template
            .as_ref()
            .map(|h| fill(h, "", self.key.as_deref()))
    }
}

/// Replace `{query}` and `{key}` in a template. A `{key}` with no key becomes empty.
fn fill(template: &str, query: &str, key: Option<&str>) -> String {
    template
        .replace("{query}", query)
        .replace("{key}", key.unwrap_or(""))
}

/// Hide the key value in `text` (so an inlined key is masked too, not only `{key}`).
fn mask(text: &str, key: Option<&str>) -> String {
    match key {
        Some(k) if !k.is_empty() => text.replace(k, "***"),
        _ => text.to_string(),
    }
}

/// The host part of a URL (between `://` and the next `/`, `?` or `:`); the whole string if it has
/// no scheme. Used only to tell the user where the query is sent.
fn host_of(url: &str) -> String {
    let after = url.split_once("://").map(|(_, r)| r).unwrap_or(url);
    after
        .split(['/', '?', '#', ':'])
        .next()
        .unwrap_or(after)
        .to_string()
}

/// One search result.
#[derive(Debug, Clone, PartialEq)]
pub struct SearchResult {
    pub title: String,
    pub url: String,
    pub snippet: String,
}

/// Run the search with `curl` and return the raw body, or an error message. The query is URL-encoded
/// into the template; the key is sent in the URL or a header. A generic `User-Agent` is sent (no
/// personal data). Only the one configured host is contacted.
pub fn fetch(config: &Config, query: &str, timeout: Duration) -> Result<String, String> {
    let mut cmd = Command::new("curl");
    cmd.arg("-sS") // quiet, but report errors
        .arg("--max-time")
        .arg(timeout.as_secs().max(1).to_string())
        .arg("-A")
        .arg("cyore")
        .arg("-H")
        .arg("Accept: application/json");
    if let Some(header) = config.header() {
        cmd.arg("-H").arg(header);
    }
    cmd.arg(config.url(query));
    let output = cmd
        .output()
        .map_err(|e| format!("could not run curl (needed for web search): {e}"))?;
    if !output.status.success() {
        let why = String::from_utf8_lossy(&output.stderr);
        let why = mask(why.trim(), config.key.as_deref());
        return Err(if why.is_empty() {
            "the search request failed".to_string()
        } else {
            format!("the search request failed: {why}")
        });
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

/// Parse up to `max` results from a provider's JSON. Provider-agnostic: it finds the array of result
/// objects (most providers nest it differently — `organic_results`, `results`, `web.results`,
/// `items`), choosing the array with the most objects that carry both a title and a link.
pub fn parse_results(body: &str, max: usize) -> Vec<SearchResult> {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(body) else {
        return Vec::new();
    };
    // The DuckDuckGo Instant Answer API has a distinctive shape whose most useful part (the
    // abstract) is not in an array, so it is parsed on its own. It only answers well-known
    // encyclopedic topics; for other queries it is empty, and we fall through to the generic walk.
    if value.get("RelatedTopics").is_some() || value.get("AbstractText").is_some() {
        let ddg = parse_duckduckgo(&value, max);
        if !ddg.is_empty() {
            return ddg;
        }
    }
    let mut candidates: Vec<Vec<SearchResult>> = Vec::new();
    collect_candidates(&value, &mut candidates);
    // The best candidate is the longest list of results (ties keep the first found).
    let mut best = candidates
        .into_iter()
        .max_by_key(|c| c.len())
        .unwrap_or_default();
    best.truncate(max);
    best
}

/// A DuckDuckGo Instant Answer item (`Results[]` and `RelatedTopics[]` entries), if it is a link.
fn ddg_topic(value: &serde_json::Value) -> Option<SearchResult> {
    let obj = value.as_object()?;
    let url = obj.get("FirstURL").and_then(serde_json::Value::as_str)?;
    let text = obj.get("Text").and_then(serde_json::Value::as_str)?.trim();
    (url.starts_with("http") && !text.is_empty()).then(|| SearchResult {
        title: text.to_string(),
        url: url.to_string(),
        snippet: String::new(),
    })
}

/// Parse a DuckDuckGo Instant Answer response: the abstract first (a summary, often from Wikipedia),
/// then the official results, then related topics (disambiguation groups flattened).
fn parse_duckduckgo(value: &serde_json::Value, max: usize) -> Vec<SearchResult> {
    let Some(obj) = value.as_object() else {
        return Vec::new();
    };
    let field = |key: &str| {
        obj.get(key)
            .and_then(serde_json::Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string()
    };
    let mut out = Vec::new();
    let (abstract_text, abstract_url) = (field("AbstractText"), field("AbstractURL"));
    if !abstract_text.is_empty() && abstract_url.starts_with("http") {
        let heading = field("Heading");
        out.push(SearchResult {
            title: if heading.is_empty() {
                "Summary".to_string()
            } else {
                heading
            },
            url: abstract_url,
            snippet: abstract_text,
        });
    }
    let array = |key: &str| obj.get(key).and_then(serde_json::Value::as_array);
    for result in array("Results").into_iter().flatten() {
        out.extend(ddg_topic(result));
    }
    for topic in array("RelatedTopics").into_iter().flatten() {
        // A disambiguation group is `{ "Name": …, "Topics": [ … ] }`; otherwise a plain topic.
        match topic.as_object().and_then(|o| o.get("Topics")) {
            Some(serde_json::Value::Array(subtopics)) => {
                for sub in subtopics {
                    out.extend(ddg_topic(sub));
                }
            }
            _ => out.extend(ddg_topic(topic)),
        }
    }
    out.truncate(max);
    out
}

/// Walk the JSON, recording every array whose elements look like search results.
fn collect_candidates(value: &serde_json::Value, out: &mut Vec<Vec<SearchResult>>) {
    match value {
        serde_json::Value::Array(items) => {
            let results: Vec<SearchResult> = items.iter().filter_map(result_of).collect();
            if !results.is_empty() {
                out.push(results);
            }
            for item in items {
                collect_candidates(item, out);
            }
        }
        serde_json::Value::Object(map) => {
            for val in map.values() {
                collect_candidates(val, out);
            }
        }
        _ => {}
    }
}

/// A result from a JSON object, if it has both a title and a link. Field names vary by provider.
fn result_of(value: &serde_json::Value) -> Option<SearchResult> {
    let obj = value.as_object()?;
    let field = |keys: &[&str]| {
        keys.iter()
            .find_map(|k| obj.get(*k).and_then(serde_json::Value::as_str))
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    let title = field(&["title", "name", "heading"])?;
    let url = field(&["url", "link", "href", "displayed_link"])?;
    // A link, not a relative ref or a nested object's stray string.
    if !url.starts_with("http") {
        return None;
    }
    let snippet = field(&[
        "snippet",
        "description",
        "content",
        "body",
        "abstract",
        "excerpt",
        "text",
    ])
    .unwrap_or_default();
    Some(SearchResult {
        title,
        url,
        snippet,
    })
}

/// Shorten `s` to about `max` characters on a word boundary, adding `…` when cut.
fn shorten(s: &str, max: usize) -> String {
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() <= max {
        return s;
    }
    let cut: String = s.chars().take(max).collect();
    let trimmed = cut.rsplit_once(' ').map(|(a, _)| a).unwrap_or(&cut);
    format!("{trimmed}…")
}

/// The results shown for a plain web search: numbered title, link and snippet.
pub fn format_results(query: &str, host: &str, results: &[SearchResult]) -> String {
    if results.is_empty() {
        return format!("No web results for \"{query}\" (from {host}).\n");
    }
    let mut out = format!("Web results for \"{query}\" (from {host}):\n\n");
    for (i, r) in results.iter().enumerate() {
        out.push_str(&format!("{}. {}\n   {}\n", i + 1, r.title, r.url));
        if !r.snippet.is_empty() {
            out.push_str(&format!("   {}\n", shorten(&r.snippet, 240)));
        }
        out.push('\n');
    }
    out
}

/// A short research report built from the results (no page is read; the snippets are the material).
pub fn format_report(topic: &str, host: &str, results: &[SearchResult]) -> String {
    if results.is_empty() {
        return format!("No web results to report on for \"{topic}\" (from {host}).\n");
    }
    let mut out = format!("# Report: {topic}\n\n## What the web says\n\n");
    for r in results {
        out.push_str(&format!("- {}", r.title));
        if !r.snippet.is_empty() {
            out.push_str(&format!(" — {}", shorten(&r.snippet, 200)));
        }
        out.push_str(&format!("\n  {}\n", r.url));
    }
    out.push_str(&format!(
        "\nSource: a web search from {host} (top {} results). Made by Cyore's own summary, no AI.\n",
        results.len()
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fill_and_mask_hide_the_key() {
        let c = Config::new(
            "https://serpapi.com/search.json?api_key={key}&q={query}",
            Some("SECRET123"),
            None,
        );
        let real = c.url("rust lang");
        assert!(real.contains("api_key=SECRET123"));
        assert!(real.contains("q=rust+lang")); // encoded
        let shown = c.masked_url("rust lang");
        assert!(shown.contains("api_key=***"), "{shown}");
        assert!(!shown.contains("SECRET123"));
        assert_eq!(c.host(), "serpapi.com");
    }

    #[test]
    fn test_mask_hides_inlined_key_too() {
        // Key baked straight into the template (not via {key}) is still masked.
        let c = Config::new(
            "https://api.x/search?token=ABCDEF&q={query}",
            Some("ABCDEF"),
            None,
        );
        assert!(!c.masked_url("cats").contains("ABCDEF"));
    }

    #[test]
    fn test_header_fills_key() {
        let c = Config::new(
            "https://api.search.brave.com/res/v1/web/search?q={query}",
            Some("brave-key"),
            Some("X-Subscription-Token: {key}"),
        );
        assert_eq!(
            c.header().as_deref(),
            Some("X-Subscription-Token: brave-key")
        );
    }

    #[test]
    fn test_parse_serpapi_shape() {
        let json = r#"{"organic_results":[
            {"title":"Rust","link":"https://www.rust-lang.org/","snippet":"A language empowering everyone."},
            {"title":"Rust (programming language)","link":"https://en.wikipedia.org/wiki/Rust","snippet":"Systems language."}
        ],"related_searches":[{"query":"go lang"}]}"#;
        let r = parse_results(json, 5);
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].title, "Rust");
        assert_eq!(r[0].url, "https://www.rust-lang.org/");
        assert!(r[0].snippet.contains("empowering"));
    }

    #[test]
    fn test_parse_searxng_shape() {
        let json = r#"{"query":"rust","number_of_results":2,"results":[
            {"url":"https://www.rust-lang.org/","title":"Rust","content":"A language."},
            {"url":"https://doc.rust-lang.org/","title":"Docs","content":"The book."}
        ]}"#;
        let r = parse_results(json, 5);
        assert_eq!(r.len(), 2);
        assert_eq!(r[1].url, "https://doc.rust-lang.org/");
        assert_eq!(r[1].snippet, "The book.");
    }

    #[test]
    fn test_parse_brave_shape_nested() {
        let json = r#"{"web":{"results":[
            {"title":"Rust","url":"https://www.rust-lang.org/","description":"Fast and safe."}
        ]},"query":{"original":"rust"}}"#;
        let r = parse_results(json, 5);
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].snippet, "Fast and safe.");
    }

    #[test]
    fn test_parse_google_shape_and_prefers_largest() {
        let json = r#"{"items":[
            {"title":"A","link":"https://a.example/","snippet":"one"},
            {"title":"B","link":"https://b.example/","snippet":"two"},
            {"title":"C","link":"https://c.example/","snippet":"three"}
        ],"promotions":[{"title":"Ad","link":"https://ad.example/"}]}"#;
        let r = parse_results(json, 10);
        // The 3-item "items" array wins over the 1-item "promotions" array.
        assert_eq!(r.len(), 3);
        assert_eq!(r[2].title, "C");
    }

    #[test]
    fn test_parse_duckduckgo_instant_answer() {
        let json = r#"{
            "Heading":"Rust (programming language)",
            "AbstractText":"Rust is a general-purpose programming language.",
            "AbstractURL":"https://en.wikipedia.org/wiki/Rust_(programming_language)",
            "Results":[{"FirstURL":"https://www.rust-lang.org/","Text":"Rust Programming Language"}],
            "RelatedTopics":[
                {"FirstURL":"https://duckduckgo.com/c/Rust","Text":"Rust Category"},
                {"Name":"Group","Topics":[{"FirstURL":"https://doc.rust-lang.org/","Text":"The Rust docs"}]}
            ]
        }"#;
        let r = parse_results(json, 10);
        // The abstract comes first, then the official result, then related/flattened topics.
        assert_eq!(r[0].title, "Rust (programming language)");
        assert!(r[0].snippet.contains("general-purpose"));
        assert_eq!(
            r[0].url,
            "https://en.wikipedia.org/wiki/Rust_(programming_language)"
        );
        assert!(r.iter().any(|x| x.url == "https://www.rust-lang.org/"));
        assert!(r.iter().any(|x| x.url == "https://doc.rust-lang.org/")); // flattened from a group
    }

    #[test]
    fn test_parse_duckduckgo_empty_falls_through() {
        // An empty Instant Answer (no results for a general query) yields nothing, not a crash.
        let json = r#"{"Heading":"","AbstractText":"","Results":[],"RelatedTopics":[]}"#;
        assert!(parse_results(json, 5).is_empty());
    }

    #[test]
    fn test_parse_junk_and_relative_links() {
        assert!(parse_results("not json", 5).is_empty());
        assert!(parse_results("{}", 5).is_empty());
        // Relative links are not results.
        let json = r#"{"results":[{"title":"x","url":"/local/page"}]}"#;
        assert!(parse_results(json, 5).is_empty());
    }

    #[test]
    fn test_format_results_and_report() {
        let rs = vec![SearchResult {
            title: "Rust".into(),
            url: "https://www.rust-lang.org/".into(),
            snippet: "A language empowering everyone to build reliable and efficient software."
                .into(),
        }];
        let listed = format_results("rust", "serpapi.com", &rs);
        assert!(listed.contains("1. Rust"));
        assert!(listed.contains("https://www.rust-lang.org/"));
        let report = format_report("rust", "serpapi.com", &rs);
        assert!(report.starts_with("# Report: rust"));
        assert!(report.contains("Source: a web search from serpapi.com"));
        // No web results → a clear message, not an empty report.
        assert!(format_results("zzz", "h", &[]).contains("No web results"));
    }

    #[test]
    fn test_fetch_reads_and_parses_a_file_url() {
        // curl supports file://, so fetch + parse can be exercised end to end without a server.
        // If curl is missing (some minimal envs), the fetch errors and we skip the assertion.
        let dir = std::env::temp_dir().join(format!("cyore-search-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("fixture.json");
        std::fs::write(
            &file,
            r#"{"results":[{"title":"X","url":"https://x.example/","content":"hi there"}]}"#,
        )
        .unwrap();
        let config = Config::new(&format!("file://{}", file.display()), None, None);
        if let Ok(body) = fetch(&config, "ignored", Duration::from_secs(5)) {
            let results = parse_results(&body, 5);
            assert_eq!(results.len(), 1);
            assert_eq!(results[0].url, "https://x.example/");
            assert_eq!(results[0].snippet, "hi there");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_shorten_on_word_boundary() {
        let s = shorten("the quick brown fox jumps over the lazy dog", 15);
        assert!(s.ends_with('…'));
        assert!(s.len() <= 18);
        assert_eq!(shorten("short", 100), "short");
    }
}
