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

use crate::embedded;
use crate::qwen::{NOT_A_COMMAND, Qwen, is_question};
use crate::tools::{Answer, Interpreter};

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
    fn words(&self, text: &str) -> Option<String>;
}

impl Fallback for Qwen {
    fn installed(&self) -> bool {
        Qwen::installed(self)
    }
    fn answer(&self, text: &str, guesses: &[&str]) -> Answer {
        Qwen::answer(self, text, guesses)
    }
    fn words(&self, text: &str) -> Option<String> {
        Qwen::words(self, text)
    }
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

    /// Whether the router's answer is a command it is sure of.
    fn answers(&self, p: &Prediction) -> bool {
        p.command.is_some() && p.intent != UNKNOWN && p.confidence >= self.threshold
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
            return Answer::Command(p);
        }
        let guesses: Vec<&str> = p.top.iter().map(|(intent, _)| intent.as_str()).collect();
        match self.fallback.answer(text, &guesses) {
            // Confidence 0: the engine failed. The router's own answer is better than none.
            Answer::Command(q) if q.command.is_none() && q.confidence == 0.0 => Answer::Command(p),
            answer => answer,
        }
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
