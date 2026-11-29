// Decide: tools look at one step and decide what to do (design.md, decision 7).
//
// Built-in tools claim exact words ("history", "again", …) before the model sees the step; the
// model is the last tool and claims everything else. A tool can only *propose* a command; the
// agent alone checks, shows, confirms and runs it, so no tool can bypass the safety layer.
// Adding a capability = one new `Tool` implementation.

use std::collections::BTreeMap;

use intent::predict::{Prediction, Predictor};

use crate::memory::Memory;
use crate::safety::WEB_FLAGS;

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
fn is_word(step: &str, words: &[&str]) -> bool {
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
            .map(|(i, e)| format!("{:>3}. {}   ({})", i + 1, e.command, e.outcome))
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
fn after_prefix<'s>(step: &'s str, prefix: &str) -> Option<&'s str> {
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
        let p = self.interpreter.interpret(step);
        match (&p.command, p.reason.as_deref()) {
            (Some(command), _) => Decision::Propose(Proposal {
                command: command.clone(),
                slots: p.slots.clone(),
                why: format!("{}, confidence {:.2}", p.intent, p.confidence),
            }),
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
