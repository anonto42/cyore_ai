// Decide: tools look at one step and decide what to do (design.md, decision 7).
//
// Built-in tools claim exact words ("history", "again", …) before the model sees the step; the
// model is the last tool and claims everything else. A tool can only *propose* a command; the
// agent alone checks, shows, confirms and runs it, so no tool can bypass the safety layer.
// Adding a capability = one new `Tool` implementation.

use std::collections::BTreeMap;

use intent::predict::{Prediction, Predictor};

use crate::memory::Memory;
use crate::safety::{WEB_FLAGS, is_domain, private_target_problem};

/// A command a tool wants to run, with the slot values it came from (for the safety check).
#[derive(Debug, Clone, PartialEq)]
pub struct Proposal {
    pub command: String,
    pub slots: BTreeMap<String, String>,
    /// Why this command, shown to the user (e.g. "list_files, confidence 0.97").
    pub why: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Decision {
    /// Just tell the user something.
    Say(String),
    Propose(Proposal),
    Quit,
}

pub trait Tool {
    fn name(&self) -> &str;
    /// One line for `help`.
    fn help(&self) -> &str;
    /// Does this tool handle the step (checked in order; the first claim wins)?
    fn claims(&self, step: &str) -> bool;
    fn decide(&self, step: &str, memory: &Memory) -> Decision;
}

/// Is the step exactly one of `words` (case-insensitive), with or without trailing `?!.`?
pub(crate) fn is_word(step: &str, words: &[&str]) -> bool {
    let raw = step.trim();
    let bare = raw.trim_end_matches(['?', '!', '.']);
    words
        .iter()
        .any(|w| raw.eq_ignore_ascii_case(w) || bare.eq_ignore_ascii_case(w))
}

pub struct HelpTool {
    /// Built by the agent from all tools' `help` lines.
    pub text: String,
}

impl Tool for HelpTool {
    fn name(&self) -> &str {
        "help"
    }
    fn help(&self) -> &str {
        "help: show this list"
    }
    fn claims(&self, step: &str) -> bool {
        is_word(step, &["help"])
    }
    fn decide(&self, _: &str, _: &Memory) -> Decision {
        Decision::Say(self.text.clone())
    }
}

pub struct HistoryTool;

impl Tool for HistoryTool {
    fn name(&self) -> &str {
        "history"
    }
    fn help(&self) -> &str {
        "history: list the recent commands and what happened to each"
    }
    fn claims(&self, step: &str) -> bool {
        is_word(step, &["history"])
    }
    fn decide(&self, _: &str, memory: &Memory) -> Decision {
        if memory.is_empty() {
            return Decision::Say("No commands yet.".to_string());
        }
        let lines: Vec<String> = memory
            .entries()
            .enumerate()
            .map(|(i, e)| {
                let command = crate::quoting::display(&e.command);
                format!("{:>3}. {command}   ({})", i + 1, e.outcome)
            })
            .collect();
        Decision::Say(lines.join("\n"))
    }
}

pub struct AgainTool;

impl Tool for AgainTool {
    fn name(&self) -> &str {
        "again"
    }
    fn help(&self) -> &str {
        "again: propose the last command again (you still confirm it)"
    }
    fn claims(&self, step: &str) -> bool {
        is_word(step, &["again", "repeat", "!!"])
    }
    fn decide(&self, _: &str, memory: &Memory) -> Decision {
        match memory.last() {
            Some(e) => Decision::Propose(Proposal {
                command: e.command.clone(),
                slots: e.slots.clone(),
                why: "repeating the last command".to_string(),
            }),
            None => Decision::Say("There is no previous command to repeat.".to_string()),
        }
    }
}

pub struct QuitTool;

impl Tool for QuitTool {
    fn name(&self) -> &str {
        "quit"
    }
    fn help(&self) -> &str {
        "quit (or exit): leave Cyore"
    }
    fn claims(&self, step: &str) -> bool {
        is_word(step, &["quit", "exit", "bye"])
    }
    fn decide(&self, _: &str, _: &Memory) -> Decision {
        Decision::Quit
    }
}

/// Where `web <words>` searches. Wikipedia's robots.txt allows `Special:Search` (general search
/// engines such as Brave, Bing and DuckDuckGo forbid bots), and it jumps straight to the
/// best-matching article.
const WEB_SEARCH_URL: &str = "https://en.wikipedia.org/wiki/Special:Search?search=";

const WEB_USAGE: &str = "Usage: \"web <words>\" (or \"search the web for <words>\") searches Wikipedia; \"web open <url>\" reads a page. Both need Lightpanda (https://lightpanda.io/).";

/// Percent-encode search words for a URL: ASCII letters and digits stay, a space becomes `+`,
/// and every other byte becomes `%XX`. So the URL has no whitespace (it stays one argument), no
/// shell syntax such as `&` or `;`, and never starts with `-`.
pub fn encode_query(words: &str) -> String {
    let mut out = String::new();
    for byte in words.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' => out.push(byte as char),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// If `step` starts with `prefix` (any case) followed by a space or the end, the rest, trimmed.
pub(crate) fn after_prefix<'s>(step: &'s str, prefix: &str) -> Option<&'s str> {
    let head = step.get(..prefix.len())?;
    let rest = &step[prefix.len()..];
    let at_word_end = rest.is_empty() || rest.starts_with(char::is_whitespace);
    (head.eq_ignore_ascii_case(prefix) && at_word_end).then(|| rest.trim())
}

/// Web search and page reading through Lightpanda (a small headless browser). Claimed by an
/// explicit prefix, so it never takes local requests like "search src for TODO" from the model.
pub struct WebTool;

impl WebTool {
    /// The words after the prefix, if this step is for the web tool.
    fn rest(step: &str) -> Option<&str> {
        let step = step.trim();
        after_prefix(step, "search the web for").or_else(|| after_prefix(step, "web"))
    }

    fn fetch(url: &str, slots: BTreeMap<String, String>, why: String) -> Decision {
        Decision::Propose(Proposal {
            command: format!("lightpanda {} {url}", WEB_FLAGS.join(" ")),
            slots,
            why,
        })
    }
}

impl Tool for WebTool {
    fn name(&self) -> &str {
        "web"
    }
    fn help(&self) -> &str {
        "web <words>: search Wikipedia; web open <url>: read a page (needs Lightpanda)"
    }
    fn claims(&self, step: &str) -> bool {
        Self::rest(step).is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        let Some(rest) = Self::rest(step) else {
            return Decision::Say(WEB_USAGE.to_string());
        };
        // "web open <url>": read one page. Only "web open", not "search the web for open …".
        if let Some(url) = after_prefix(step.trim(), "web open") {
            if url.is_empty() || url.contains(char::is_whitespace) {
                return Decision::Say(WEB_USAGE.to_string());
            }
            if !(url.starts_with("https://") || url.starts_with("http://")) {
                return Decision::Say(format!(
                    "I can only open http:// or https:// pages, not \"{url}\"."
                ));
            }
            let slots = BTreeMap::from([("url".to_string(), url.to_string())]);
            return Self::fetch(url, slots, "web page".to_string());
        }
        if rest.is_empty() {
            return Decision::Say(WEB_USAGE.to_string());
        }
        // The encoded words, not the raw ones, are what reach the command line.
        let query = encode_query(rest);
        let url = format!("{WEB_SEARCH_URL}{query}");
        let slots = BTreeMap::from([("query".to_string(), query)]);
        Self::fetch(&url, slots, format!("search Wikipedia for \"{rest}\""))
    }
}

// ---------------------------------------------------------------------------------------------
// Recon tools (add-recon-tools). They look at other machines, domains and places, so each is
// narrower than it could be: scans stay on loopback and private networks, whois takes one plain
// domain, and the map and dork tools only print a link for the user's own browser (the services
// behind them forbid bots), so they contact nothing at all.

const SCAN_REMINDER: &str = "only scan networks you own or may test";
const SCAN_USAGE: &str = "Usage: \"scan ports <address>\" (e.g. scan ports 192.168.1.10 or scan ports localhost) or \"scan network <range>\" (e.g. scan network 192.168.1.0/24). Only loopback and private addresses.";

/// Port scans and host discovery with the built-in `portscan` and `netscan`. Claims only `scan ports …` and `scan network …`:
/// a bare "scan …" is a local text search for the model ("scan src for TODO").
pub struct ScanTool;

impl ScanTool {
    /// (is it host discovery?, the target words) if this step is a scan.
    fn parse(step: &str) -> Option<(bool, &str)> {
        let step = step.trim();
        after_prefix(step, "scan ports")
            .map(|rest| (false, rest))
            .or_else(|| after_prefix(step, "scan network").map(|rest| (true, rest)))
    }
}

impl Tool for ScanTool {
    fn name(&self) -> &str {
        "scan"
    }
    fn help(&self) -> &str {
        "scan ports <address> / scan network <range>: built-in scans of your own machine or home network only"
    }
    fn claims(&self, step: &str) -> bool {
        Self::parse(step).is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        let Some((discover, target)) = Self::parse(step) else {
            return Decision::Say(SCAN_USAGE.to_string());
        };
        if target.is_empty() || target.contains(char::is_whitespace) {
            return Decision::Say(SCAN_USAGE.to_string());
        }
        // Say why here, kindly; `safety::check` enforces the same rule regardless.
        if let Some(problem) = private_target_problem(target) {
            return Decision::Say(format!("I won't scan that: {problem}."));
        }
        if !discover && target.contains('/') {
            return Decision::Say(
                "\"scan ports\" takes one address; use \"scan network\" for a range.".to_string(),
            );
        }
        let (program, what) = if discover {
            ("netscan", "find devices")
        } else {
            ("portscan", "port scan")
        };
        Decision::Propose(Proposal {
            command: format!("{program} {target}"),
            slots: BTreeMap::from([("target".to_string(), target.to_string())]),
            why: format!("built in: {what}: {SCAN_REMINDER}"),
        })
    }
}

/// The public registration record of a domain.
pub struct WhoisTool;

impl Tool for WhoisTool {
    fn name(&self) -> &str {
        "whois"
    }
    fn help(&self) -> &str {
        "whois <domain>: who registered a domain (built in)"
    }
    fn claims(&self, step: &str) -> bool {
        after_prefix(step.trim(), "whois").is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        let domain = after_prefix(step.trim(), "whois").unwrap_or_default();
        if domain.is_empty() {
            return Decision::Say("Usage: \"whois <domain>\", e.g. whois example.com.".to_string());
        }
        if !is_domain(domain) {
            return Decision::Say(format!(
                "\"{domain}\" is not a domain name; try something like example.com."
            ));
        }
        Decision::Propose(Proposal {
            command: format!("whois {domain}"),
            slots: BTreeMap::from([("domain".to_string(), domain.to_string())]),
            why: "built in: public registration record".to_string(),
        })
    }
}

/// A tool that only prints a link built from the words after its prefix. Nothing is fetched.
pub struct LinkTool {
    prefix: &'static str,
    /// The link up to the encoded words.
    base: &'static str,
    help: &'static str,
    usage: &'static str,
}

impl LinkTool {
    /// `map <place>`: OpenStreetMap search. (Its search services, Nominatim and Photon, refuse
    /// bots, so Cyore hands the link to the user instead of fetching it.)
    pub fn map() -> Self {
        LinkTool {
            prefix: "map",
            base: "https://www.openstreetmap.org/search?query=",
            help: "map <place>: print an OpenStreetMap link (opens nothing)",
            usage: "Usage: \"map <place>\", e.g. map Dhaka.",
        }
    }

    /// `dork <query>`: a Google search with operators such as `site:` or `filetype:`, like
    /// DorkSearch builds. Google forbids bots, so this is a link, not a fetch.
    pub fn dork() -> Self {
        LinkTool {
            prefix: "dork",
            base: "https://www.google.com/search?q=",
            help: "dork <query>: print a Google search link, e.g. dork site:example.com filetype:pdf (opens nothing)",
            usage: "Usage: \"dork <query>\", e.g. dork site:example.com filetype:pdf.",
        }
    }
}

impl Tool for LinkTool {
    fn name(&self) -> &str {
        self.prefix
    }
    fn help(&self) -> &str {
        self.help
    }
    fn claims(&self, step: &str) -> bool {
        after_prefix(step.trim(), self.prefix).is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        let words = after_prefix(step.trim(), self.prefix).unwrap_or_default();
        if words.is_empty() {
            return Decision::Say(self.usage.to_string());
        }
        Decision::Say(format!(
            "{}{}\n(Not opened: copy it into your browser.)",
            self.base,
            encode_query(words)
        ))
    }
}

/// `shodan <ip>`: what Shodan's own scans already know about a public address, from its free,
/// keyless InternetDB (add-shodan-internetdb). Passive: Cyore asks Shodan and never contacts the
/// address. The command is a normal Lightpanda fetch with the fixed safe flags.
pub struct ShodanTool;

const INTERNETDB: &str = "https://internetdb.shodan.io/";

/// Why InternetDB cannot help with `ip`, if it cannot: it only knows public addresses.
fn not_public(ip: std::net::Ipv4Addr) -> Option<&'static str> {
    if ip.is_private() || ip.is_loopback() || ip.is_link_local() {
        Some("it is on a private or local network; use \"scan ports\" for your own machines")
    } else if ip.is_multicast() || ip.is_broadcast() || ip.is_unspecified() || ip.is_documentation()
    {
        Some("it is a special address that no internet host uses")
    } else {
        None
    }
}

impl Tool for ShodanTool {
    fn name(&self) -> &str {
        "shodan"
    }
    fn help(&self) -> &str {
        "shodan <public ip>: what Shodan already knows about an address (passive, needs Lightpanda)"
    }
    fn claims(&self, step: &str) -> bool {
        after_prefix(step.trim(), "shodan").is_some()
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        let target = after_prefix(step.trim(), "shodan").unwrap_or_default();
        if target.is_empty() || target.contains(char::is_whitespace) {
            return Decision::Say(
                "Usage: \"shodan <public ip>\", e.g. shodan 1.1.1.1. Find a site's address with \"dns example.com\"."
                    .to_string(),
            );
        }
        let Ok(ip) = target.parse::<std::net::Ipv4Addr>() else {
            return Decision::Say(format!(
                "\"{target}\" is not an IPv4 address. Look it up first with \"dns {target}\", then use shodan on the address."
            ));
        };
        if let Some(why) = not_public(ip) {
            return Decision::Say(format!("Shodan has nothing on {ip}: {why}."));
        }
        Decision::Propose(Proposal {
            command: format!("lightpanda {} {INTERNETDB}{ip}", WEB_FLAGS.join(" ")),
            slots: BTreeMap::new(),
            why: format!("Shodan InternetDB: passive lookup, {ip} itself is not contacted"),
        })
    }
}

/// Anything that turns a request into a prediction. The real one wraps the trained model;
/// tests use a lookup table.
pub trait Interpreter {
    fn interpret(&self, text: &str) -> Prediction;
}

/// The trained `intent` model with its confidence threshold.
pub struct ModelInterpreter {
    pub predictor: Predictor,
    pub threshold: f32,
}

impl Interpreter for ModelInterpreter {
    fn interpret(&self, text: &str) -> Prediction {
        self.predictor.predict(text, self.threshold)
    }
}

/// The seq2seq transformer (`cyore --brain transformer`) with its confidence threshold. It
/// returns the same `Prediction` as the joint model, so everything after it is unchanged.
pub struct TransformerInterpreter {
    pub predictor: intent::seq2seq::Seq2SeqPredictor,
    pub threshold: f32,
}

impl Interpreter for TransformerInterpreter {
    fn interpret(&self, text: &str) -> Prediction {
        self.predictor.predict(text, self.threshold)
    }
}

/// The model as a tool: claims every step no built-in claimed.
pub struct ModelTool {
    pub interpreter: Box<dyn Interpreter>,
}

impl Tool for ModelTool {
    fn name(&self) -> &str {
        "model"
    }
    fn help(&self) -> &str {
        "anything else: describe what you want, e.g. \"show the files in Downloads\" or \"how much disk space is left\""
    }
    fn claims(&self, _: &str) -> bool {
        true
    }
    fn decide(&self, step: &str, _: &Memory) -> Decision {
        // Quoted values ("My Files") become one-word stand-ins for the model (quoting.rs).
        let quoted = match crate::quoting::extract(step) {
            Ok(quoted) => quoted,
            Err(e) => return Decision::Say(format!("I can't read that: {e}.")),
        };
        let p = self.interpreter.interpret(&quoted.text);
        match (&p.command, p.reason.as_deref()) {
            (Some(command), _) => {
                let (command, slots, unused) =
                    crate::quoting::restore(command, &p.slots, &quoted.values);
                // Never drop a quoted value silently: the command would act on the wrong thing.
                if !unused.is_empty() {
                    let names: Vec<String> = unused.iter().map(|v| format!("\"{v}\"")).collect();
                    return Decision::Say(format!(
                        "I couldn't fit {} into a command for that. Try rephrasing, e.g. show the files in \"My Files\".",
                        names.join(", ")
                    ));
                }
                Decision::Propose(Proposal {
                    command,
                    slots,
                    why: format!("{}, confidence {:.2}", p.intent, p.confidence),
                })
            }
            (None, Some(reason)) if reason.starts_with("not sure") => {
                let guesses: Vec<String> = p
                    .top
                    .iter()
                    .map(|(intent, prob)| format!("{intent} ({prob:.2})"))
                    .collect();
                Decision::Say(format!(
                    "I'm not sure what you mean. My best guesses: {}. Could you rephrase?",
                    guesses.join(", ")
                ))
            }
            (None, Some(reason)) => Decision::Say(format!("I can't do that: {reason}.")),
            (None, None) => Decision::Say("I can't do that.".to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::{Entry, Outcome};

    #[test]
    fn test_builtins_claim_exact_words() {
        assert!(HistoryTool.claims("History"));
        assert!(!HistoryTool.claims("show my shell history file"));
        assert!(QuitTool.claims("exit"));
        assert!(QuitTool.claims("quit!"));
        assert!(AgainTool.claims("!!"));
        assert!(!AgainTool.claims("run it again please"));
    }

    #[test]
    fn test_history() {
        let mut memory = Memory::default();
        assert_eq!(
            HistoryTool.decide("history", &memory),
            Decision::Say("No commands yet.".into())
        );
        memory.remember(Entry {
            command: "pwd".into(),
            slots: BTreeMap::new(),
            outcome: Outcome::Declined,
        });
        match HistoryTool.decide("history", &memory) {
            Decision::Say(text) => assert!(text.contains("pwd") && text.contains("declined")),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn test_again() {
        let mut memory = Memory::default();
        assert!(
            matches!(AgainTool.decide("again", &memory), Decision::Say(t) if t.contains("no previous"))
        );
        memory.remember(Entry {
            command: "ls -la src".into(),
            slots: BTreeMap::from([("dir".into(), "src".into())]),
            outcome: Outcome::Ran(Some(0)),
        });
        match AgainTool.decide("again", &memory) {
            Decision::Propose(p) => {
                assert_eq!(p.command, "ls -la src");
                assert_eq!(p.slots["dir"], "src");
            }
            other => panic!("{other:?}"),
        }
    }

    use crate::safety::check;

    fn proposed(step: &str) -> Proposal {
        match WebTool.decide(step, &Memory::default()) {
            Decision::Propose(p) => p,
            other => panic!("{step}: {other:?}"),
        }
    }

    fn said(step: &str) -> String {
        match WebTool.decide(step, &Memory::default()) {
            Decision::Say(text) => text,
            other => panic!("{step}: {other:?}"),
        }
    }

    #[test]
    fn test_encode_query() {
        assert_eq!(encode_query("rust programming"), "rust+programming");
        assert_eq!(encode_query("cats & dogs; -rm"), "cats+%26+dogs%3B+%2Drm");
        assert_eq!(encode_query("a|b>c$(d)`e"), "a%7Cb%3Ec%24%28d%29%60e");
        // Non-ASCII text is encoded byte by byte (UTF-8).
        assert_eq!(encode_query("café"), "caf%C3%A9");
        assert_eq!(encode_query("-x"), "%2Dx");
    }

    #[test]
    fn test_web_claims() {
        for step in [
            "web rust",
            "Web rust",
            "WEB open https://a.b/",
            "search the web for black holes",
            "web",
        ] {
            assert!(WebTool.claims(step), "{step}");
        }
        // Local searches belong to the model; "website" is not "web".
        for step in [
            "search src for TODO",
            "search this folder for *.txt files",
            "website status",
            "show my files",
        ] {
            assert!(!WebTool.claims(step), "{step}");
        }
    }

    #[test]
    fn test_web_search_command() {
        let p = proposed("web rust programming language");
        assert_eq!(
            p.command,
            format!(
                "lightpanda {} https://en.wikipedia.org/wiki/Special:Search?search=rust+programming+language",
                WEB_FLAGS.join(" ")
            )
        );
        assert!(check(&p.command, &p.slots, None).is_ok());
        let p = proposed("search the web for black holes");
        assert!(p.command.ends_with("search=black+holes"), "{}", p.command);
    }

    #[test]
    fn test_web_special_characters_pass_safety() {
        let p = proposed("web cats & dogs -rm");
        assert!(p.command.ends_with("cats+%26+dogs+%2Drm"), "{}", p.command);
        assert!(check(&p.command, &p.slots, None).is_ok());
    }

    #[test]
    fn test_web_open() {
        let p = proposed("web open https://lightpanda.io/");
        assert!(
            p.command.ends_with(" https://lightpanda.io/"),
            "{}",
            p.command
        );
        assert_eq!(p.slots["url"], "https://lightpanda.io/");
        assert!(check(&p.command, &p.slots, None).is_ok());
        assert!(said("web open file:///etc/passwd").contains("only open http"));
        assert!(said("web open example.com").contains("only open http"));
    }

    fn decide(tool: &dyn Tool, step: &str) -> Decision {
        assert!(tool.claims(step), "{step} not claimed");
        tool.decide(step, &Memory::default())
    }

    fn proposal_of(tool: &dyn Tool, step: &str) -> Proposal {
        match decide(tool, step) {
            Decision::Propose(p) => p,
            other => panic!("{step}: {other:?}"),
        }
    }

    fn text_of(tool: &dyn Tool, step: &str) -> String {
        match decide(tool, step) {
            Decision::Say(text) => text,
            other => panic!("{step}: {other:?}"),
        }
    }

    #[test]
    fn test_scan_commands() {
        let p = proposal_of(&ScanTool, "scan ports localhost");
        assert_eq!(p.command, "portscan localhost");
        assert!(p.why.starts_with("built in:"), "{}", p.why);
        assert!(p.why.contains("only scan networks you own"), "{}", p.why);
        assert!(check(&p.command, &p.slots, None).is_ok());
        let p = proposal_of(&ScanTool, "Scan network 192.168.1.0/24");
        assert_eq!(p.command, "netscan 192.168.1.0/24");
        assert!(check(&p.command, &p.slots, None).is_ok());
    }

    #[test]
    fn test_scan_refusals_and_usage() {
        assert!(text_of(&ScanTool, "scan ports 8.8.8.8").contains("public address"));
        assert!(text_of(&ScanTool, "scan ports example.com").contains("private address"));
        assert!(text_of(&ScanTool, "scan network 10.0.0.0/8").contains("24 to 32"));
        assert!(text_of(&ScanTool, "scan ports 192.168.1.0/24").contains("scan network"));
        for step in ["scan ports", "scan network", "scan ports 10.0.0.1 10.0.0.2"] {
            assert!(text_of(&ScanTool, step).starts_with("Usage:"), "{step}");
        }
        // A bare "scan …" is a local text search for the model.
        for step in [
            "scan src for TODO",
            "scan",
            "scanner settings",
            "scan portsmouth",
        ] {
            assert!(!ScanTool.claims(step), "{step}");
        }
    }

    #[test]
    fn test_whois() {
        let p = proposal_of(&WhoisTool, "whois example.com");
        assert_eq!(p.command, "whois example.com");
        assert!(check(&p.command, &p.slots, None).is_ok());
        assert!(text_of(&WhoisTool, "whois -h evil.example").contains("not a domain"));
        assert!(text_of(&WhoisTool, "whois not_a_domain").contains("not a domain"));
        assert!(text_of(&WhoisTool, "whois").starts_with("Usage:"));
        assert!(!WhoisTool.claims("whoami"));
    }

    #[test]
    fn test_shodan() {
        let p = proposal_of(&ShodanTool, "shodan 1.1.1.1");
        assert_eq!(
            p.command,
            format!(
                "lightpanda {} https://internetdb.shodan.io/1.1.1.1",
                WEB_FLAGS.join(" ")
            )
        );
        assert!(p.why.contains("passive"));
        assert!(check(&p.command, &p.slots, None).is_ok());
        assert!(text_of(&ShodanTool, "shodan 192.168.1.10").contains("scan ports"));
        assert!(text_of(&ShodanTool, "shodan 127.0.0.1").contains("private or local"));
        assert!(text_of(&ShodanTool, "shodan 224.0.0.1").contains("special address"));
        assert!(text_of(&ShodanTool, "shodan example.com").contains("dns example.com"));
        assert!(text_of(&ShodanTool, "shodan").starts_with("Usage:"));
        assert!(!ShodanTool.claims("shodanish thing"));
    }

    #[test]
    fn test_link_tools_print_links_only() {
        let text = text_of(&LinkTool::map(), "map Dhaka");
        assert!(
            text.starts_with("https://www.openstreetmap.org/search?query=Dhaka\n"),
            "{text}"
        );
        assert!(text.contains("Not opened"));
        let text = text_of(&LinkTool::dork(), "dork site:example.com filetype:pdf");
        assert!(
            text.starts_with(
                "https://www.google.com/search?q=site%3Aexample%2Ecom+filetype%3Apdf\n"
            ),
            "{text}"
        );
        assert!(text_of(&LinkTool::map(), "map").starts_with("Usage:"));
        assert!(!LinkTool::map().claims("mapping my drive"));
    }

    /// Every sentence the dataset can produce (phrasings, test and dev sentences) must stay with
    /// the model: no built-in tool with a prefix may claim it.
    #[test]
    fn test_prefix_tools_leave_catalog_sentences_alone() {
        use dataset::catalog::{INTENTS, POOLS};
        use dataset::grammar::expand;

        use crate::shortcuts::{ListShortcutsTool, ShortcutStore, TeachTool};
        let store = std::rc::Rc::new(std::cell::RefCell::new(ShortcutStore::load(None, false).0));
        let tools: Vec<Box<dyn Tool>> = vec![
            Box::new(TeachTool {
                store: store.clone(),
                home: None,
            }),
            Box::new(ListShortcutsTool { store }),
            Box::new(ShodanTool),
            Box::new(ScanTool),
            Box::new(WhoisTool),
            Box::new(LinkTool::map()),
            Box::new(LinkTool::dork()),
            Box::new(WebTool),
        ];
        // Fill every {slot} with a value from its pool.
        let fill = |sentence: &str| {
            let mut out = sentence.to_string();
            for pool in POOLS {
                out = out.replace(&format!("{{{}}}", pool.name), pool.train[0]);
            }
            out
        };
        let mut checked = 0;
        for intent in INTENTS {
            let mut sentences: Vec<String> = Vec::new();
            for line in intent.phrasings {
                let body = line
                    .strip_prefix("do: ")
                    .or_else(|| line.strip_prefix("ask: "))
                    .unwrap_or(line);
                sentences.extend(expand(body).unwrap());
            }
            sentences.extend(intent.tests.iter().chain(intent.dev).map(|s| s.to_string()));
            for sentence in sentences {
                let sentence = fill(&sentence);
                for tool in &tools {
                    assert!(
                        !tool.claims(&sentence),
                        "{} claims the {} sentence \"{sentence}\"",
                        tool.name(),
                        intent.name
                    );
                }
                checked += 1;
            }
        }
        assert!(checked > 3000, "only {checked} sentences checked");
    }

    #[test]
    fn test_web_usage() {
        for step in ["web", "web open", "search the web for", "web open a b"] {
            assert!(said(step).starts_with("Usage:"), "{step}");
        }
    }

    #[test]
    fn test_quit_and_help() {
        assert_eq!(QuitTool.decide("quit", &Memory::default()), Decision::Quit);
        let help = HelpTool {
            text: "tools…".into(),
        };
        assert_eq!(
            help.decide("help", &Memory::default()),
            Decision::Say("tools…".into())
        );
    }
}
