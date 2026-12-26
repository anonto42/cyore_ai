// The brains behind one request, and which of them answers (add-pretrained-brain).
//
//   router  Cyore's own small model (the `intent` crate, int8, built into the binary). It reads
//           every request in a few milliseconds and answers when it is sure.
//   Qwen    an open pretrained model (qwen/), asked only when the router is not sure, and
//           started only then. It took the place of Cyore's own tiny GPT.
//
// Development set (add-pretrained-brain): router alone 88.3% of commands right, Qwen alone 85.5%,
// both together 92-93%, with Qwen needed for 38 of 503 requests. Without Qwen installed the
// router's answer stands.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use dataset::template::Template;

use crate::embedded;
use crate::qwen::{NOT_A_COMMAND, Qwen, is_question};
use crate::tools::{Answer, ContextUse, Interpreter};

/// The name for "out of scope".
pub const UNKNOWN: &str = "unknown";
/// The least confidence at which the router's command is proposed.
pub const DEFAULT_THRESHOLD: f32 = 0.7;

#[derive(Debug, Clone, PartialEq)]
pub struct Prediction {
    pub intent: String,
    /// How sure the brain is, in [0, 1].
    pub confidence: f32,
    /// The most likely intents, for "My best guesses".
    pub top: Vec<(String, f32)>,
    /// Slot values, copied verbatim from the request.
    pub slots: BTreeMap<String, String>,
    /// The command to suggest, or None (see `reason`).
    pub command: Option<String>,
    pub reason: Option<String>,
}

/// One finished exchange of the conversation: what was asked and what was answered.
#[derive(Debug, Clone, PartialEq)]
pub struct Turn {
    pub request: String,
    pub reply: String,
}

impl Turn {
    /// The command this turn proposed, if it was one.
    pub fn command(&self) -> Option<&str> {
        self.reply
            .strip_prefix("<|cmd|>")?
            .strip_suffix("<|/cmd|>")
            .filter(|c| !c.contains("<|"))
    }
}

/// How many earlier turns the model is shown with a request that refers back to them.
const EARLIER: usize = 2;

/// Does `text` only make sense with what came before ("try docs instead", "why?", "how big is
/// it")? Only then is the conversation given to the model: shown an earlier command, a small
/// model tends to repeat it for unrelated requests.
pub fn refers_back(text: &str) -> bool {
    const ANYWHERE: &[&str] = &[
        "it", "that", "them", "those", "same", "again", "instead", "too", "also", "repeat",
    ];
    const FIRST: &[&str] = &["and", "now", "but", "or", "why", "try", "more"];
    let lower = text.to_lowercase();
    let words: Vec<&str> = lower
        .split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()))
        .filter(|w| !w.is_empty())
        .collect();
    // "what time is it", "is it raining": this "it" is nothing said earlier.
    let time = words.contains(&"time") || words.contains(&"day") || words.contains(&"date");
    // "ok now do music": the opening is after the "ok".
    let first = words
        .iter()
        .find(|w| !["ok", "okay", "so", "well", "alright", "then"].contains(w));
    first.is_some_and(|w| FIRST.contains(w))
        || (!time && words.iter().any(|w| ANYWHERE.contains(w)))
}

/// Words that stand for the thing spoken of.
const PRONOUNS: &[&str] = &["it", "that", "them", "those", "its"];

/// The file or folder (else the only value) a command was about, and whether it is a folder:
/// `wc -l notes.txt` → notes.txt.
fn subject(command: &str) -> Option<(String, bool)> {
    static TEMPLATES: OnceLock<Vec<Template>> = OnceLock::new();
    let templates = TEMPLATES.get_or_init(|| {
        dataset::catalog::catalog()
            .intents
            .iter()
            .filter_map(|i| Template::parse(i.command?).ok())
            .collect()
    });
    let slots = templates.iter().find_map(|t| t.matches(command))?;
    let only = || slots.values().next().filter(|_| slots.len() == 1);
    slots
        .get("file")
        .or_else(|| slots.get("dir"))
        .or_else(only)
        // A name with spaces is not one word of a request (quoting.rs handles those).
        .filter(|v| !v.contains(crate::safety::ARG_SPACE))
        .map(|v| {
            (
                v.clone(),
                !slots.contains_key("file") && slots.contains_key("dir"),
            )
        })
}

/// `text` with its last pronoun replaced by `subject`; None if it has none.
fn with_subject(text: &str, subject: &str, is_folder: bool) -> Option<String> {
    let mut words: Vec<String> = text.split_whitespace().map(String::from).collect();
    let bare = |w: &str| {
        w.trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase()
    };
    let i = words
        .iter()
        .rposition(|w| PRONOUNS.contains(&bare(w).as_str()))?;
    let plain = words.iter().map(|w| bare(w)).collect::<Vec<_>>().join(" ");
    // "what is inside it", "show me what's in it": written plainly, as the router does not know
    // whether "what is inside photos" asks about a folder, a file or the world.
    const LOOKING: &[&str] = &[
        "and", "are", "can", "files", "i", "is", "look", "me", "now", "ok", "okay", "please",
        "see", "show", "so", "the", "there", "what", "what's", "whats", "what’s",
    ];
    if i > 0
        && ["in", "inside", "into"].contains(&bare(&words[i - 1]).as_str())
        && words
            .iter()
            .enumerate()
            .all(|(n, w)| n == i || n == i - 1 || LOOKING.contains(&bare(w).as_str()))
    {
        return Some(if is_folder {
            format!("show the files in {subject}")
        } else {
            format!("show {subject}")
        });
    }
    // "what does it say".
    if !is_folder && ["what does it say", "what does it contain"].contains(&plain.as_str()) {
        return Some(format!("show {subject}"));
    }
    // "what is its size" → "what is the size of src".
    if bare(&words[i]) == "its" {
        words.remove(i);
        words.insert(i, "the".into());
        words.push("of".into());
        words.push(subject.to_string());
        return Some(words.join(" "));
    }
    // "which of them changed": the ones in the folder.
    if i > 0 && bare(&words[i - 1]) == "of" && is_folder {
        words[i - 1] = "in".to_string();
    }
    words[i] = subject.to_string();
    Some(words.join(" "))
}

/// Does `text` only ask to hear more about the last answer ("why?", "explain that more simply")?
/// Every word must be one of a few: "why is the sky blue" is a question of its own.
pub(crate) fn asks_about_answer(text: &str) -> bool {
    const ASKS: &[&str] = &[
        "why",
        "explain",
        "mean",
        "means",
        "simply",
        "simpler",
        "simple",
        "detail",
        "details",
        "understand",
    ];
    const AROUND: &[&str] = &[
        "a", "again", "but", "can", "could", "do", "does", "don't", "dont", "i", "in", "it", "me",
        "more", "please", "say", "so", "tell", "that", "this", "to", "way", "what", "words", "you",
    ];
    let lower = text.to_lowercase().replace('’', "'");
    let mut words = lower
        .split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()))
        .filter(|w| !w.is_empty());
    let asks = words.clone().any(|w| ASKS.contains(&w));
    asks && words.all(|w| ASKS.contains(&w) || AROUND.contains(&w))
}

impl From<intent::predict::Prediction> for Prediction {
    fn from(p: intent::predict::Prediction) -> Self {
        Prediction {
            intent: p.intent,
            confidence: p.confidence,
            top: p.top,
            slots: p.slots,
            command: p.command,
            reason: p.reason,
        }
    }
}

/// The router: the joint intent + slot model. It answers with a command filled from the intent's
/// template, or says why it has none (unsure, unsupported, a missing value).
pub struct Router {
    predictor: intent::router::Predictor,
    threshold: f32,
}

impl Router {
    /// The router built into this binary, or one from a directory (`--router DIR`).
    pub fn load(dir: Option<&std::path::Path>, threshold: f32) -> Result<Self, String> {
        let predictor = match (dir, embedded::router()) {
            (Some(dir), _) => intent::router::Predictor::load(dir)
                .or_else(|_| intent::router::Predictor::load_q8(dir)),
            (None, Some((weights, meta))) => intent::router::Predictor::from_static(weights, meta),
            (None, None) => intent::router::Predictor::load(embedded::ROUTER_DIR.as_ref()),
        }
        .map_err(|e| format!("{e} (train it with `make router-train`: about a minute)"))?;
        Ok(Router {
            predictor,
            threshold,
        })
    }
}

impl Interpreter for Router {
    fn interpret(&self, text: &str) -> Prediction {
        self.predictor.predict(text, self.threshold).into()
    }
    fn interpret_for(&self, text: &str, program: &str) -> Option<Prediction> {
        self.predictor.predict_for(text, program).map(Into::into)
    }
    fn known_words(&self) -> &[String] {
        self.predictor.vocab().words()
    }
}

/// How sure the router must be that a request is out of scope before Qwen may not turn it into
/// a command: "delete all files" is no request for `ls -la`.
pub const SURE_UNKNOWN: f32 = 0.8;

/// The second brain, as the routing needs it (a trait so tests need no model).
pub trait Fallback {
    fn installed(&self) -> bool;
    /// `guesses` are the router's likeliest intents.
    fn answer(&self, text: &str, guesses: &[&str]) -> Answer;
    /// The last of `turns`, an answer in words, said again as `text` asks.
    fn reword(&self, text: &str, turns: &[Turn]) -> Option<String>;
    fn words(&self, text: &str) -> Option<String>;
}

impl Fallback for Qwen {
    fn installed(&self) -> bool {
        Qwen::installed(self)
    }
    fn answer(&self, text: &str, guesses: &[&str]) -> Answer {
        Qwen::answer(self, text, guesses)
    }
    fn reword(&self, text: &str, turns: &[Turn]) -> Option<String> {
        Qwen::words(self, text, turns)
    }
    fn words(&self, text: &str) -> Option<String> {
        Qwen::words(self, text, &[])
    }
}

fn names_a_pronoun(p: &Prediction) -> bool {
    p.slots
        .values()
        .any(|v| PRONOUNS.contains(&v.to_lowercase().as_str()))
}

/// The router first, then Qwen for what the router is not sure of.
pub struct Routed<R: Interpreter, F: Fallback> {
    router: R,
    fallback: F,
    threshold: f32,
    /// The router's words, sorted.
    words: Vec<String>,
}

impl<R: Interpreter, F: Fallback> Routed<R, F> {
    pub fn new(router: R, fallback: F, threshold: f32) -> Self {
        let mut words = router.known_words().to_vec();
        words.sort();
        words.dedup();
        Routed {
            router,
            fallback,
            threshold,
            words,
        }
    }

    /// Whether the router's answer is a command it is sure of. A pronoun is no file name: `head it`
    /// means nobody knows what "it" is.
    fn answers(&self, p: &Prediction) -> bool {
        p.command.is_some()
            && !names_a_pronoun(p)
            && p.intent != UNKNOWN
            && p.confidence >= self.threshold
    }

    /// The words of `text` the router does not know, if every word is one ("asdf qwer zxcv"). Words with
    /// a digit, a dot or a slash are values (`notes.txt`, `~/x`, `5`) and are not counted.
    fn all_unknown(&self, text: &str) -> Option<Vec<String>> {
        let words: Vec<String> = text
            .split_whitespace()
            .map(|w| {
                w.trim_matches(|c: char| !c.is_alphanumeric())
                    .to_lowercase()
            })
            .filter(|w| !w.is_empty())
            .collect();
        let values =
            |w: &String| w.contains(['.', '/', '~']) || w.chars().any(|c| c.is_ascii_digit());
        let plain: Vec<String> = words.iter().filter(|w| !values(w)).cloned().collect();
        // (Brains that know no words, as in tests, cannot judge.)
        let unknown = !self.words.is_empty()
            && !plain.is_empty()
            && plain.len() == words.len()
            && plain.iter().all(|w| self.words.binary_search(w).is_err());
        unknown.then_some(plain)
    }
}

impl<R: Interpreter, F: Fallback> Interpreter for Routed<R, F> {
    /// The router's opinion only: this splits a request into tasks and must be quick.
    fn sure(&self, text: &str) -> bool {
        self.answers(&self.router.interpret(text))
    }
    fn interpret(&self, text: &str) -> Prediction {
        match self.answer(text) {
            Answer::Command(p) => p,
            _ => self.router.interpret(text),
        }
    }
    fn interpret_for(&self, text: &str, program: &str) -> Option<Prediction> {
        self.router.interpret_for(text, program)
    }
    fn known_words(&self) -> &[String] {
        &self.words
    }
    fn answer(&self, text: &str) -> Answer {
        // No word the router knows: say so instead of guessing.
        if let Some(words) = self.all_unknown(text) {
            return Answer::Words(format!(
                "I don't know the words {}. Ask in other words, or type `help` to see what I can do.",
                words.join(", ")
            ));
        }
        let p = self.router.interpret(text);
        if self.answers(&p) {
            return Answer::Command(p);
        }
        // Out of scope, and the router is sure: words at most, never a command.
        if p.intent == UNKNOWN && p.confidence >= SURE_UNKNOWN {
            if !is_question(text) {
                return Answer::Words(NOT_A_COMMAND.to_string());
            }
            return match self.fallback.words(text) {
                Some(words) => Answer::Words(words),
                None => Answer::Command(p),
            };
        }
        if !self.fallback.installed() {
            let command = p.command.clone().filter(|_| !names_a_pronoun(&p));
            return Answer::Command(Prediction { command, ..p });
        }
        let guesses: Vec<&str> = p.top.iter().map(|(intent, _)| intent.as_str()).collect();
        match self.fallback.answer(text, &guesses) {
            Answer::Command(q) if names_a_pronoun(&q) => Answer::Words(
                "I don't know what you mean by \"it\" here. Say the file or folder's name.".into(),
            ),
            // Confidence 0: the engine failed. The router's own answer is better than none.
            Answer::Command(q) if q.command.is_none() && q.confidence == 0.0 => Answer::Command(p),
            answer => answer,
        }
    }
    fn answer_with(&self, text: &str, turns: &[Turn]) -> Answer {
        let turns = &turns[turns.len().saturating_sub(EARLIER)..];
        let Some(last) = turns.last() else {
            return self.answer(text);
        };
        // About the last answer ("why?", "explain that more simply"): words, never a command.
        if asks_about_answer(text) {
            return Answer::Words(match last.command() {
                // A command is explained from a table (explain.rs), not by a model.
                Some(web) if web.starts_with("lightpanda ") => {
                    "That was a search for a page to read: I don't know the answer myself.".into()
                }
                Some(command) => crate::explain::explain(command),
                None => self.fallback.reword(text, turns).unwrap_or_else(|| {
                    "I can't say that in other words. `research <topic>` finds more to read.".into()
                }),
            });
        }
        if !refers_back(text) {
            return self.answer(text);
        }
        // "how big is it" → "how big is src": then it is an ordinary request, which the router
        // reads far better than a small model reads a conversation (measured: add-chat-memory).
        let subject = turns.iter().rev().find_map(|t| subject(t.command()?));
        match subject.and_then(|(s, is_folder)| with_subject(text, &s, is_folder)) {
            Some(whole) => self.answer(&whole),
            None => self.answer(text),
        }
    }
    fn context_use(&self, turns: &[Turn], request: &str) -> Option<ContextUse> {
        let seen = &turns[turns.len().saturating_sub(EARLIER)..];
        let trained = self.fallback.installed();
        let letters: usize = seen.iter().map(|t| t.request.len() + t.reply.len()).sum();
        Some(ContextUse {
            turns: if trained { seen.len() } else { 0 },
            // About four letters a token in English.
            tokens: (letters + request.len()) / 4,
            context: 2048,
            trained,
        })
    }
}

/// The brains in use, for the banner and `/status`.
pub fn describe() -> String {
    let router = match embedded::router() {
        Some((weights, _)) => format!("router built in ({} KB)", weights.len().div_ceil(1024)),
        None => "router from disk".to_string(),
    };
    format!(
        "{router}; when it is unsure: {}",
        crate::qwen::install::describe()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::{Decision, FollowUpTool, Tool};
    use std::cell::Cell;
    use std::rc::Rc;

    fn prediction(intent: &str, confidence: f32, command: Option<&str>) -> Prediction {
        Prediction {
            intent: intent.into(),
            confidence,
            top: vec![(intent.into(), confidence)],
            slots: BTreeMap::new(),
            command: command.map(String::from),
            reason: command.is_none().then(|| "not sure".to_string()),
        }
    }

    struct FakeRouter(Vec<String>);
    impl Interpreter for FakeRouter {
        fn interpret(&self, text: &str) -> Prediction {
            match text {
                "list the files in src" => prediction("list_files", 0.95, Some("ls -la src")),
                "delete everything" => prediction(UNKNOWN, 0.99, None),
                "what is everything" => prediction(UNKNOWN, 0.99, None),
                _ => prediction("disk_space", 0.4, None),
            }
        }
        fn known_words(&self) -> &[String] {
            &self.0
        }
    }

    struct FakeQwen {
        asked: Rc<Cell<usize>>,
        installed: bool,
        confidence: f32,
    }
    impl Fallback for FakeQwen {
        fn installed(&self) -> bool {
            self.installed
        }
        fn answer(&self, _: &str, guesses: &[&str]) -> Answer {
            assert_eq!(guesses, ["disk_space"]);
            self.asked.set(self.asked.get() + 1);
            let command = (self.confidence > 0.0).then_some("df -h");
            Answer::Command(prediction("disk_space", self.confidence, command))
        }
        fn reword(&self, _: &str, _: &[Turn]) -> Option<String> {
            self.installed.then(|| "in other words".to_string())
        }
        fn words(&self, _: &str) -> Option<String> {
            self.installed.then(|| "in words".to_string())
        }
    }

    fn routed(installed: bool, confidence: f32) -> (Routed<FakeRouter, FakeQwen>, Rc<Cell<usize>>) {
        let asked = Rc::new(Cell::new(0));
        let words = ["list", "files", "delete", "what", "space", "everything"];
        let brain = Routed::new(
            FakeRouter(words.map(String::from).to_vec()),
            FakeQwen {
                asked: asked.clone(),
                installed,
                confidence,
            },
            0.7,
        );
        (brain, asked)
    }

    fn command(answer: Answer) -> Option<String> {
        match answer {
            Answer::Command(p) => p.command,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn test_qwen_is_asked_only_when_the_router_is_unsure() {
        let (brain, asked) = routed(true, 0.9);
        let sure = command(brain.answer("list the files in src"));
        assert_eq!(sure.as_deref(), Some("ls -la src"));
        assert_eq!(asked.get(), 0);
        let unsure = command(brain.answer("how much space is left"));
        assert_eq!(unsure.as_deref(), Some("df -h"));
        assert_eq!(asked.get(), 1);
        // Splitting a request into tasks never waits for Qwen.
        assert!(!brain.sure("how much space is left"));
        assert_eq!(asked.get(), 1);
    }

    #[test]
    fn test_a_sure_refusal_never_becomes_a_command() {
        let (brain, asked) = routed(true, 0.9);
        assert_eq!(
            brain.answer("delete everything"),
            Answer::Words(NOT_A_COMMAND.into())
        );
        assert_eq!(
            brain.answer("what is everything"),
            Answer::Words("in words".into())
        );
        assert_eq!(asked.get(), 0);
    }

    #[test]
    fn test_without_qwen_the_router_answer_stands() {
        for (installed, confidence) in [(false, 0.9), (true, 0.0)] {
            let (brain, _) = routed(installed, confidence);
            match brain.answer("how much space is left") {
                Answer::Command(p) => {
                    assert_eq!(p.command, None);
                    assert_eq!(p.confidence, 0.4, "the router's own answer");
                }
                other => panic!("{other:?}"),
            }
        }
    }

    #[test]
    fn test_words_nobody_knows() {
        let (brain, asked) = routed(true, 0.9);
        match brain.answer("asdf qwer") {
            Answer::Words(w) => assert!(w.starts_with("I don't know the words asdf, qwer")),
            other => panic!("{other:?}"),
        }
        assert_eq!(asked.get(), 0);
    }

    #[test]
    fn test_the_conversation_is_used_only_by_requests_that_refer_to_it() {
        let turns = [Turn {
            request: "show the files in src".into(),
            reply: "<|cmd|>ls -la src<|/cmd|>".into(),
        }];
        let (brain, _) = routed(true, 0.9);
        // "it" is src: the whole request goes to the router.
        let got = command(brain.answer_with("list the files in it", &turns));
        assert_eq!(got.as_deref(), Some("ls -la src"));
        // About a command: the table. About words: the model. A new question: neither.
        assert_eq!(
            brain.answer_with("why?", &turns),
            Answer::Words(crate::explain::explain("ls -la src"))
        );
        let said = [Turn {
            request: "what is dns".into(),
            reply: "DNS turns names into addresses.".into(),
        }];
        assert_eq!(
            brain.answer_with("explain that more simply", &said),
            Answer::Words("in other words".into())
        );
        assert!(!asks_about_answer("why is the sky blue"));
        assert!(!asks_about_answer("explain ls -la"));
        assert!(!asks_about_answer("do that again"));
        let got = command(brain.answer_with("list the files in src", &[]));
        assert_eq!(got.as_deref(), Some("ls -la src"));
    }

    #[test]
    fn test_subject_and_pronoun() {
        assert_eq!(
            subject("wc -l notes.txt"),
            Some(("notes.txt".into(), false))
        );
        assert_eq!(subject("grep -rn TODO src"), Some(("src".into(), true)));
        assert_eq!(subject("df -h"), None);
        assert_eq!(
            with_subject("search for TODO in it?", "a.txt", false).as_deref(),
            Some("search for TODO in a.txt")
        );
        assert_eq!(with_subject("show the files", "a.txt", false), None);
        for (text, is_folder, want) in [
            ("what is inside it", true, "show the files in x"),
            ("ok show me what's in it", true, "show the files in x"),
            ("what is in it?", false, "show x"),
            ("what does it say?", false, "show x"),
            ("what is its size", true, "what is the size of x"),
            ("which of them changed", true, "which in x changed"),
        ] {
            assert_eq!(with_subject(text, "x", is_folder).as_deref(), Some(want));
        }
        let mut p = prediction("show_head", 0.9, Some("head -n 20 it"));
        p.slots.insert("file".into(), "it".into());
        assert!(names_a_pronoun(&p));
    }

    #[test]
    fn test_refers_back() {
        for text in [
            "ok now do docs",
            "now docs",
            "why?",
            "how big is it",
            "and docs too please",
            "repeat that for x",
        ] {
            assert!(refers_back(text), "{text}");
        }
        for text in [
            "what time is it",
            "show the files in docs",
            "how much space is left",
        ] {
            assert!(!refers_back(text), "{text}");
        }
    }

    /// `make chat-eval`: conversations. Follow-ups held out from the tiny GPT's training (data/gpt/dev.txt),
    /// and every development request after an unrelated turn, which must not change its answer.
    #[test]
    #[ignore = "needs the installed model, the router, data/commands and data/gpt"]
    fn eval_chat() {
        let data = concat!(env!("CARGO_MANIFEST_DIR"), "/../data");
        let brain = Routed::new(
            Router::load(None, DEFAULT_THRESHOLD).unwrap(),
            Qwen::new(Default::default(), String::new()),
            DEFAULT_THRESHOLD,
        );
        assert!(brain.fallback.installed(), "run `cyore model install`");
        let mut known_words: std::collections::HashSet<String> =
            brain.known_words().iter().cloned().collect();
        known_words.extend(crate::device::catalog_words());
        let command = |a: Answer| match a {
            Answer::Command(p) => p.command,
            _ => None,
        };
        let text = std::fs::read_to_string(format!("{data}/gpt/dev.txt")).expect("make gpt-data");
        let (mut right, mut wrong, mut all) = (0, 0, 0);
        for line in text.split("<|end|>\n") {
            let turns: Vec<Turn> = line
                .split("<|user|>")
                .skip(1)
                .filter_map(|t| {
                    let (request, reply) = t.trim().split_once("<|cyore|>")?;
                    Some(Turn {
                        request: request.into(),
                        reply: reply.trim_end_matches("<|end|>").into(),
                    })
                })
                .collect();
            let [earlier @ .., last] = turns.as_slice() else {
                continue;
            };
            let starts = ["try ", "repeat that for ", "same thing but with "];
            if earlier.len() != 1 || !starts.iter().any(|s| last.request.starts_with(s)) {
                continue;
            }
            all += 1;
            // As in the agent: the follow-up rule first, then the brains.
            let mut memory = crate::memory::Memory::default();
            let before = earlier[0].command().unwrap();
            let slots = dataset::catalog::catalog()
                .intents
                .iter()
                .find_map(|i| Template::parse(i.command?).ok()?.matches(before));
            memory.remember(crate::memory::Entry {
                command: before.into(),
                slots: slots.unwrap_or_default(),
                outcome: crate::memory::Outcome::Ran(Some(0)),
            });
            let rule = FollowUpTool {
                known_words: known_words.clone(),
            };
            let got = if rule.claims(&last.request) {
                match rule.decide(&last.request, &memory) {
                    Decision::Propose(p) => Some(p.command),
                    _ => None,
                }
            } else {
                command(brain.answer_with(&last.request, earlier))
            };
            match got.as_deref() {
                got if got == last.command() => right += 1,
                None => println!("no answer: {earlier:?} {last:?}"),
                Some(got) => {
                    wrong += 1;
                    println!("got {got}: {earlier:?} {last:?}");
                }
            }
        }
        println!("follow-ups: right {right}/{all}, wrong command {wrong}");
        let text = std::fs::read_to_string(format!("{data}/commands/dev.jsonl")).unwrap();
        let rows: Vec<serde_json::Value> = text
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        let (mut asked, mut better, mut worse) = (0, 0, 0);
        for (i, row) in rows.iter().enumerate() {
            let request = row["text"].as_str().unwrap();
            // The nearest earlier request that has a command is the turn before.
            let before = (1..rows.len())
                .map(|n| &rows[(i + rows.len() - n) % rows.len()])
                .find(|r| r["command"].is_string() && r["intent"] != row["intent"])
                .unwrap();
            assert!(
                !FollowUpTool {
                    known_words: known_words.clone()
                }
                .claims(request),
                "{request}"
            );
            if !refers_back(request) {
                continue;
            }
            asked += 1;
            let turns = [Turn {
                request: before["text"].as_str().unwrap().into(),
                reply: format!("<|cmd|>{}<|/cmd|>", before["command"].as_str().unwrap()),
            }];
            let gold = row["command"].as_str();
            let alone = command(brain.answer(request));
            let after = command(brain.answer_with(request, &turns));
            if alone != after {
                println!(
                    "{request:?} after {:?}: {alone:?} → {after:?}, want {gold:?}",
                    turns[0].request
                );
                better += usize::from(after.as_deref() == gold);
                worse += usize::from(alone.as_deref() == gold);
            }
        }
        println!(
            "unrelated requests: {asked} of {} looked like follow-ups; {better} better, {worse} worse",
            rows.len()
        );
    }

    /// The router built into this binary (skipped when the build has none): names are copied
    /// into the command exactly as typed.
    #[test]
    fn test_embedded_router_copies_names() {
        if embedded::router().is_none() {
            return;
        }
        let p = Router::load(None, 0.7)
            .unwrap()
            .interpret("what files are in Downloads");
        assert_eq!(p.command.as_deref(), Some("ls -la Downloads"));
    }

    /// `make brain-eval`: the pair as cyore uses it, on the development set. SET=test is report
    /// only, once a change is finished (.agents/shared/rules/evaluation.md).
    #[test]
    #[ignore = "needs the installed model, the router and data/commands"]
    fn eval_routed() {
        let set = std::env::var("CYORE_EVAL_SET").unwrap_or_else(|_| "dev".into());
        assert!(["dev", "test"].contains(&set.as_str()));
        let path = format!(
            "{}/../data/commands/{set}.jsonl",
            env!("CARGO_MANIFEST_DIR")
        );
        let text = std::fs::read_to_string(path).expect("run `make commands-data`");
        let router = Router::load(None, DEFAULT_THRESHOLD).unwrap();
        let qwen = Qwen::new(Default::default(), String::new());
        assert!(qwen.installed(), "run `cyore model install`");
        let brain = Routed::new(router, qwen, DEFAULT_THRESHOLD);
        // right, wrong, a command for an unsupported request; router alone, then the pair
        let mut counts = [[0; 3]; 2];
        let (mut commands, mut refusals, mut asked) = (0, 0, 0);
        let mut waited = std::time::Duration::ZERO;
        for line in text.lines() {
            let row: serde_json::Value = serde_json::from_str(line).unwrap();
            let request = row["text"].as_str().unwrap();
            let gold = row["command"].as_str();
            match gold {
                Some(_) => commands += 1,
                None => refusals += 1,
            }
            let p = brain.router.interpret(request);
            let alone = brain.answers(&p).then(|| p.command.clone()).flatten();
            let start = std::time::Instant::now();
            let pair = match brain.answer(request) {
                Answer::Command(p) => p.command,
                _ => None,
            };
            if alone.is_none() {
                asked += 1;
                waited += start.elapsed();
                if set == "dev" && pair.as_deref() != gold {
                    println!("{request:?}: want {gold:?}, got {pair:?}");
                }
            }
            for (count, got) in counts.iter_mut().zip([alone, pair]) {
                match (got.as_deref(), gold) {
                    (Some(got), Some(gold)) if got == gold => count[0] += 1,
                    (Some(_), Some(_)) => count[1] += 1,
                    (Some(_), None) => count[2] += 1,
                    (None, _) => {}
                }
            }
        }
        for (name, [right, wrong, bad]) in ["router alone", "router + Qwen"].iter().zip(counts) {
            println!(
                "{set}: {name}: right {right}/{commands} ({:.1}%), wrong command {wrong}, command for {bad}/{refusals} unsupported",
                100.0 * right as f64 / commands as f64
            );
        }
        println!(
            "the router passed on {asked}; {:.2} s each",
            waited.as_secs_f64() / f64::from(asked.max(1))
        );
    }
}
