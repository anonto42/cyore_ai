// The second brain: Qwen3.5-0.8B, an open pretrained model (Apache-2.0), run by llama.cpp's
// `llama-server` as a child process (add-pretrained-brain). The router (brain.rs) reads every
// request first; Qwen gets what the router is not sure of.
//
//   examples.rs  finds the catalog examples nearest to a request, and writes the grammar that
//                lets the model produce only those command forms
//   server.rs    starts the engine when first needed, and stops it when idle and at exit
//   http.rs      the few lines of HTTP needed to talk to it, over a private Unix socket
//   install.rs   `cyore model install|status|remove`
//   sha256.rs    checks downloads
//
// Why examples and a grammar instead of training: the model already knows English, but not which
// commands Cyore allows. Shown eight similar requests with their commands, it only has to choose
// one and copy the names. The grammar makes any other output impossible, so a wrong answer is
// still a known, checkable command form.
//
// The model proposes; safety.rs decides and the user answers `y`, as before.

pub mod examples;
pub mod http;
pub mod install;
pub mod server;
pub mod sha256;

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::brain::{Prediction, Turn, UNKNOWN};
use crate::tools::{Answer, WORDS_SURENESS};
use examples::Index;
use server::Server;

/// Examples shown with each request. Eight held the right command for 99.2% of a development
/// sample; more only makes the prompt slower to read.
const SHOWN: usize = 8;

/// The least sureness at which Qwen's command is proposed. On the development set 95% of its
/// commands at 0.5 or more were right; without a limit 87%, with commands for half of the
/// requests Cyore must refuse.
const COMMAND_SURENESS: f32 = 0.5;

const COMMAND_PROMPT: &str = "You turn a request into one terminal command. Use the form of the example that means the same, and copy names from the request. If no example fits, reply: unknown. Reply with the command only.";

const WORDS_PROMPT: &str = "You are Cyore, a terminal assistant. Answer the question in at most three short plain sentences. You cannot run, change or delete anything yourself, so never say that you did. If you do not know, say so.";

/// The least sureness for saying the last answer in other words. Lower than `WORDS_SURENESS`: the
/// facts are in the prompt and on the screen (five tried: 0.43–0.78, all true to the answer).
const REWORD_SURENESS: f32 = 0.4;

/// Under every answer in words.
const SMALL_MODEL: &str = "\n(Written by a small language model: it can be wrong.)";

/// Said for a request that is neither a command Cyore has nor a question.
pub const NOT_A_COMMAND: &str = "That is not something I do as a command: I don't delete or format things, install software or control the computer for you. Ask in other words, or type `help` to see what I can do.";

/// Said when the model is not on this computer.
pub const NOT_INSTALLED: &str = "the language model (Qwen) is not installed: cyore model install";

pub struct Qwen {
    server: Server,
    /// The learned tools file, whose forms become examples too.
    skills: Option<PathBuf>,
    /// The examples and the learned tools they were made with. Made on first use (a typed
    /// command should not wait for it), and again when a tool was learned since.
    index: RefCell<Option<(String, Rc<Index>)>>,
}

impl Qwen {
    pub fn new(server: Server, skills: Option<PathBuf>) -> Self {
        Qwen {
            server,
            skills,
            index: RefCell::new(None),
        }
    }

    pub fn installed(&self) -> bool {
        self.server.installed()
    }

    /// The answer to a request the router was not sure of. `guesses` are the router's likeliest
    /// intents: their examples are shown too.
    pub fn answer(&self, text: &str, guesses: &[&str]) -> Answer {
        let shown = self.index().nearest(text, SHOWN, guesses);
        let p = self.command(text, &shown);
        // `confidence` 0 is a failure: the caller decides what to do with it.
        if p.intent != UNKNOWN || p.confidence == 0.0 {
            return Answer::Command(p);
        }
        if !is_question(text) {
            return Answer::Words(NOT_A_COMMAND.to_string());
        }
        match self.words(text, &[]) {
            Some(words) => Answer::Words(words),
            None => Answer::Command(none(
                UNKNOWN,
                p.confidence,
                "I don't know that well enough to answer in words; try `research <topic>`".into(),
            )),
        }
    }

    fn index(&self) -> Rc<Index> {
        let skills = self
            .skills
            .as_ref()
            .and_then(|f| std::fs::read_to_string(f).ok())
            .unwrap_or_default();
        let mut kept = self.index.borrow_mut();
        match &*kept {
            Some((with, index)) if *with == skills => index.clone(),
            _ => {
                let index = Rc::new(Index::new(&skills));
                *kept = Some((skills, index.clone()));
                index
            }
        }
    }

    /// Ask for a command, choosing among `shown` only.
    fn command(&self, text: &str, shown: &[usize]) -> Prediction {
        let index = self.index();
        let mut messages = vec![json!({"role": "system", "content": COMMAND_PROMPT})];
        // The nearest example last, next to the request.
        for &i in shown.iter().rev() {
            let (request, command) = index.example(i);
            messages.push(json!({"role": "user", "content": request}));
            messages.push(json!({"role": "assistant", "content": command}));
        }
        messages.push(json!({"role": "user", "content": text}));
        let body = json!({
            "messages": messages,
            "temperature": 0,
            "max_tokens": 96,
            "logprobs": true,
            "grammar": index.grammar(text, shown),
            "chat_template_kwargs": {"enable_thinking": false},
        });
        let reply = match self.server.chat(&body) {
            Ok(reply) => reply,
            Err(reason) => return none(UNKNOWN, 0.0, reason),
        };
        let choice = &reply["choices"][0];
        let written = choice["message"]["content"].as_str().unwrap_or("").trim();
        let confidence = sureness(&choice["logprobs"]["content"]);
        if written.is_empty() || choice["finish_reason"] != "stop" {
            return none(UNKNOWN, 0.0, "the model gave no usable answer".to_string());
        }
        if written == UNKNOWN {
            return none(UNKNOWN, confidence, "this request is not supported".into());
        }
        // Which intent it wrote, and with which values. Matching the template again also means
        // that only a known form gets past this line, whatever the engine did.
        let Some((intent, slots)) = index.read(written, shown) else {
            return none(UNKNOWN, 0.0, "the model gave no usable answer".to_string());
        };
        let sure = confidence >= COMMAND_SURENESS;
        Prediction {
            top: vec![(intent.clone(), confidence)],
            intent,
            confidence,
            slots,
            command: sure.then(|| written.to_string()),
            reason: (!sure).then(|| format!("not sure enough (confidence {confidence:.2})")),
        }
    }

    /// An answer in words, shown as it is written. None when the model is unsure of it, was
    /// stopped before writing anything, or failed.
    /// `turns` are the earlier exchanges it may refer to.
    pub fn words(&self, text: &str, turns: &[Turn]) -> Option<String> {
        if !self.installed() {
            return None;
        }
        let mut messages = vec![json!({"role": "system", "content": WORDS_PROMPT})];
        for t in turns {
            let reply = match t.command() {
                Some(command) => format!("I proposed the command: {command}"),
                // The start of a long answer says what it was about; all of it would fill the
                // context.
                None => t.reply.replace(SMALL_MODEL, "").chars().take(700).collect(),
            };
            messages.push(json!({"role": "user", "content": t.request}));
            messages.push(json!({"role": "assistant", "content": reply}));
        }
        messages.push(json!({"role": "user", "content": text}));
        let body = json!({
            "messages": messages,
            "temperature": 0,
            "max_tokens": 160,
            // One paragraph: after it, the model tends to write the same one again.
            "stop": ["\n\n"],
            "logprobs": true,
            "stream": true,
            "chat_template_kwargs": {"enable_thinking": false},
        });
        let mut said = String::new();
        let mut tokens: Vec<Value> = Vec::new();
        self.server
            .chat_streaming(&body, &mut |event| {
                let choice = &event["choices"][0];
                if let Some(more) = choice["delta"]["content"].as_str() {
                    said.push_str(more);
                }
                if let Some(more) = choice["logprobs"]["content"].as_array() {
                    tokens.extend(more.iter().cloned());
                }
                crate::live::emit(said.trim())
            })
            .ok()?;
        let said = said.trim();
        let least = if turns.is_empty() {
            WORDS_SURENESS
        } else {
            REWORD_SURENESS
        };
        (!said.is_empty() && sureness(&Value::Array(tokens)) >= least)
            .then(|| format!("{said}{SMALL_MODEL}"))
    }
}

/// No command, and why.
fn none(intent: &str, confidence: f32, reason: String) -> Prediction {
    Prediction {
        intent: intent.to_string(),
        confidence,
        top: vec![(intent.to_string(), confidence)],
        slots: Default::default(),
        command: None,
        reason: Some(reason),
    }
}

/// The geometric mean of the probabilities the model gave its own tokens. They are the
/// probabilities *before* the grammar, so forcing an answer the model did not mean scores low.
fn sureness(tokens: &Value) -> f32 {
    let logs: Vec<f64> = tokens
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|t| t["logprob"].as_f64())
        .collect();
    if logs.is_empty() {
        return 0.0;
    }
    (logs.iter().sum::<f64>() / logs.len() as f64).exp() as f32
}

/// Is this a question, rather than something to do? Only questions are answered in words: asked
/// to "delete error.log", a model that small may well say that it did.
pub fn is_question(text: &str) -> bool {
    const ASKS: &[&str] = &[
        "what", "whats", "what's", "why", "how", "who", "when", "where", "which", "is", "are",
        "does", "do", "explain", "describe", "tell",
    ];
    let lower = text.trim().to_ascii_lowercase();
    let first = lower.split_whitespace().next().unwrap_or("");
    ASKS.contains(&first)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sureness_is_the_geometric_mean() {
        let half = 0.5f64.ln();
        let tokens = json!([{"logprob": half}, {"logprob": half}]);
        assert!((sureness(&tokens) - 0.5).abs() < 1e-6);
        assert_eq!(sureness(&json!([])), 0.0);
        assert_eq!(sureness(&Value::Null), 0.0);
    }

    #[test]
    fn test_only_questions_get_words() {
        assert!(is_question("what is grep?"));
        assert!(is_question("How do pipes work"));
        assert!(!is_question("delete error.log"));
        assert!(!is_question("empty the trash"));
    }
}
