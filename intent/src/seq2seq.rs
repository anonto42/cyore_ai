// The tiny seq2seq transformer (add-seq2seq-transformer design): a second model that *writes* a
// command token by token instead of choosing one of the intents.
//
//   request ──► encoder (self-attention ×2) ──► memory ──► slot head: which word is {dir}, {file}, …
//                                                 │
//   <bos> ls -la ──► decoder (causal self-attention + cross-attention ×2) ──► next token: {dir}
//
// It writes the command *template* ("ls -la {dir}", "grep -rn {text} .") or "<none>" for a
// request it cannot handle. Slot values are never generated: the encoder's slot head tags the
// request's words, and each placeholder takes the word tagged for it, so a file name never seen
// in training is copied just as well as a known one.
//
// The math (attention, multi-head, positions, masks, loss, greedy decoding) is written out in
// openspec/changes/add-seq2seq-transformer/design.md and intent/README.md.

use std::collections::BTreeMap;
use std::path::Path;

use burn::module::Quantizer;
use burn::nn::attention::generate_autoregressive_mask;
use burn::nn::loss::{CrossEntropyLoss, CrossEntropyLossConfig};
use burn::nn::transformer::{
    TransformerDecoder, TransformerDecoderConfig, TransformerDecoderInput, TransformerEncoder,
    TransformerEncoderConfig, TransformerEncoderInput,
};
use burn::nn::{
    Embedding, EmbeddingConfig, Linear, LinearConfig, PositionalEncoding, PositionalEncodingConfig,
};
use burn::optim::{AdamConfig, GradientsParams};
use burn::prelude::*;
use burn::store::{BurnpackStore, ModuleSnapshot};
use burn::tensor::activation::softmax;
use burn::tensor::quantization::{Calibration, QuantValue};
use dataset::template::Template;
use dataset::tokenize::tokenize;
use serde::{Deserialize, Serialize};

use crate::data::{Example, IntentInfo};
use crate::metrics::evaluate;
use crate::predict::{MAX_TOKENS, Prediction, UNKNOWN};
use crate::random::Rng;
use crate::store::TrainingSummary;
use crate::train::{EpochLog, Trained, track_best};
use crate::vocab::{Labels, Vocab};

// ---------------------------------------------------------------------------------------------
// Output tokens.

pub const PAD: &str = "<pad>";
pub const BOS: &str = "<bos>";
pub const EOS: &str = "<eos>";
/// The whole output for a request Cyore cannot handle.
pub const NONE: &str = "<none>";
const SPECIALS: [&str; 4] = [PAD, BOS, EOS, NONE];
const PAD_ID: usize = 0;
const BOS_ID: usize = 1;
const EOS_ID: usize = 2;
/// Greedy decoding stops after this many tokens (the longest template has 4).
pub const MAX_OUT: usize = 16;

pub const MODEL_FILE: &str = "model.bpk";
pub const MODEL_Q8_FILE: &str = "model-q8.bpk";
pub const META_FILE: &str = "meta.json";

/// The words the decoder can write: the specials, then every word of every training target.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OutVocab {
    pub tokens: Vec<String>,
}

impl OutVocab {
    pub fn build(targets: &[Vec<String>]) -> Self {
        let mut words: Vec<String> = targets
            .iter()
            .flatten()
            .filter(|w| !SPECIALS.contains(&w.as_str()))
            .cloned()
            .collect();
        words.sort();
        words.dedup();
        let mut tokens: Vec<String> = SPECIALS.iter().map(|s| s.to_string()).collect();
        tokens.extend(words);
        OutVocab { tokens }
    }

    pub fn len(&self) -> usize {
        self.tokens.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tokens.is_empty()
    }

    pub fn id(&self, token: &str) -> Option<usize> {
        self.tokens.iter().position(|t| t == token)
    }
}

/// The intents' command templates, by intent name.
pub fn templates(intents: &[IntentInfo]) -> Result<BTreeMap<String, Template>, String> {
    intents
        .iter()
        .filter_map(|i| i.command.as_deref().map(|c| (i.name.clone(), c)))
        .map(|(name, command)| Ok((name, Template::parse(command)?)))
        .collect()
}

/// What the decoder should write for an example: its intent's template with `{name}` for every
/// slot the example has (so optional slots disappear and defaults are written literally), or
/// `<none>` for an out-of-scope request.
pub fn target_tokens(
    example: &Example,
    templates: &BTreeMap<String, Template>,
) -> Result<Vec<String>, String> {
    if example.intent == UNKNOWN {
        return Ok(vec![NONE.to_string()]);
    }
    let template = templates
        .get(&example.intent)
        .ok_or_else(|| format!("no template for intent {}", example.intent))?;
    let placeholders: BTreeMap<String, String> = example
        .slots
        .keys()
        .map(|name| (name.clone(), format!("{{{name}}}")))
        .collect();
    let filled = template.fill(&placeholders)?;
    Ok(filled.split_whitespace().map(String::from).collect())
}

// ---------------------------------------------------------------------------------------------
// The network.

/// Sizes needed to rebuild the network before loading saved weights.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Seq2SeqConfig {
    pub vocab_size: usize,
    pub out_vocab_size: usize,
    pub n_tags: usize,
    pub d_model: usize,
    pub d_ff: usize,
    pub n_heads: usize,
    pub n_layers: usize,
    pub dropout: f64,
}

impl Seq2SeqConfig {
    /// The sizes used by `intent train-seq2seq` (design.md): 64-number vectors, 4 heads of 16,
    /// 2 layers on each side, a 128-unit feed-forward layer.
    pub fn tiny(vocab_size: usize, out_vocab_size: usize, n_tags: usize, dropout: f64) -> Self {
        Seq2SeqConfig {
            vocab_size,
            out_vocab_size,
            n_tags,
            d_model: 64,
            d_ff: 128,
            n_heads: 4,
            n_layers: 2,
            dropout,
        }
    }
}

#[derive(Module, Debug)]
pub struct Seq2Seq {
    src_embed: Embedding,
    tgt_embed: Embedding,
    /// Fixed sinusoids P[pos, 2k] = sin(pos / 10000^(2k/d)), P[pos, 2k+1] = cos(…), added to
    /// both embeddings so the model knows word order.
    positions: PositionalEncoding,
    encoder: TransformerEncoder,
    decoder: TransformerDecoder,
    /// Decoder state → a score for each output word.
    out_head: Linear,
    /// Encoder state → a score for each slot tag.
    slot_head: Linear,
}

impl Seq2Seq {
    pub fn new(c: &Seq2SeqConfig, device: &Device) -> Self {
        Seq2Seq {
            src_embed: EmbeddingConfig::new(c.vocab_size, c.d_model).init(device),
            tgt_embed: EmbeddingConfig::new(c.out_vocab_size, c.d_model).init(device),
            positions: PositionalEncodingConfig::new(c.d_model)
                .with_max_sequence_size(MAX_TOKENS + MAX_OUT + 2)
                .init(device),
            // Layer norm first: trains more stably for a small model with no warm-up.
            encoder: TransformerEncoderConfig::new(c.d_model, c.d_ff, c.n_heads, c.n_layers)
                .with_dropout(c.dropout)
                .with_norm_first(true)
                .init(device),
            decoder: TransformerDecoderConfig::new(c.d_model, c.d_ff, c.n_heads, c.n_layers)
                .with_dropout(c.dropout)
                .with_norm_first(true)
                .init(device),
            out_head: LinearConfig::new(c.d_model, c.out_vocab_size).init(device),
            slot_head: LinearConfig::new(c.d_model, c.n_tags).init(device),
        }
    }

    /// ids [b, n] → memory [b, n, d]: one vector per request word, each having attended to the
    /// whole request.
    pub fn encode(&self, ids: Tensor<2, Int>) -> Tensor<3> {
        let x = self.positions.forward(self.src_embed.forward(ids));
        self.encoder.forward(TransformerEncoderInput::new(x))
    }

    /// memory [b, n, d] → slot tag scores [b, n, n_tags].
    pub fn slot_logits(&self, memory: Tensor<3>) -> Tensor<3> {
        self.slot_head.forward(memory)
    }

    /// prefix [b, t] (starting with `<bos>`) → next-token scores [b, t, out_vocab]. The causal
    /// mask lets position t see only positions ≤ t, so every position predicts its next token
    /// from the tokens before it, both in training (all at once) and in decoding (one by one).
    pub fn decode(&self, memory: Tensor<3>, prefix: Tensor<2, Int>) -> Tensor<3> {
        let [b, t] = prefix.dims();
        let y = self.positions.forward(self.tgt_embed.forward(prefix));
        let mask = generate_autoregressive_mask(b, t, &y.device());
        let input = TransformerDecoderInput::new(y, memory).target_mask_attn(mask);
        self.out_head.forward(self.decoder.forward(input))
    }
}

// ---------------------------------------------------------------------------------------------
// Training data.

/// An example as numbers.
#[derive(Debug, Clone, PartialEq)]
pub struct Encoded {
    pub ids: Vec<usize>,
    pub tags: Vec<usize>,
    /// The target tokens, without `<bos>` / `<eos>`.
    pub target: Vec<usize>,
}

pub fn encode_examples(
    examples: &[Example],
    vocab: &Vocab,
    labels: &Labels,
    out_vocab: &OutVocab,
    templates: &BTreeMap<String, Template>,
) -> Result<Vec<Encoded>, String> {
    examples
        .iter()
        .map(|e| {
            if e.tokens.is_empty() {
                return Err(format!("\"{}\": no tokens", e.text));
            }
            let tags = e
                .tags
                .iter()
                .map(|t| {
                    labels
                        .tag_id(t)
                        .ok_or_else(|| format!("\"{}\": unknown tag {t}", e.text))
                })
                .collect::<Result<_, _>>()?;
            let target = target_tokens(e, templates)?
                .iter()
                .map(|w| {
                    out_vocab
                        .id(w)
                        .ok_or_else(|| format!("\"{}\": output word {w} not in vocabulary", e.text))
                })
                .collect::<Result<_, _>>()?;
            Ok(Encoded {
                ids: vocab.encode(&e.tokens),
                tags,
                target,
            })
        })
        .collect()
}

/// Group indices into batches of equal input length (so inputs need no padding), shuffled with
/// `rng` or in a fixed order without one.
fn length_batches(lens: &[usize], batch_size: usize, rng: Option<&mut Rng>) -> Vec<Vec<usize>> {
    let mut by_len: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, &len) in lens.iter().enumerate() {
        by_len.entry(len).or_default().push(i);
    }
    let mut out = Vec::new();
    match rng {
        Some(rng) => {
            for group in by_len.values_mut() {
                rng.shuffle(group);
                out.extend(group.chunks(batch_size).map(|c| c.to_vec()));
            }
            rng.shuffle(&mut out);
        }
        None => {
            for group in by_len.values() {
                out.extend(group.chunks(batch_size).map(|c| c.to_vec()));
            }
        }
    }
    out
}

struct Batch {
    ids: Tensor<2, Int>,
    /// [b·n] slot tags.
    tags: Tensor<1, Int>,
    /// [b, T]: `<bos>` + target, padded.
    decoder_in: Tensor<2, Int>,
    /// [b·T]: target + `<eos>`, padded (padding is ignored by the loss).
    decoder_out: Tensor<1, Int>,
}

fn make_batch(
    data: &[Encoded],
    indices: &[usize],
    device: &Device,
    mut dropout: Option<(f64, &mut Rng)>,
) -> Batch {
    let n = data[indices[0]].ids.len();
    let t = indices
        .iter()
        .map(|&i| data[i].target.len() + 1)
        .max()
        .unwrap_or(1);
    let (mut ids, mut tags, mut dec_in, mut dec_out) = (vec![], vec![], vec![], vec![]);
    for &i in indices {
        let e = &data[i];
        for (&id, &tag) in e.ids.iter().zip(&e.tags) {
            // Word dropout, as in the joint model: a context word becomes <word>.
            let drop = match dropout.as_mut() {
                Some((p, rng)) => tag == 0 && id >= Vocab::first_word_id() && rng.chance(*p),
                None => false,
            };
            ids.push(if drop { Vocab::word_id() } else { id } as i64);
            tags.push(tag as i64);
        }
        let mut input = vec![BOS_ID];
        input.extend(&e.target);
        let mut output = e.target.clone();
        output.push(EOS_ID);
        input.resize(t, PAD_ID);
        output.resize(t, PAD_ID);
        dec_in.extend(input.iter().map(|&x| x as i64));
        dec_out.extend(output.iter().map(|&x| x as i64));
    }
    let b = indices.len();
    Batch {
        ids: Tensor::from_data(TensorData::new(ids, [b, n]), device),
        tags: Tensor::from_data(TensorData::new(tags, [b * n]), device),
        decoder_in: Tensor::from_data(TensorData::new(dec_in, [b, t]), device),
        decoder_out: Tensor::from_data(TensorData::new(dec_out, [b * t]), device),
    }
}

// ---------------------------------------------------------------------------------------------
// Prediction.

/// Everything besides the weights needed to use a trained transformer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Seq2SeqMeta {
    pub config: Seq2SeqConfig,
    pub vocab: Vocab,
    pub out_vocab: OutVocab,
    /// Intent names and slot tags (the tags are what the slot head predicts).
    pub labels: Labels,
    /// Decoded template ("ls -la {dir}") → the intent it came from in training.
    pub template_intents: BTreeMap<String, String>,
    pub intents: Vec<IntentInfo>,
    pub training: TrainingSummary,
}

/// Greedy decoding for a batch: (output token ids without `<eos>`, probability of the whole
/// output, whether `<eos>` was reached) per row.
fn greedy(model: &Seq2Seq, memory: Tensor<3>, device: &Device) -> Vec<(Vec<usize>, f32, bool)> {
    let b = memory.dims()[0];
    let mut prefix: Vec<Vec<usize>> = vec![vec![BOS_ID]; b];
    let mut out: Vec<(Vec<usize>, f32, bool)> = vec![(Vec::new(), 1.0, false); b];
    for step in 0..MAX_OUT {
        let flat: Vec<i64> = prefix.iter().flatten().map(|&x| x as i64).collect();
        let prefix_t = Tensor::<2, Int>::from_data(TensorData::new(flat, [b, step + 1]), device);
        let logits = model.decode(memory.clone(), prefix_t); // [b, step+1, V]
        let v = logits.dims()[2];
        let last = logits.slice([0..b, step..step + 1, 0..v]).reshape([b, v]);
        let probs: Vec<f32> = softmax(last, 1).into_data().iter::<f32>().collect();
        for (row, (tokens, prob, done)) in out.iter_mut().enumerate() {
            let p = &probs[row * v..(row + 1) * v];
            let best = (0..v).fold(0, |best, i| if p[i] > p[best] { i } else { best });
            if !*done {
                *prob *= p[best];
                if best == EOS_ID {
                    *done = true;
                } else {
                    tokens.push(best);
                }
            }
            // Finished rows keep decoding padding; rows are independent, so it changes nothing.
            prefix[row].push(if *done { PAD_ID } else { best });
        }
        if out.iter().all(|(_, _, done)| *done) {
            break;
        }
    }
    out
}

/// Turn one decoded output and the slot head's tag probabilities into (the template the decoder
/// wrote, a `Prediction` with the same reasons as the joint model's `decode`).
fn to_prediction(
    tokens: Vec<String>,
    output: &(Vec<usize>, f32, bool),
    tag_probs: &[Vec<f32>],
    meta: &Seq2SeqMeta,
    threshold: f32,
) -> (String, Prediction) {
    let (ids, confidence, finished) = output;
    let confidence = *confidence;
    let words: Vec<&str> = ids
        .iter()
        .map(|&i| meta.out_vocab.tokens[i].as_str())
        .collect();
    let template = words.join(" ");
    let tag_ids: Vec<usize> = tag_probs
        .iter()
        .map(|p| (0..p.len()).fold(0, |b, i| if p[i] > p[b] { i } else { b }))
        .collect();
    let tags: Vec<String> = tag_ids
        .iter()
        .map(|&t| meta.labels.tags[t].clone())
        .collect();

    let valid = *finished && !words.is_empty() && !words.iter().any(|w| SPECIALS[..3].contains(w));
    let intent = if !valid || words == [NONE] {
        UNKNOWN.to_string()
    } else {
        meta.template_intents
            .get(&template)
            .cloned()
            .unwrap_or_else(|| format!("<new: {template}>"))
    };
    let top = vec![(intent.clone(), confidence)];

    // Each placeholder {name} takes the token tagged B-name with the highest probability.
    let mut slots = BTreeMap::new();
    let mut missing = Vec::new();
    let mut command_words = Vec::new();
    for word in &words {
        match word.strip_prefix('{').and_then(|w| w.strip_suffix('}')) {
            Some(name) => {
                let found = meta.labels.tag_id(&format!("B-{name}")).and_then(|tag| {
                    (0..tokens.len())
                        .filter(|&t| tag_ids[t] == tag)
                        .max_by(|&a, &b| tag_probs[a][tag].total_cmp(&tag_probs[b][tag]))
                });
                match found {
                    Some(t) => {
                        slots.insert(name.to_string(), tokens[t].clone());
                        command_words.push(tokens[t].clone());
                    }
                    None => missing.push(name.to_string()),
                }
            }
            None => command_words.push(word.to_string()),
        }
    }

    let (command, reason) = if !valid {
        (None, Some("the model wrote no valid command".to_string()))
    } else if words == [NONE] {
        (None, Some("this request is not supported".to_string()))
    } else if confidence < threshold {
        (
            None,
            Some(format!("not sure (top guesses: {intent} {confidence:.2})")),
        )
    } else if !missing.is_empty() {
        (
            None,
            Some(format!("missing a value for {}", missing.join(", "))),
        )
    } else {
        (Some(command_words.join(" ")), None)
    };

    let prediction = Prediction {
        tokens,
        tags,
        intent,
        confidence,
        top,
        slots,
        command,
        reason,
    };
    (template, prediction)
}

/// Predict for many already-tokenized requests, batched by length.
pub fn predict_tokens(
    model: &Seq2Seq,
    meta: &Seq2SeqMeta,
    requests: &[Vec<String>],
    threshold: f32,
) -> Vec<Prediction> {
    decode_requests(model, meta, requests, threshold)
        .into_iter()
        .map(|(_, p)| p)
        .collect()
}

/// Like `predict_tokens`, also returning the template the decoder wrote for each request.
pub fn decode_requests(
    model: &Seq2Seq,
    meta: &Seq2SeqMeta,
    requests: &[Vec<String>],
    threshold: f32,
) -> Vec<(String, Prediction)> {
    let device = Device::flex();
    let requests: Vec<Vec<String>> = requests
        .iter()
        .map(|r| r.iter().take(MAX_TOKENS).cloned().collect())
        .collect();
    let mut out: Vec<Option<(String, Prediction)>> = vec![None; requests.len()];
    let lens: Vec<usize> = requests.iter().map(Vec::len).collect();
    for indices in length_batches(&lens, 64, None) {
        let n = lens[indices[0]];
        if n == 0 {
            for &i in &indices {
                out[i] = Some((String::new(), empty_prediction()));
            }
            continue;
        }
        let ids: Vec<i64> = indices
            .iter()
            .flat_map(|&i| meta.vocab.encode(&requests[i]))
            .map(|x| x as i64)
            .collect();
        let b = indices.len();
        let ids = Tensor::<2, Int>::from_data(TensorData::new(ids, [b, n]), &device);
        let memory = model.encode(ids);
        let n_tags = meta.labels.tags.len();
        let tag_probs: Vec<f32> = softmax(model.slot_logits(memory.clone()), 2)
            .into_data()
            .iter::<f32>()
            .collect();
        let outputs = greedy(model, memory, &device);
        for (row, &i) in indices.iter().enumerate() {
            let probs: Vec<Vec<f32>> = (0..n)
                .map(|t| {
                    let start = (row * n + t) * n_tags;
                    tag_probs[start..start + n_tags].to_vec()
                })
                .collect();
            out[i] = Some(to_prediction(
                requests[i].clone(),
                &outputs[row],
                &probs,
                meta,
                threshold,
            ));
        }
    }
    out.into_iter()
        .map(|p| p.expect("every request predicted"))
        .collect()
}

fn empty_prediction() -> Prediction {
    Prediction {
        tokens: Vec::new(),
        tags: Vec::new(),
        intent: UNKNOWN.to_string(),
        confidence: 0.0,
        top: Vec::new(),
        slots: BTreeMap::new(),
        command: None,
        reason: Some("empty request".to_string()),
    }
}

/// A trained transformer, ready to answer requests.
pub struct Seq2SeqPredictor {
    model: Seq2Seq,
    meta: Seq2SeqMeta,
}

impl Seq2SeqPredictor {
    /// The words this model knows (for typo correction in the agent).
    pub fn vocab(&self) -> &crate::vocab::Vocab {
        &self.meta.vocab
    }

    pub fn new(model: Seq2Seq, meta: Seq2SeqMeta) -> Self {
        Seq2SeqPredictor { model, meta }
    }

    pub fn load(dir: &Path) -> Result<Self, String> {
        Self::load_file(dir, MODEL_FILE)
    }

    /// The int8 copy written by `intent quantize-seq2seq`.
    pub fn load_q8(dir: &Path) -> Result<Self, String> {
        Self::load_file(dir, MODEL_Q8_FILE)
    }

    fn load_file(dir: &Path, file: &str) -> Result<Self, String> {
        let meta_path = dir.join(META_FILE);
        let json = std::fs::read_to_string(&meta_path).map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => format!(
                "{}: not found. Train the transformer first with `intent train-seq2seq`.",
                meta_path.display()
            ),
            _ => format!("{}: {e}", meta_path.display()),
        })?;
        let path = dir.join(file);
        if !path.exists() {
            return Err(format!(
                "{}: not found. Train with `intent train-seq2seq` (and `intent quantize-seq2seq` for int8).",
                path.display()
            ));
        }
        Self::from_parts(
            &json,
            BurnpackStore::from_file(path),
            &meta_path.display().to_string(),
        )
    }

    /// Load weights and meta that live in memory for the whole program, e.g. compiled into the
    /// `cyore` binary with `include_bytes!` (add-transformer-brain). Zero-copy, like
    /// `Predictor::from_static`.
    pub fn from_static(weights: &'static [u8], meta_json: &str) -> Result<Self, String> {
        Self::from_parts(
            meta_json,
            BurnpackStore::from_static(weights),
            "embedded transformer",
        )
    }

    fn from_parts(meta_json: &str, mut store: BurnpackStore, origin: &str) -> Result<Self, String> {
        let meta: Seq2SeqMeta =
            serde_json::from_str(meta_json).map_err(|e| format!("{origin}: {e}"))?;
        let device = Device::flex();
        let mut model = Seq2Seq::new(&meta.config, &device);
        model
            .load_from(&mut store)
            .map_err(|e| format!("{origin}: could not load weights: {e:?}"))?;
        Ok(Seq2SeqPredictor { model, meta })
    }

    pub fn save(&self, dir: &Path) -> Result<(), String> {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("could not create {}: {e}", dir.display()))?;
        let mut store = BurnpackStore::from_file(dir.join(MODEL_FILE)).overwrite(true);
        self.model
            .save_into(&mut store)
            .map_err(|e| format!("could not save the model: {e:?}"))?;
        let json = serde_json::to_string_pretty(&self.meta).map_err(|e| e.to_string())?;
        let tmp = dir.join(format!("{META_FILE}.tmp"));
        std::fs::write(&tmp, json + "\n")
            .and_then(|_| std::fs::rename(&tmp, dir.join(META_FILE)))
            .map_err(|e| format!("could not write {}: {e}", dir.join(META_FILE).display()))
    }

    pub fn meta(&self) -> &Seq2SeqMeta {
        &self.meta
    }

    /// An int8 copy: every weight stored in one byte, one scale per tensor
    /// (s = max|w| / 127, q = round(w / s)), the simplest scheme Burn offers for every layer.
    pub fn quantized(&self) -> Self {
        let device = Device::flex();
        let scheme = device
            .settings()
            .quantization
            .scheme
            .with_value(QuantValue::Q8S);
        let mut quantizer = Quantizer::new(Calibration::MinMax, scheme);
        Seq2SeqPredictor {
            model: self.model.clone().quantize_weights(&mut quantizer),
            meta: self.meta.clone(),
        }
    }

    /// Save the weights only, as `model-q8.bpk`, next to an existing `meta.json`.
    pub fn save_q8(&self, dir: &Path) -> Result<(), String> {
        let mut store = BurnpackStore::from_file(dir.join(MODEL_Q8_FILE)).overwrite(true);
        self.model
            .save_into(&mut store)
            .map_err(|e| format!("could not save the int8 model: {e:?}"))
    }

    pub fn model(&self) -> &Seq2Seq {
        &self.model
    }

    /// (the template the decoder wrote, the prediction) for one request.
    pub fn predict_with_template(&self, text: &str, threshold: f32) -> (String, Prediction) {
        let tokens = tokenize(text);
        decode_requests(&self.model, &self.meta, &[tokens], threshold).remove(0)
    }

    pub fn predict(&self, text: &str, threshold: f32) -> Prediction {
        self.predict_with_template(text, threshold).1
    }

    pub fn predict_examples(&self, examples: &[Example]) -> Vec<Prediction> {
        let tokens: Vec<Vec<String>> = examples.iter().map(|e| e.tokens.clone()).collect();
        predict_tokens(&self.model, &self.meta, &tokens, 0.0)
    }
}

// ---------------------------------------------------------------------------------------------
// Training.

#[derive(Debug, Clone, PartialEq)]
pub struct Seq2SeqTrainConfig {
    pub epochs: usize,
    pub batch_size: usize,
    pub learning_rate: f64,
    pub word_dropout: f64,
    pub patience: usize,
    pub seed: u64,
}

impl Default for Seq2SeqTrainConfig {
    fn default() -> Self {
        Seq2SeqTrainConfig {
            epochs: 40,
            batch_size: 32,
            learning_rate: 2e-3,
            word_dropout: 0.1,
            patience: 8,
            seed: 42,
        }
    }
}

/// Train with teacher forcing:
///   L = mean over real output positions of −ln p(next token) + mean over words of −ln q(tag)
/// The decoder sees `<bos> t1 … tm` and must output `t1 … tm <eos>`; padding is ignored. After
/// each epoch the model is scored on `val` and `dev` (exact command), and the best epoch by
/// development command accuracy is kept, as for the joint model.
pub fn train_seq2seq(
    meta: &Seq2SeqMeta,
    train: &[Encoded],
    val: &[Example],
    dev: &[Example],
    tc: &Seq2SeqTrainConfig,
    mut on_epoch: impl FnMut(&EpochLog),
) -> Trained<Seq2Seq> {
    let device = Device::flex().autodiff();
    device.seed(tc.seed);
    let mut model = Seq2Seq::new(&meta.config, &device);
    let mut optimizer = AdamConfig::new().init();
    let token_loss: CrossEntropyLoss = CrossEntropyLossConfig::new()
        .with_pad_tokens(Some(vec![PAD_ID]))
        .init(&device);
    let tag_loss: CrossEntropyLoss = CrossEntropyLossConfig::new().init(&device);
    let mut rng = Rng::new(tc.seed);
    let lens: Vec<usize> = train.iter().map(|e| e.ids.len()).collect();
    let mut best = None;

    for epoch in 1..=tc.epochs {
        let mut total_loss = 0.0;
        for indices in length_batches(&lens, tc.batch_size, Some(&mut rng)) {
            let batch = make_batch(train, &indices, &device, Some((tc.word_dropout, &mut rng)));
            let memory = model.encode(batch.ids);
            let tags = model.slot_logits(memory.clone());
            let out = model.decode(memory, batch.decoder_in);
            let [b, t, v] = out.dims();
            let [_, n, n_tags] = tags.dims();
            let loss = token_loss.forward(out.reshape([b * t, v]), batch.decoder_out)
                + tag_loss.forward(tags.reshape([b * n, n_tags]), batch.tags);
            total_loss += loss.clone().into_scalar::<f32>() as f64 * b as f64;
            let grads = GradientsParams::from_grads(loss.backward(), &model);
            model = optimizer.step(tc.learning_rate, model, grads);
        }
        let inference = model.valid();
        let score = |examples: &[Example]| {
            let tokens: Vec<Vec<String>> = examples.iter().map(|e| e.tokens.clone()).collect();
            evaluate(examples, &predict_tokens(&inference, meta, &tokens, 0.0))
        };
        let dev_report = score(dev);
        let log = EpochLog {
            epoch,
            loss: total_loss / train.len().max(1) as f64,
            val_intent_accuracy: score(val).intent_accuracy,
            dev_intent_accuracy: dev_report.intent_accuracy,
            dev_exact: dev_report.command_accuracy,
        };
        on_epoch(&log);
        if track_best(&mut best, &model, log, tc.patience) {
            break;
        }
    }
    best.expect("at least one epoch runs")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{intents, tiny_dataset};

    fn tiny_config(vocab: usize, out: usize, tags: usize) -> Seq2SeqConfig {
        Seq2SeqConfig {
            d_model: 16,
            d_ff: 32,
            n_heads: 2,
            n_layers: 1,
            ..Seq2SeqConfig::tiny(vocab, out, tags, 0.0)
        }
    }

    fn ints2(values: Vec<i64>, shape: [usize; 2]) -> Tensor<2, Int> {
        Tensor::from_data(TensorData::new(values, shape), &Device::flex())
    }

    #[test]
    fn test_targets() {
        let t = templates(&intents()).unwrap();
        let ex = |text, intent, slot| crate::data::tests::example(text, intent, slot);
        assert_eq!(
            target_tokens(
                &ex("show files in src", "list_files", Some(("dir", "src"))),
                &t
            )
            .unwrap(),
            ["ls", "-la", "{dir}"]
        );
        // An optional slot that is not given disappears.
        assert_eq!(
            target_tokens(&ex("show the files", "list_files", None), &t).unwrap(),
            ["ls", "-la"]
        );
        assert_eq!(
            target_tokens(&ex("hello there", "unknown", None), &t).unwrap(),
            [NONE]
        );
        // A default is written literally.
        let grep = BTreeMap::from([(
            "search_text".to_string(),
            Template::parse("grep -rn {text} {dir=.}").unwrap(),
        )]);
        let e = crate::data::tests::example("grep for todo", "search_text", Some(("text", "todo")));
        assert_eq!(
            target_tokens(&e, &grep).unwrap(),
            ["grep", "-rn", "{text}", "."]
        );
    }

    #[test]
    fn test_out_vocab() {
        let v = OutVocab::build(&[
            vec!["ls".into(), "-la".into()],
            vec![NONE.into()],
            vec!["ls".into()],
        ]);
        assert_eq!(v.tokens, [PAD, BOS, EOS, NONE, "-la", "ls"]);
        assert_eq!(v.id(EOS), Some(EOS_ID));
    }

    #[test]
    fn test_positional_encoding_values() {
        let device = Device::flex();
        let model = Seq2Seq::new(&tiny_config(5, 6, 2), &device);
        let p: Vec<f32> = model
            .positions
            .forward(Tensor::zeros([1, 2, 16], &device))
            .into_data()
            .iter::<f32>()
            .collect();
        // Position 0: sin 0 = 0, cos 0 = 1. Position 1, first pair: sin 1, cos 1.
        assert!(p[0].abs() < 1e-6 && (p[1] - 1.0).abs() < 1e-6);
        assert!((p[16] - 1f32.sin()).abs() < 1e-5 && (p[17] - 1f32.cos()).abs() < 1e-5);
    }

    #[test]
    fn test_shapes() {
        let device = Device::flex();
        let model = Seq2Seq::new(&tiny_config(10, 7, 3), &device);
        let memory = model.encode(ints2(vec![1, 2, 3, 4, 5, 6], [2, 3]));
        assert_eq!(memory.dims(), [2, 3, 16]);
        assert_eq!(model.slot_logits(memory.clone()).dims(), [2, 3, 3]);
        let out = model.decode(memory, ints2(vec![1, 4, 5, 6, 1, 4, 0, 0], [2, 4]));
        assert_eq!(out.dims(), [2, 4, 7]);
    }

    /// Changing output token t+1 must not change the decoder's outputs at positions ≤ t.
    #[test]
    fn test_causal_mask_numerically() {
        let device = Device::flex();
        let model = Seq2Seq::new(&tiny_config(10, 9, 3), &device);
        let memory = model.encode(ints2(vec![1, 2, 3], [1, 3]));
        let a: Vec<f32> = model
            .decode(memory.clone(), ints2(vec![1, 4, 5, 6], [1, 4]))
            .into_data()
            .iter::<f32>()
            .collect();
        let b: Vec<f32> = model
            .decode(memory, ints2(vec![1, 4, 8, 7], [1, 4]))
            .into_data()
            .iter::<f32>()
            .collect();
        let v = 9;
        // Positions 0 and 1 saw only <bos> and token 4 in both inputs: identical.
        for i in 0..2 * v {
            assert!((a[i] - b[i]).abs() < 1e-5, "position {} changed", i / v);
        }
        // Position 2 saw a different token, so its output differs.
        assert!((2 * v..3 * v).any(|i| (a[i] - b[i]).abs() > 1e-4));
    }

    fn tiny_meta(examples: &[Example]) -> (Seq2SeqMeta, Vec<Encoded>) {
        let infos = intents();
        let t = templates(&infos).unwrap();
        let vocab = Vocab::build(examples, 1);
        let labels = Labels::new(
            infos.iter().map(|i| i.name.clone()).collect(),
            ["dir".to_string(), "file".to_string()],
        );
        let targets: Vec<Vec<String>> = examples
            .iter()
            .map(|e| target_tokens(e, &t).unwrap())
            .collect();
        let out_vocab = OutVocab::build(&targets);
        let mut template_intents = BTreeMap::new();
        for (e, target) in examples.iter().zip(&targets) {
            if e.intent != UNKNOWN {
                template_intents
                    .entry(target.join(" "))
                    .or_insert(e.intent.clone());
            }
        }
        let meta = Seq2SeqMeta {
            config: tiny_config(vocab.len(), out_vocab.len(), labels.tags.len()),
            vocab,
            out_vocab,
            labels,
            template_intents,
            intents: infos,
            training: TrainingSummary::default(),
        };
        let encoded =
            encode_examples(examples, &meta.vocab, &meta.labels, &meta.out_vocab, &t).unwrap();
        (meta, encoded)
    }

    /// The tiny set with commands filled in, so command accuracy can be measured.
    fn tiny_with_commands() -> Vec<Example> {
        let t = templates(&intents()).unwrap();
        tiny_dataset()
            .into_iter()
            .map(|mut e| {
                e.command = t.get(&e.intent).map(|tpl| tpl.fill(&e.slots).unwrap());
                e
            })
            .collect()
    }

    #[test]
    fn test_overfits_tiny_dataset_and_round_trips() {
        let data = tiny_with_commands();
        let (meta, encoded) = tiny_meta(&data);
        let tc = Seq2SeqTrainConfig {
            epochs: 150,
            batch_size: 8,
            learning_rate: 5e-3,
            word_dropout: 0.0,
            patience: 150,
            seed: 1,
        };
        let trained = train_seq2seq(&meta, &encoded, &data, &data, &tc, |_| {});
        // Training reached every command exactly (and so the loss went down).
        assert_eq!(trained.best.dev_exact, 1.0, "best epoch {:?}", trained.best);
        let first = trained.log.first().unwrap().loss;
        assert!(
            trained.best.loss < first / 5.0,
            "{first} → {}",
            trained.best.loss
        );

        let predictor = Seq2SeqPredictor::new(trained.model, meta);
        let p = predictor.predict("show files in docs", 0.0);
        assert_eq!(p.command.as_deref(), Some("ls -la docs"));
        assert_eq!(predictor.predict("hello there", 0.0).intent, UNKNOWN);

        let dir = std::env::temp_dir().join(format!("cyore-seq2seq-{}", std::process::id()));
        predictor.save(&dir).unwrap();
        let loaded = Seq2SeqPredictor::load(&dir).unwrap();
        for e in &data {
            let (a, b) = (
                predictor.predict(&e.text, 0.0),
                loaded.predict(&e.text, 0.0),
            );
            assert_eq!(a.command, b.command, "{}", e.text);
            assert!((a.confidence - b.confidence).abs() < 1e-6, "{}", e.text);
        }
        assert_eq!(loaded.meta(), predictor.meta());

        // int8: still every command right on the tiny set, and it loads back.
        let q8 = predictor.quantized();
        q8.save_q8(&dir).unwrap();
        let q8 = Seq2SeqPredictor::load_q8(&dir).unwrap();
        for e in &data {
            assert_eq!(q8.predict(&e.text, 0.0).command, e.command, "{}", e.text);
        }
        // The same int8 files loaded from memory, as `cyore` does with its embedded copy.
        let weights: &'static [u8] = Box::leak(
            std::fs::read(dir.join(MODEL_Q8_FILE))
                .unwrap()
                .into_boxed_slice(),
        );
        let meta_json = std::fs::read_to_string(dir.join(META_FILE)).unwrap();
        let from_static = Seq2SeqPredictor::from_static(weights, &meta_json).unwrap();
        for e in &data {
            let (a, b) = (q8.predict(&e.text, 0.0), from_static.predict(&e.text, 0.0));
            assert_eq!(a.command, b.command, "{}", e.text);
            assert!((a.confidence - b.confidence).abs() < 1e-6, "{}", e.text);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn meta_for_decoding() -> Seq2SeqMeta {
        let data = tiny_with_commands();
        tiny_meta(&data).0
    }

    #[test]
    fn test_prediction_rules() {
        let meta = meta_for_decoding();
        let id = |w: &str| meta.out_vocab.id(w).unwrap();
        let tokens: Vec<String> = ["show", "files", "in", "src"].map(String::from).to_vec();
        // Tags: "src" is B-dir with high probability.
        let n_tags = meta.labels.tags.len();
        let dir_tag = meta.labels.tag_id("B-dir").unwrap();
        let probs = |dir_at: Option<usize>| -> Vec<Vec<f32>> {
            (0..4)
                .map(|t| {
                    let mut p = vec![0.0; n_tags];
                    p[if Some(t) == dir_at { dir_tag } else { 0 }] = 1.0;
                    p
                })
                .collect()
        };
        let ls_dir = (vec![id("ls"), id("-la"), id("{dir}")], 0.9, true);

        let (written, p) = to_prediction(tokens.clone(), &ls_dir, &probs(Some(3)), &meta, 0.7);
        assert_eq!(written, "ls -la {dir}");
        assert_eq!(p.command.as_deref(), Some("ls -la src"));
        assert_eq!(p.intent, "list_files");
        // No word tagged for {dir}: no command, and the reason names the slot.
        let (_, p) = to_prediction(tokens.clone(), &ls_dir, &probs(None), &meta, 0.7);
        assert_eq!(p.command, None);
        assert_eq!(p.reason.as_deref(), Some("missing a value for dir"));
        // Below the threshold.
        let (_, p) = to_prediction(
            tokens.clone(),
            &(ls_dir.0.clone(), 0.5, true),
            &probs(Some(3)),
            &meta,
            0.7,
        );
        assert!(p.reason.unwrap().starts_with("not sure"));
        // <none> means out of scope.
        let (_, p) = to_prediction(
            tokens.clone(),
            &(vec![id(NONE)], 0.99, true),
            &probs(None),
            &meta,
            0.7,
        );
        assert_eq!((p.intent.as_str(), p.command), (UNKNOWN, None));
        // No <eos> within MAX_OUT tokens: not a valid command.
        let (_, p) = to_prediction(
            tokens,
            &(vec![id("ls"); MAX_OUT], 0.9, false),
            &probs(None),
            &meta,
            0.0,
        );
        assert_eq!(p.command, None);
        assert_eq!(
            p.reason.as_deref(),
            Some("the model wrote no valid command")
        );
    }

    #[test]
    fn test_greedy_stops_at_end_token() {
        let data = tiny_with_commands();
        let (meta, encoded) = tiny_meta(&data);
        let tc = Seq2SeqTrainConfig {
            epochs: 150,
            batch_size: 8,
            learning_rate: 5e-3,
            word_dropout: 0.0,
            patience: 150,
            seed: 3,
        };
        let trained = train_seq2seq(&meta, &encoded, &data, &data, &tc, |_| {});
        let device = Device::flex();
        let ids = ints2(
            meta.vocab
                .encode(&["show".into(), "notes.txt".into()])
                .into_iter()
                .map(|x| x as i64)
                .collect(),
            [1, 2],
        );
        let out = greedy(&trained.model, trained.model.encode(ids), &device);
        let (tokens, _, finished) = &out[0];
        assert!(*finished, "no <eos> reached");
        assert!(tokens.len() < MAX_OUT && !tokens.contains(&EOS_ID));
    }
}
