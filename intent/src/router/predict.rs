// From one English request to an intent, slots and a command (design.md, decision 9).
//
// `decode` holds all the rules and works on plain probabilities, so it is tested without a
// model. `Predictor` runs the network and hands its probabilities to `decode`.

use super::ngrams::{MAX_NGRAMS, ngram_row};
use std::collections::BTreeMap;
use std::path::Path;

use burn::prelude::*;
use burn::tensor::activation::softmax;
use dataset::template::{SlotKind, Template};
use dataset::tokenize::tokenize;

use super::model::JointModel;
use super::store::{self, Meta};
use super::vocab::Labels;
use crate::predict::{Prediction, UNKNOWN};

/// Longer requests are cut to this many tokens.
pub const MAX_TOKENS: usize = 64;

/// The routing rule (add-router-brains, design.md §3): the router answers a request itself when
/// it made a command, i.e. a command intent (not `unknown`), confident enough, with every required
/// slot found. Otherwise the request goes to the GPT, when there is one. `p` may have been made
/// with any threshold: the confidence is checked here again.
pub fn router_answers(p: &Prediction, threshold: f32) -> bool {
    p.command.is_some() && p.intent != UNKNOWN && p.confidence >= threshold
}

fn argmax(values: &[f32]) -> usize {
    let mut best = 0;
    for (i, &v) in values.iter().enumerate() {
        if v > values[best] {
            best = i;
        }
    }
    best
}

/// Apply the prediction rules to the model's probabilities.
/// `templates[i]` is the command template of `labels.intents[i]` (None for `unknown`).
pub fn decode(
    tokens: Vec<String>,
    intent_probs: &[f32],
    tag_probs: &[Vec<f32>],
    labels: &Labels,
    templates: &[Option<Template>],
    threshold: f32,
) -> Prediction {
    let mut ranking: Vec<usize> = (0..intent_probs.len()).collect();
    ranking.sort_by(|&a, &b| intent_probs[b].total_cmp(&intent_probs[a]).then(a.cmp(&b)));
    let best = ranking[0];
    let intent = labels.intents[best].clone();
    let confidence = intent_probs[best];
    let top: Vec<(String, f32)> = ranking
        .iter()
        .take(3)
        .map(|&i| (labels.intents[i].clone(), intent_probs[i]))
        .collect();
    let tag_ids: Vec<usize> = tag_probs.iter().map(|p| argmax(p)).collect();
    let tags = tag_ids.iter().map(|&t| labels.tags[t].clone()).collect();

    // For each slot the intent's command has, take the token tagged B-<slot> with the
    // highest probability for that tag. Tags for other slots are ignored.
    let template = templates[best].as_ref();
    let mut slots = BTreeMap::new();
    let mut missing = Vec::new();
    for (name, kind) in template.map(|t| t.slots()).unwrap_or_default() {
        let found = labels.tag_id(&format!("B-{name}")).and_then(|tag| {
            (0..tokens.len())
                .filter(|&t| tag_ids[t] == tag)
                .max_by(|&a, &b| {
                    tag_probs[a][tag]
                        .total_cmp(&tag_probs[b][tag])
                        .then(b.cmp(&a))
                })
        });
        match found {
            Some(t) => {
                slots.insert(name.to_string(), tokens[t].clone());
            }
            None if *kind == SlotKind::Required => missing.push(name.to_string()),
            None => {}
        }
    }

    let (command, reason) = if intent == UNKNOWN {
        (None, Some("this request is not supported".to_string()))
    } else if confidence < threshold {
        let guesses: Vec<String> = top.iter().map(|(n, p)| format!("{n} {p:.2}")).collect();
        let why = format!("not sure (top guesses: {})", guesses.join(", "));
        (None, Some(why))
    } else if !missing.is_empty() {
        (
            None,
            Some(format!("missing a value for {}", missing.join(", "))),
        )
    } else {
        match template.map(|t| t.fill(&slots)) {
            Some(Ok(command)) => (Some(command), None),
            Some(Err(e)) => (None, Some(e)),
            None => (None, Some(format!("{intent} has no command"))),
        }
    };

    Prediction {
        tokens,
        tags,
        intent,
        confidence,
        top,
        slots,
        command,
        reason,
    }
}

/// The intent probabilities kept to the intents whose command runs `program` (the others set to
/// 0), for a request that names the program ("count the words in notes.txt with wc"): None when
/// no intent runs it. The router's best intent for "with wc" may be another program's
/// (`grep -c`); the best of wc's own is what the user asked for.
pub fn only_program(
    intent_probs: &[f32],
    templates: &[Option<Template>],
    program: &str,
) -> Option<Vec<f32>> {
    let masked: Vec<f32> = intent_probs
        .iter()
        .zip(templates)
        .map(|(&p, t)| match t {
            Some(t) if t.program() == program => p,
            _ => 0.0,
        })
        .collect();
    masked.iter().any(|&p| p > 0.0).then_some(masked)
}

/// Parse the command template for each intent, in label order.
fn templates_for(meta: &Meta) -> Result<Vec<Option<Template>>, String> {
    meta.labels
        .intents
        .iter()
        .map(|name| {
            let info = meta
                .intents
                .iter()
                .find(|i| &i.name == name)
                .ok_or_else(|| format!("meta.json: no template entry for intent {name}"))?;
            info.command.as_deref().map(Template::parse).transpose()
        })
        .collect()
}

pub struct Predictor {
    model: JointModel,
    meta: Meta,
    templates: Vec<Option<Template>>,
    device: Device,
}

impl Predictor {
    /// The words this model knows (for typo correction in the agent).
    pub fn vocab(&self) -> &super::vocab::Vocab {
        &self.meta.vocab
    }

    /// Wrap a model that is already in inference mode (e.g. straight after training).
    pub fn new(model: JointModel, meta: Meta) -> Result<Self, String> {
        let templates = templates_for(&meta)?;
        Ok(Predictor {
            model,
            meta,
            templates,
            device: Device::flex(),
        })
    }

    /// Load a saved model from `dir` (model.bpk + meta.json).
    pub fn load(dir: &Path) -> Result<Self, String> {
        let device = Device::flex();
        let (model, meta) = store::load(dir, &device)?;
        Self::new(model, meta)
    }

    /// Load the int8 model from `dir` (model-q8.bpk + meta.json).
    pub fn load_q8(dir: &Path) -> Result<Self, String> {
        let device = Device::flex();
        let (model, meta) = store::load_file(dir, store::MODEL_Q8_FILE, &device)?;
        Self::new(model, meta)
    }

    /// Load from memory that lives for the whole program (e.g. `include_bytes!`).
    pub fn from_static(weights: &'static [u8], meta_json: &str) -> Result<Self, String> {
        let device = Device::flex();
        let (model, meta) = store::load_static(weights, meta_json, &device)?;
        Self::new(model, meta)
    }

    pub fn meta(&self) -> &Meta {
        &self.meta
    }

    pub fn model(&self) -> &JointModel {
        &self.model
    }

    pub fn predict(&self, text: &str, threshold: f32) -> Prediction {
        self.predict_with(text, threshold, None)
            .expect("an unrestricted prediction always has an answer")
    }

    /// `predict`, among the intents whose command runs `program` only (`only_program`): the
    /// command the router would write with that program, if it has one. The user named the
    /// program, so no confidence threshold applies; every required value must still be found.
    pub fn predict_for(&self, text: &str, program: &str) -> Option<Prediction> {
        self.predict_with(text, 0.0, Some(program))
            .filter(|p| p.command.is_some())
    }

    fn predict_with(
        &self,
        text: &str,
        threshold: f32,
        program: Option<&str>,
    ) -> Option<Prediction> {
        let mut tokens = tokenize(text);
        tokens.truncate(MAX_TOKENS);
        if tokens.is_empty() {
            return Some(Prediction {
                tokens,
                tags: Vec::new(),
                intent: UNKNOWN.to_string(),
                confidence: 0.0,
                top: Vec::new(),
                slots: BTreeMap::new(),
                command: None,
                reason: Some("empty request".to_string()),
            });
        }
        let ids: Vec<i64> = self
            .meta
            .vocab
            .encode(&tokens)
            .into_iter()
            .map(|i| i as i64)
            .collect();
        let n = ids.len();
        let ids = Tensor::<2, Int>::from_data(TensorData::new(ids, [1, n]), &self.device);
        // The same n-gram pieces as in training (ngrams.rs); all 0 for a model without them.
        let buckets = self.meta.config.ngram_buckets;
        let grams: Vec<i64> = tokens
            .iter()
            .flat_map(|t| ngram_row(t, buckets))
            .map(i64::from)
            .collect();
        let grams =
            Tensor::<3, Int>::from_data(TensorData::new(grams, [1, n, MAX_NGRAMS]), &self.device);
        let (intent_logits, slot_logits) = self.model.forward(ids, grams);
        let intent_probs: Vec<f32> = softmax(intent_logits, 1)
            .into_data()
            .iter::<f32>()
            .collect();
        let n_tags = self.meta.labels.tags.len();
        let flat: Vec<f32> = softmax(slot_logits, 2).into_data().iter::<f32>().collect();
        let tag_probs: Vec<Vec<f32>> = flat.chunks(n_tags).map(|c| c.to_vec()).collect();
        let intent_probs = match program {
            Some(program) => only_program(&intent_probs, &self.templates, program)?,
            None => intent_probs,
        };
        Some(decode(
            tokens,
            &intent_probs,
            &tag_probs,
            &self.meta.labels,
            &self.templates,
            threshold,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels() -> Labels {
        Labels::new(
            vec!["list_files".into(), "show_file".into(), "unknown".into()],
            ["dir".to_string(), "file".to_string()],
        ) // tags: O, B-dir, B-file
    }

    fn templates() -> Vec<Option<Template>> {
        vec![
            Some(Template::parse("ls -la {dir?}").unwrap()),
            Some(Template::parse("cat {file}").unwrap()),
            None,
        ]
    }

    fn toks(text: &str) -> Vec<String> {
        tokenize(text)
    }

    /// Tag probabilities: one row per token, putting `p` on the given tag and the rest on O.
    fn tag_rows(spec: &[(usize, f32)]) -> Vec<Vec<f32>> {
        spec.iter()
            .map(|&(tag, p)| {
                let mut row = vec![0.0; 3];
                row[tag] = p;
                row[0] += 1.0 - p;
                row
            })
            .collect()
    }

    #[test]
    fn test_confident_with_slot_keeps_case() {
        let p = decode(
            toks("show me the files in Pictures"),
            &[0.9, 0.05, 0.05],
            &tag_rows(&[(0, 1.0), (0, 1.0), (0, 1.0), (0, 1.0), (0, 1.0), (1, 0.95)]),
            &labels(),
            &templates(),
            0.7,
        );
        assert_eq!(p.intent, "list_files");
        assert_eq!(p.slots["dir"], "Pictures");
        assert_eq!(p.command.as_deref(), Some("ls -la Pictures"));
        assert_eq!(p.reason, None);
        assert_eq!(p.tags[5], "B-dir");
    }

    #[test]
    fn test_highest_probability_token_wins() {
        let p = decode(
            toks("cat a.txt b.txt"),
            &[0.0, 1.0, 0.0],
            &tag_rows(&[(0, 1.0), (2, 0.6), (2, 0.9)]),
            &labels(),
            &templates(),
            0.7,
        );
        assert_eq!(p.command.as_deref(), Some("cat b.txt"));
    }

    #[test]
    fn test_ignores_tags_for_other_slots() {
        // A B-file tag on a list_files request is not a dir.
        let p = decode(
            toks("list notes.txt"),
            &[1.0, 0.0, 0.0],
            &tag_rows(&[(0, 1.0), (2, 0.9)]),
            &labels(),
            &templates(),
            0.7,
        );
        assert!(p.slots.is_empty());
        assert_eq!(p.command.as_deref(), Some("ls -la"));
    }

    #[test]
    fn test_missing_required_slot() {
        let p = decode(
            toks("show the file"),
            &[0.0, 1.0, 0.0],
            &tag_rows(&[(0, 1.0), (0, 1.0), (0, 1.0)]),
            &labels(),
            &templates(),
            0.7,
        );
        assert_eq!(p.command, None);
        assert!(p.reason.unwrap().contains("missing a value for file"));
    }

    #[test]
    fn test_below_threshold_lists_guesses() {
        let p = decode(
            toks("files"),
            &[0.5, 0.3, 0.2],
            &tag_rows(&[(0, 1.0)]),
            &labels(),
            &templates(),
            0.7,
        );
        assert_eq!(p.command, None);
        let reason = p.reason.unwrap();
        assert!(reason.starts_with("not sure"), "{reason}");
        assert!(reason.contains("list_files 0.50") && reason.contains("unknown 0.20"));
        assert_eq!(p.top.len(), 3);
    }

    #[test]
    fn test_router_answers_only_confident_commands() {
        let confident = decode(
            toks("show me the files in Pictures"),
            &[0.9, 0.05, 0.05],
            &tag_rows(&[(0, 1.0), (0, 1.0), (0, 1.0), (0, 1.0), (0, 1.0), (1, 0.95)]),
            &labels(),
            &templates(),
            0.0,
        );
        assert!(router_answers(&confident, 0.7));
        // The same prediction made at threshold 0 (evaluation) but below the agent's gate.
        assert!(!router_answers(&confident, 0.95));
        // Missing slot: no command, so the GPT gets it.
        let missing = decode(
            toks("show the file"),
            &[0.0, 1.0, 0.0],
            &tag_rows(&[(0, 1.0), (0, 1.0), (0, 1.0)]),
            &labels(),
            &templates(),
            0.0,
        );
        assert!(!router_answers(&missing, 0.7));
        let unknown = decode(
            toks("write a poem"),
            &[0.0, 0.0, 1.0],
            &tag_rows(&[(0, 1.0), (0, 1.0), (0, 1.0)]),
            &labels(),
            &templates(),
            0.0,
        );
        assert!(!router_answers(&unknown, 0.7));
    }

    #[test]
    fn test_unknown_intent() {
        let p = decode(
            toks("delete everything"),
            &[0.0, 0.0, 1.0],
            &tag_rows(&[(0, 1.0), (0, 1.0)]),
            &labels(),
            &templates(),
            0.7,
        );
        assert_eq!(p.intent, "unknown");
        assert_eq!(p.command, None);
        assert!(p.reason.unwrap().contains("not supported"));
    }

    /// Kept to one program's intents: the best of them wins, whatever the others scored.
    #[test]
    fn test_only_program() {
        let probs = [0.7, 0.2, 0.1];
        let masked = only_program(&probs, &templates(), "cat").unwrap();
        assert_eq!(masked, [0.0, 0.2, 0.0]);
        let p = decode(
            toks("show notes.txt"),
            &masked,
            &[vec![1.0, 0.0, 0.0], vec![0.0, 0.0, 1.0]],
            &labels(),
            &templates(),
            0.0,
        );
        assert_eq!(p.command.as_deref(), Some("cat notes.txt"));
        assert!(only_program(&probs, &templates(), "wc").is_none());
    }
}
