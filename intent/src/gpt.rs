// Cyore's tiny GPT (add-tiny-gpt): a decoder-only transformer that reads a transcript and
// predicts the next token, over and over. One model, four jobs, one format:
//
//   <|user|>show the files in Downloads<|cyore|><|cmd|>ls -la Downloads<|/cmd|><|end|>
//   <|output|>$ df -h …<|user|>what does this mean<|cyore|>Your main disk is 83% full.<|end|>
//   <|user|>check my network<|cyore|>Three steps:<|step|><|cmd|>ip addr<|/cmd|>…<|end|>
//   <|user|>what is grep<|cyore|>grep searches for text inside files. …<|end|>
//
// The forward pass (design.md, decision 2), for token ids x₁…x_T:
//
//   h⁰_t = E[x_t] + P[t]                          token embedding + learned position embedding
//   hˡ   = block(hˡ⁻¹)  for l = 1…L               pre-norm: x + Attn(LN(x)), then x + MLP(LN(x))
//   Attn: A_ij = softmax_j(Q_i·K_j / √d_head + M_ij),  M_ij = −∞ when j > i (the causal mask)
//   logits_t = LN(hᴸ_t) · Eᵀ                       the output head re-uses E ("weight tying")
//
// and training minimises the cross-entropy of the next token, counted only where Cyore is
// speaking (`loss` below). Burn's `TransformerEncoder` with `norm_first` is exactly the stack of
// pre-norm blocks; the causal mask is what turns it from an encoder into a GPT.

use std::collections::BTreeMap;
use std::path::Path;

use burn::module::{Param, Quantizer};
use burn::nn::attention::generate_autoregressive_mask;
use burn::nn::transformer::{
    TransformerEncoder, TransformerEncoderConfig, TransformerEncoderInput,
};
use burn::nn::{Embedding, EmbeddingConfig, Initializer, LayerNorm, LayerNormConfig};
use burn::prelude::*;
use burn::store::{BurnpackStore, ModuleSnapshot};
use burn::tensor::activation::{log_softmax, softmax};
use burn::tensor::quantization::{Calibration, QuantValue};
use dataset::template::Template;
use dataset::tokenize::tokenize;
use serde::{Deserialize, Serialize};

use crate::bpe::{self, Bpe};
use crate::data::{Example, IntentInfo};
use crate::predict::{Prediction, UNKNOWN};
use crate::random::Rng;

pub const MODEL_FILE: &str = "model.bpk";
pub const MODEL_Q8_FILE: &str = "model-q8.bpk";
pub const META_FILE: &str = "meta.json";
pub const TOKENIZER_FILE: &str = "tokenizer.json";

/// A reply stops at `<|end|>` or after this many new tokens.
pub const MAX_NEW_TOKENS: usize = 960;

// ---------------------------------------------------------------------------------------------
// The network.

/// Sizes needed to rebuild the network before loading saved weights.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GptConfig {
    pub vocab_size: usize,
    pub d_model: usize,
    pub n_heads: usize,
    pub n_layers: usize,
    /// Hidden size of each block's MLP (4·d, as in GPT-2).
    pub d_ff: usize,
    /// The longest sequence the model can read (positions 0…context−1).
    pub context: usize,
    pub dropout: f64,
}

impl GptConfig {
    fn sized(vocab_size: usize, d_model: usize, n_layers: usize, context: usize) -> Self {
        GptConfig {
            vocab_size,
            d_model,
            n_heads: 4,
            n_layers,
            d_ff: 4 * d_model,
            context,
            dropout: 0.1,
        }
    }

    /// For tests: a few thousand weights.
    pub fn tiny(vocab_size: usize) -> Self {
        GptConfig {
            n_heads: 2,
            dropout: 0.0,
            ..Self::sized(vocab_size, 8, 1, 32)
        }
    }

    /// The default (design.md, decision 3): ≈2.4M weights with a 2,048-token vocabulary. The
    /// context was 512 tokens because command output is long (every digit is a token): at 256,
    /// 11% of the development transcripts did not fit, at 512 about 3%. It is 1,024 since
    /// add-rust-knowledge: a Rust example (explanation + code) is 500–650 tokens, code being
    /// about 2 bytes per token.
    pub fn small(vocab_size: usize) -> Self {
        Self::sized(vocab_size, 192, 4, 1024)
    }

    /// ≈5.3M weights; used only if it earns its extra 3 MB on dev.
    pub fn base(vocab_size: usize) -> Self {
        Self::sized(vocab_size, 256, 6, 1024)
    }

    pub fn by_name(name: &str, vocab_size: usize) -> Option<Self> {
        match name {
            "tiny" => Some(Self::tiny(vocab_size)),
            "small" => Some(Self::small(vocab_size)),
            "base" => Some(Self::base(vocab_size)),
            _ => None,
        }
    }

    /// How many weights the network has: embeddings (the head is tied, so it adds none) plus,
    /// per block, attention (4·d² + 4·d), the MLP (2·d·d_ff + d_ff + d) and two layer norms
    /// (4·d), plus the final layer norm.
    pub fn parameters(&self) -> usize {
        let d = self.d_model;
        let block = 4 * d * d + 4 * d + 2 * d * self.d_ff + self.d_ff + d + 4 * d;
        self.vocab_size * d + self.context * d + self.n_layers * block + 2 * d
    }
}

#[derive(Module, Debug)]
pub struct Gpt {
    /// E: one d-number vector per token. Also the output head (tied).
    token_embed: Embedding,
    /// P: one learned vector per position.
    position_embed: Embedding,
    blocks: TransformerEncoder,
    final_norm: LayerNorm,
}

impl Gpt {
    pub fn new(c: &GptConfig, device: &Device) -> Self {
        // Small starting embeddings (σ = 0.02, as GPT-2). Burn's default N(0, 1) would make the
        // tied head's first logits ~√d ≈ 14 in size, and training would start far from sane.
        let small = Initializer::Normal {
            mean: 0.0,
            std: 0.02,
        };
        Gpt {
            token_embed: EmbeddingConfig::new(c.vocab_size, c.d_model)
                .with_initializer(small.clone())
                .init(device),
            position_embed: EmbeddingConfig::new(c.context, c.d_model)
                .with_initializer(small)
                .init(device),
            blocks: TransformerEncoderConfig::new(c.d_model, c.d_ff, c.n_heads, c.n_layers)
                .with_dropout(c.dropout)
                .with_norm_first(true)
                .init(device),
            final_norm: LayerNormConfig::new(c.d_model).init(device),
        }
    }

    /// h⁰ = E[x] + P[0…t−1], for ids [b, t].
    fn embed(&self, ids: Tensor<2, Int>) -> Tensor<3> {
        let [b, t] = ids.dims();
        let device = ids.device();
        let positions = Tensor::<1, Int>::arange(0..t as i64, &device)
            .reshape([1, t])
            .repeat_dim(0, b);
        self.token_embed.forward(ids) + self.position_embed.forward(positions)
    }

    /// The tied head: logits = LN(h) · Eᵀ, [b, t, d] → [b, t, V].
    fn head(&self, h: Tensor<3>) -> Tensor<3> {
        let [b, t, d] = h.dims();
        let e = self.token_embed.weight.val(); // [V, d]
        let v = e.dims()[0];
        self.final_norm
            .forward(h)
            .reshape([b * t, d])
            .matmul(e.transpose())
            .reshape([b, t, v])
    }

    /// The weight matrices the gradient check probes (tests/gpt_gradient_check.rs): the token
    /// embedding (which is also the output head), and the first block's query projection and
    /// MLP output layer.
    pub fn probe_weights(&mut self) -> [(&'static str, &mut Param<Tensor<2>>); 3] {
        let layer = &mut self.blocks.layers[0];
        [
            ("embedding", &mut self.token_embed.weight),
            ("query", &mut layer.mha.query.weight),
            ("mlp out", &mut layer.pwff.linear_outer.weight),
        ]
    }

    /// ids [b, t] → next-token scores [b, t, V]. Position i sees only positions ≤ i.
    pub fn forward(&self, ids: Tensor<2, Int>) -> Tensor<3> {
        let [b, t] = ids.dims();
        let x = self.embed(ids);
        let mask = generate_autoregressive_mask(b, t, &x.device());
        let h = self
            .blocks
            .forward(TransformerEncoderInput::new(x).mask_attn(mask));
        self.head(h)
    }

    /// The masked next-token loss (design.md):
    ///   𝓛 = − Σ_t m_t · log p(x_{t+1} | x_≤t) / Σ_t m_t
    /// `inputs` [b, t] are tokens 0…T−1, `targets` [b, t] tokens 1…T, and `weights` [b, t] is
    /// 1 where the target is Cyore's (and not padding), else 0.
    pub fn loss(
        &self,
        inputs: Tensor<2, Int>,
        targets: Tensor<2, Int>,
        weights: Tensor<2>,
    ) -> Tensor<1> {
        let [b, t] = inputs.dims();
        let logits = self.forward(inputs);
        let v = logits.dims()[2];
        // log p of every token, then pick out the target's: gather along the vocabulary.
        let log_p = log_softmax(logits.reshape([b * t, v]), 1);
        let picked = log_p.gather(1, targets.reshape([b * t, 1])); // [b·t, 1]
        let weights = weights.reshape([b * t, 1]);
        let count = weights.clone().sum().clamp_min(1.0);
        (picked * weights).sum().neg().div(count)
    }
}

// ---------------------------------------------------------------------------------------------
// Turning transcripts into training rows.

/// One transcript as ids, and which tokens Cyore wrote (those are the ones the loss counts).
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub ids: Vec<u32>,
    /// `spoken[i]` is true when token i is part of Cyore's reply: after `<|cyore|>`, up to and
    /// including `<|end|>`. The user's words and command output are never targets, so the model
    /// spends its few weights on answering, and never learns to invent outputs.
    pub spoken: Vec<bool>,
}

pub fn encode_row(tokenizer: &Bpe, transcript: &str) -> Result<Row, String> {
    let ids = tokenizer.encode(transcript);
    let special = |name| {
        tokenizer
            .special_id(name)
            .ok_or_else(|| format!("tokenizer has no {name}"))
    };
    let (cyore, end, user, output) = (
        special(bpe::CYORE)?,
        special(bpe::END)?,
        special(bpe::USER)?,
        special(bpe::OUTPUT)?,
    );
    let mut spoken = Vec::with_capacity(ids.len());
    let mut speaking = false;
    for &id in &ids {
        if id == cyore {
            spoken.push(false);
            speaking = true;
        } else if id == end {
            spoken.push(speaking);
            speaking = false;
        } else {
            if id == user || id == output {
                speaking = false;
            }
            spoken.push(speaking);
        }
    }
    Ok(Row { ids, spoken })
}

/// Split a corpus file into transcripts: one per line, with `\n` inside a transcript (command
/// output has several lines) written as the two characters `\` `n`, and `\\` for a backslash.
pub fn read_transcripts(text: &str) -> Vec<String> {
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(unescape_line)
        .collect()
}

pub fn unescape_line(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------
// Prompts and replies.

/// The prompt for a request: the model continues it with Cyore's reply.
pub fn request_prompt(request: &str) -> String {
    format!("{}{}{}", bpe::USER, request.trim(), bpe::CYORE)
}

/// One earlier turn of a conversation: the request and Cyore's reply in the model's own form
/// (words, `<|cmd|>…<|/cmd|>`, a plan's `<|step|>`s), as in a training transcript.
#[derive(Debug, Clone, PartialEq)]
pub struct Turn {
    pub request: String,
    pub reply: String,
}

/// The prompt for `request` with as many of the newest earlier `turns` (oldest first) as fit in
/// `budget` tokens, whole turns only, the oldest dropped first (add-conversation-context).
/// Returns the prompt and how many turns it holds.
pub fn conversation_prompt(
    tokenizer: &Bpe,
    turns: &[Turn],
    request: &str,
    budget: usize,
) -> (String, usize) {
    let current = request_prompt(request);
    let mut used = tokenizer.encode(&current).len();
    let mut kept: Vec<String> = Vec::new();
    for turn in turns.iter().rev() {
        let text = format!(
            "{}{}{}{}{}",
            bpe::USER,
            turn.request.trim(),
            bpe::CYORE,
            turn.reply.trim(),
            bpe::END
        );
        let cost = tokenizer.encode(&text).len();
        if used + cost > budget {
            break;
        }
        used += cost;
        kept.push(text);
    }
    let count = kept.len();
    kept.reverse();
    kept.push(current);
    (kept.concat(), count)
}

/// The prompt for "what does this mean?" after `command` printed `output`. The output is cut to
/// its first lines so the whole prompt fits in `budget` tokens (the start of an output (headers,
/// the first rows) is what explanations need most).
pub fn explain_prompt(
    tokenizer: &Bpe,
    command: &str,
    output: &str,
    question: &str,
    budget: usize,
) -> String {
    let build = |out: &str| {
        format!(
            "{}$ {command}\n{out}{}{}{}",
            bpe::OUTPUT,
            bpe::USER,
            question.trim(),
            bpe::CYORE
        )
    };
    let lines: Vec<&str> = output.trim_end().lines().collect();
    let mut keep = lines.len();
    loop {
        let prompt = build(&lines[..keep].join("\n"));
        if keep == 0 || tokenizer.encode(&prompt).len() <= budget {
            return prompt;
        }
        keep -= 1;
    }
}

/// What Cyore said, split into its parts.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Reply {
    /// The words, without the commands (may be empty).
    pub text: String,
    /// Every `<|cmd|>…<|/cmd|>` in order. These are the only text that can become commands.
    pub commands: Vec<String>,
    /// True when the commands are a plan (`<|step|>`), not one answer.
    pub plan: bool,
    /// True when `<|end|>` was reached (else the reply was cut at `MAX_NEW_TOKENS`).
    pub finished: bool,
    /// How sure the model was of the whole reply: the geometric mean of the probabilities of
    /// its tokens (0 until a reply is generated). A tiny model writing words it does not know
    /// drifts into unlikely tokens, so a low value marks an answer not worth showing.
    pub sureness: f32,
}

/// The geometric mean of the probabilities of the generated tokens (0 for none).
pub fn sureness(generated: &Generated) -> f32 {
    if generated.probs.is_empty() {
        return 0.0;
    }
    let mean_log = generated
        .probs
        .iter()
        .map(|p| p.max(1e-9).ln())
        .sum::<f32>()
        / generated.probs.len() as f32;
    mean_log.exp()
}

/// Parse generated text (everything after `<|cyore|>`).
pub fn parse_reply(generated: &str) -> Reply {
    let (body, finished) = match generated.find(bpe::END) {
        Some(at) => (&generated[..at], true),
        None => (generated, false),
    };
    let plan = body.contains(bpe::STEP);
    let mut text = String::new();
    let mut commands = Vec::new();
    let mut rest = body.replace(bpe::STEP, " ");
    while let Some(start) = rest.find(bpe::CMD) {
        text.push_str(&rest[..start]);
        let after = &rest[start + bpe::CMD.len()..];
        match after.find(bpe::CMD_END) {
            Some(stop) => {
                let command = after[..stop].trim();
                if !command.is_empty() {
                    commands.push(command.to_string());
                }
                rest = after[stop + bpe::CMD_END.len()..].to_string();
            }
            // An unclosed command is dropped: only complete ones may ever be proposed.
            None => {
                rest = String::new();
            }
        }
    }
    text.push_str(&rest);
    // Any other special-token text left over is not words.
    let mut clean = text;
    for s in bpe::SPECIALS {
        clean = clean.replace(s, " ");
    }
    // Spaces inside a line are evened out (special tokens leave gaps), but line breaks and the
    // indentation that starts a line are kept: an answer with code (add-rust-knowledge) must
    // keep its shape. Blank lines at either end go.
    let lines: Vec<String> = clean
        .lines()
        .map(|line| {
            let indent = line.len() - line.trim_start_matches(' ').len();
            let words = line.split_whitespace().collect::<Vec<_>>().join(" ");
            if words.is_empty() {
                String::new()
            } else {
                format!("{}{words}", " ".repeat(indent))
            }
        })
        .collect();
    let text = lines.join("\n");
    let text = text.trim_matches('\n');
    // The first line's indent is a gap left by a special token, not code.
    let text = text
        .strip_prefix(' ')
        .map_or(text, |t| t.trim_start_matches(' '));
    Reply {
        text: text.to_string(),
        commands,
        plan,
        finished,
        sureness: 0.0,
    }
}

// ---------------------------------------------------------------------------------------------
// Generation.

/// How to choose each next token.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sampling {
    /// 0 = greedy (always the most likely token: same input, same reply).
    pub temperature: f32,
    /// With temperature > 0: choose only among the k most likely tokens (0 = all).
    pub top_k: usize,
    pub seed: u64,
    /// Copy guide strength (`CopyGuide`): inside a command, a token that spells on a word of the
    /// request has its probability multiplied by e^copy_boost before the choice. 0 = off.
    pub copy_boost: f32,
}

/// Give a conversation-trained model the earlier turns? Off (improve-name-copying): on the dev
/// conversations, a request after an unrelated turn was right 37.7% of the time against 73.8%
/// alone, so earlier turns still do more harm than good. Turn on when `intent eval-gpt` shows
/// chains close to single requests. A release trains its own model, so this is in code, not in
/// one model's meta.json.
pub const CONVERSATION_CONTEXT: bool = false;

/// The copy boost Cyore uses, chosen on the development set (improve-name-copying).
pub const COPY_BOOST: f32 = 6.0;

impl Default for Sampling {
    fn default() -> Self {
        Sampling {
            temperature: 0.0,
            top_k: 0,
            seed: 42,
            copy_boost: COPY_BOOST,
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The copy guide (improve-name-copying).
//
// A tiny model knows which command a request wants long before it can spell a name it has
// never seen: asked "repeat that for Breagroumea.go" it wrote `readelf -h Zagrea.go`, the right
// command with a garbled name. Bigger models learn to copy; pointer networks add a copy
// mechanism to the model. Cyore does the cheap version at decoding time: inside a command,
// every token that would spell on a *name* in the current request (starting it, or continuing
// the part already written) gets its probability multiplied by e^boost, and the probabilities
// are renormalised. A name is a request word that is not one of the plain request words the
// model was trained on (`GptMeta::words`): "lib.rs" in "open up lib.rs so I can read it", not
// "so". The model still decides: a program name or an option it is sure of is not overruled,
// but between "Zag" and "Bre" the request breaks the tie. Earlier turns are not copied from: in
// a follow-up the new name must win.

/// The tokens a command may copy from: the names in the current request.
pub struct CopyGuide<'a> {
    /// Every token's bytes; special tokens are empty (never boosted).
    tokens: &'a [Vec<u8>],
    /// The request's names, without quotes, brackets or trailing punctuation.
    words: Vec<&'a [u8]>,
    cmd: u32,
    cmd_end: u32,
    /// e^copy_boost.
    factor: f32,
}

/// Where a word ends inside a command (`--name="x`: the word after `=` or a quote is `x`).
fn is_command_delimiter(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'"' | b'\'' | b'=')
}

impl<'a> CopyGuide<'a> {
    /// `known`: the plain request words, lowercase and sorted (`GptMeta::words`); a request
    /// word among them is not a name and is not copied. Empty: every word may be copied.
    pub fn new(
        tokens: &'a [Vec<u8>],
        request: &'a str,
        known: &[String],
        cmd: u32,
        cmd_end: u32,
        boost: f32,
    ) -> Self {
        let mut words: Vec<&[u8]> = Vec::new();
        for w in request.split_whitespace() {
            let plain = w
                .trim_matches(|c: char| !c.is_alphanumeric())
                .to_lowercase();
            if known.binary_search(&plain).is_ok() {
                continue;
            }
            // Quotes and brackets around a name, and the sentence's own punctuation after it
            // ("~/notes?", "lib.rs."), are not part of it.
            let bare = w
                .trim_start_matches(['"', '\'', '(', '[', '`'])
                .trim_end_matches(['"', '\'', ')', ']', '`', '?', '!', ',', '.', ';', ':']);
            if !bare.is_empty() {
                words.push(bare.as_bytes());
            }
        }
        CopyGuide {
            tokens,
            words,
            cmd,
            cmd_end,
            factor: boost.exp(),
        }
    }

    /// The word being written in the command so far, and whether it is the first (the
    /// program); `None` outside a command.
    fn word_so_far(&self, generated: &[u32]) -> Option<(Vec<u8>, bool)> {
        let open = generated.iter().rposition(|&t| t == self.cmd)?;
        if generated[open..].contains(&self.cmd_end) {
            return None;
        }
        let written: Vec<u8> = generated[open + 1..]
            .iter()
            .flat_map(|&t| self.tokens.get(t as usize).cloned().unwrap_or_default())
            .collect();
        // The word being written: what follows the last delimiter.
        match written.iter().rposition(|&b| is_command_delimiter(b)) {
            Some(i) => Some((written[i + 1..].to_vec(), false)),
            None => Some((written, true)),
        }
    }

    /// The tokens to boost after `generated`: none outside a command; inside one, the tokens
    /// that start a name (" Bre", or "Bre" right after a delimiter) or continue the word being
    /// written while it still spells a name.
    pub fn candidates(&self, generated: &[u32]) -> Vec<usize> {
        let Some((word, _)) = self.word_so_far(generated) else {
            return Vec::new();
        };
        let spells = |piece: &[u8]| self.words.iter().any(|w| w.starts_with(piece));
        // Halfway through copying a name ("Bre" of "Breagroumea"), a new word is not boosted:
        // it would cut the name short.
        let halfway = self.halfway(&word);
        let mut out = Vec::new();
        for (id, bytes) in self.tokens.iter().enumerate() {
            let Some(&first) = bytes.first() else {
                continue;
            };
            let boosted = if first == b' ' {
                // A space ends the word being written and starts a new one.
                !halfway && bytes.len() > 1 && spells(&bytes[1..])
            } else {
                let mut piece = word.clone();
                piece.extend_from_slice(bytes);
                spells(&piece)
            };
            if boosted {
                out.push(id);
            }
        }
        out
    }

    /// `word` is the start of a name, not all of it.
    fn halfway(&self, word: &[u8]) -> bool {
        !word.is_empty()
            && self
                .words
                .iter()
                .any(|w| w.len() > word.len() && w.starts_with(word))
    }

    /// The copy lock: once a name is being copied, it is copied to the letter. Halfway through
    /// one, only tokens that go on spelling a name may follow ("hiwat-chi" must go on with
    /// "thou", not stop or turn into ".pdf"); once a whole name is written, only the end of the
    /// word may follow (a delimiter, `/`, or a special token: `CVE-2025-25351`, not
    /// `CVE-2025-253515`). The program name and options are never locked, so `cat` is not pulled
    /// into a name "catalog.txt". `None` when nothing is locked, else which tokens may follow.
    pub fn lock(&self, generated: &[u32]) -> Option<Vec<bool>> {
        let (word, first) = self.word_so_far(generated)?;
        if first || word.is_empty() || word[0] == b'-' {
            return None;
        }
        if self.halfway(&word) {
            let mut allowed = vec![false; self.tokens.len()];
            for id in self.candidates(generated) {
                if self.tokens[id].first() != Some(&b' ') {
                    allowed[id] = true;
                }
            }
            return Some(allowed);
        }
        if self.words.contains(&word.as_slice()) {
            return Some(
                self.tokens
                    .iter()
                    .map(|b| match b.first() {
                        None => true,
                        Some(&c) => is_command_delimiter(c) || c == b'/',
                    })
                    .collect(),
            );
        }
        None
    }

    /// Boost the candidates in `p` (probabilities over the vocabulary), apply the copy lock,
    /// and renormalise. A lock that would leave no probability at all is not applied.
    pub fn apply(&self, generated: &[u32], p: &mut [f32]) {
        if self.factor == 1.0 {
            return;
        }
        for c in self.candidates(generated) {
            if let Some(x) = p.get_mut(c) {
                *x *= self.factor;
            }
        }
        if let Some(allowed) = self.lock(generated) {
            let kept: f32 = p
                .iter()
                .zip(&allowed)
                .filter(|(_, a)| **a)
                .map(|(x, _)| x)
                .sum();
            if kept > 0.0 {
                for (x, a) in p.iter_mut().zip(&allowed) {
                    if !a {
                        *x = 0.0;
                    }
                }
            }
        }
        let total: f32 = p.iter().sum();
        if total > 0.0 {
            for x in p.iter_mut() {
                *x /= total;
            }
        }
    }
}

/// The current request in a prompt: the text after the last `<|user|>`, up to `<|cyore|>`.
pub fn current_request(prompt: &str) -> &str {
    let after = prompt
        .rfind(bpe::USER)
        .map_or(prompt, |i| &prompt[i + bpe::USER.len()..]);
    after.split(bpe::CYORE).next().unwrap_or(after)
}

/// The generated tokens and the probability the model gave each of them.
#[derive(Debug, Clone, PartialEq)]
pub struct Generated {
    pub ids: Vec<u32>,
    pub probs: Vec<f32>,
    /// Generation stopped because it fell into a loop (`loop_start`); the loop is not in `ids`.
    pub looped: bool,
}

/// Where a loop at the end of `ids` starts, if there is one: the last tokens are one short piece
/// repeated over and over ("-n -n -n -n -n -n", "the folder and the folder and the folder and").
/// A tiny model with greedy decoding falls into such loops and never reaches `<|end|>`; real
/// text almost never repeats a piece of 1–12 tokens this often in a row (a piece of 1 token six
/// times, of 2 four times, of 3–12 three times).
pub fn loop_start(ids: &[u32]) -> Option<usize> {
    for piece in 1..=12 {
        let needed = match piece {
            1 => 6,
            2 => 4,
            _ => 3,
        };
        if ids.len() < piece * needed {
            continue;
        }
        let unit = &ids[ids.len() - piece..];
        let mut times = 1;
        while ids.len() >= piece * (times + 1)
            && &ids[ids.len() - piece * (times + 1)..ids.len() - piece * times] == unit
        {
            times += 1;
        }
        if times >= needed {
            return Some(ids.len() - piece * times);
        }
    }
    None
}

/// A reply whose generation looped, cut back to its last complete sentence (or line, for code):
/// what came just before the loop is usually already drifting ("… followed by the folder and
/// the folder and"). It counts as finished: what is left was said in full.
pub fn cut_loop(mut reply: Reply) -> Reply {
    let text = reply.text.trim_end();
    let end = text
        .char_indices()
        .rev()
        .find(|&(i, c)| {
            let next = text[i + c.len_utf8()..].chars().next();
            matches!(c, '.' | '!' | '?') && next.is_none_or(char::is_whitespace)
                || (c == '\n' && i > 0)
        })
        .map(|(i, c)| i + c.len_utf8());
    reply.text = match end {
        Some(end) => text[..end].trim_end().to_string(),
        None if text.is_empty() => String::new(),
        None => format!("{text}…"),
    };
    reply.finished = true;
    reply
}

fn argmax(p: &[f32]) -> usize {
    (0..p.len()).fold(0, |best, i| if p[i] > p[best] { i } else { best })
}

/// Choose a token from probabilities `p` (already softmaxed at temperature 1).
fn choose(p: &[f32], sampling: &Sampling, rng: &mut Rng) -> usize {
    if sampling.temperature <= 0.0 {
        return argmax(p);
    }
    // p^(1/T), renormalised, is softmax(logits / T).
    let mut order: Vec<usize> = (0..p.len()).collect();
    order.sort_by(|&a, &b| p[b].total_cmp(&p[a]));
    if sampling.top_k > 0 {
        order.truncate(sampling.top_k);
    }
    let weights: Vec<f64> = order
        .iter()
        .map(|&i| (p[i] as f64).powf(1.0 / sampling.temperature as f64))
        .collect();
    let total: f64 = weights.iter().sum();
    let mut x = rng.next_f64() * total;
    for (&i, w) in order.iter().zip(&weights) {
        if x < *w {
            return i;
        }
        x -= w;
    }
    order[0]
}

/// Continue `prompt` until `stop`, `max_new` tokens, or the context is full. Uses Burn's
/// autoregressive cache: each step computes the projections of the newest position only (the
/// earlier ones are kept). A prompt that leaves no room loses its oldest tokens; prompts that
/// need room for a long answer budget for it themselves (`explain_prompt`).
pub fn generate(
    model: &Gpt,
    config: &GptConfig,
    prompt: &[u32],
    stop: u32,
    max_new: usize,
    sampling: &Sampling,
) -> Generated {
    generate_with(model, config, prompt, stop, max_new, sampling, &mut |_| {
        true
    })
}

/// `generate`, calling `on_token` with everything generated so far after every new token, so a
/// caller can show the reply as it is written (streaming). Returning `false` stops generation
/// there (the user pressed Esc); the tokens so far are returned.
pub fn generate_with(
    model: &Gpt,
    config: &GptConfig,
    prompt: &[u32],
    stop: u32,
    max_new: usize,
    sampling: &Sampling,
    on_token: &mut dyn FnMut(&Generated) -> bool,
) -> Generated {
    generate_guided(
        model,
        config,
        prompt,
        stop,
        max_new,
        sampling,
        &|_, _| {},
        on_token,
    )
}

/// `generate_with`, letting `guide` change the next-token probabilities (given the tokens
/// generated so far) before each choice: the copy guide. The probability kept for a token in
/// `Generated::probs` is the guided one, the one the choice was made from.
#[allow(clippy::too_many_arguments)]
pub fn generate_guided(
    model: &Gpt,
    config: &GptConfig,
    prompt: &[u32],
    stop: u32,
    max_new: usize,
    sampling: &Sampling,
    guide: &dyn Fn(&[u32], &mut [f32]),
    on_token: &mut dyn FnMut(&Generated) -> bool,
) -> Generated {
    let device = Device::flex();
    let keep = config.context.saturating_sub(1).max(1);
    let mut ids: Vec<u32> = prompt[prompt.len().saturating_sub(keep)..].to_vec();
    let mut out = Generated {
        ids: Vec::new(),
        probs: Vec::new(),
        looped: false,
    };
    if ids.is_empty() {
        return out;
    }
    let mut rng = Rng::new(sampling.seed);
    let mut cache = model.blocks.new_autoregressive_cache();
    for _ in 0..max_new {
        let t = ids.len();
        let tensor = Tensor::<2, Int>::from_data(
            TensorData::new(ids.iter().map(|&i| i as i64).collect::<Vec<_>>(), [1, t]),
            &device,
        );
        let x = model.embed(tensor);
        let mask = generate_autoregressive_mask(1, t, &device);
        let h = model.blocks.forward_autoregressive_inference(
            TransformerEncoderInput::new(x).mask_attn(mask),
            &mut cache,
        );
        let d = h.dims()[2];
        let last = h.slice([0..1, t - 1..t, 0..d]);
        let logits = model.head(last);
        let v = logits.dims()[2];
        let mut p: Vec<f32> = softmax(logits.reshape([1, v]), 1)
            .into_data()
            .iter::<f32>()
            .collect();
        guide(&out.ids, &mut p);
        let next = choose(&p, sampling, &mut rng);
        out.ids.push(next as u32);
        out.probs.push(p[next]);
        // A loop never ends by itself: stop, and leave the loop out.
        if let Some(start) = loop_start(&out.ids) {
            out.ids.truncate(start);
            out.probs.truncate(start);
            out.looped = true;
            break;
        }
        if next as u32 == stop || ids.len() + 1 >= config.context || !on_token(&out) {
            break;
        }
        ids.push(next as u32);
    }
    out
}

// ---------------------------------------------------------------------------------------------
// A trained model, ready to answer.

/// Everything besides the weights and the tokenizer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GptMeta {
    pub config: GptConfig,
    /// The command templates, to tell which intent a generated command belongs to.
    pub intents: Vec<IntentInfo>,
    pub training: GptTrainingSummary,
    /// The plain words of the training requests (lowercase, sorted; names left out), for the
    /// agent's typo correction (use-gpt-only). The GPT itself reads bytes and needs no word list.
    /// Empty in models written before it existed: then no typo is corrected.
    #[serde(default)]
    pub words: Vec<String>,
    /// Trained on multi-turn conversations (add-conversation-context): only then is it given
    /// earlier turns before the request. False in older models, which see the request alone.
    #[serde(default)]
    pub turns: bool,
}

/// How often a word must occur in the training requests to count as known.
pub const MIN_WORD_COUNT: usize = 2;

/// The known words for typo correction: every word of the requests that is not part of a name
/// (slot tag `O`), lowercase, seen at least `min_count` times, sorted. From the command dataset,
/// not the GPT corpus, so the made-up names of names.rs never count as words.
pub fn known_words(examples: &[Example], min_count: usize) -> Vec<String> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for e in examples {
        for (token, tag) in e.tokens.iter().zip(&e.tags) {
            if tag == "O" {
                *counts.entry(token.to_lowercase()).or_insert(0) += 1;
            }
        }
    }
    counts
        .into_iter()
        .filter(|(_, c)| *c >= min_count)
        .map(|(w, _)| w)
        .collect()
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct GptTrainingSummary {
    pub seed: u64,
    pub size: String,
    pub best_epoch: usize,
    pub dev_loss: f64,
    pub train_tokens: usize,
}

pub struct GptPredictor {
    model: Gpt,
    meta: GptMeta,
    tokenizer: Bpe,
    templates: Vec<(String, Template)>,
    /// Every token's bytes, special tokens empty: for the copy guide.
    token_bytes: Vec<Vec<u8>>,
}

/// Every token's bytes for the copy guide; special tokens are left empty, never copied.
fn token_table(tokenizer: &Bpe) -> Vec<Vec<u8>> {
    let specials: Vec<u32> = bpe::SPECIALS
        .iter()
        .filter_map(|s| tokenizer.special_id(s))
        .collect();
    (0..tokenizer.vocab_size() as u32)
        .map(|id| {
            if specials.contains(&id) {
                Vec::new()
            } else {
                tokenizer.token_bytes(id)
            }
        })
        .collect()
}

fn parse_templates(intents: &[IntentInfo]) -> Result<Vec<(String, Template)>, String> {
    intents
        .iter()
        .filter_map(|i| i.command.as_deref().map(|c| (i.name.clone(), c)))
        .map(|(name, c)| Ok((name, Template::parse(c)?)))
        .collect()
}

impl GptPredictor {
    pub fn new(model: Gpt, meta: GptMeta, tokenizer: Bpe) -> Result<Self, String> {
        let templates = parse_templates(&meta.intents)?;
        let token_bytes = token_table(&tokenizer);
        Ok(GptPredictor {
            model,
            meta,
            tokenizer,
            templates,
            token_bytes,
        })
    }

    pub fn load(dir: &Path) -> Result<Self, String> {
        Self::load_file(dir, MODEL_FILE)
    }

    /// The int8 copy written by `intent quantize-gpt`.
    pub fn load_q8(dir: &Path) -> Result<Self, String> {
        Self::load_file(dir, MODEL_Q8_FILE)
    }

    fn load_file(dir: &Path, file: &str) -> Result<Self, String> {
        let read = |name: &str| {
            let path = dir.join(name);
            std::fs::read_to_string(&path).map_err(|e| match e.kind() {
                std::io::ErrorKind::NotFound => format!(
                    "{}: not found. Train the GPT first with `intent train-gpt`.",
                    path.display()
                ),
                _ => format!("{}: {e}", path.display()),
            })
        };
        let meta_json = read(META_FILE)?;
        let tokenizer_json = read(TOKENIZER_FILE)?;
        let path = dir.join(file);
        if !path.exists() {
            return Err(format!(
                "{}: not found. Train with `intent train-gpt` (and `intent quantize-gpt` for int8).",
                path.display()
            ));
        }
        Self::from_parts(
            &meta_json,
            &tokenizer_json,
            BurnpackStore::from_file(path),
            &dir.display().to_string(),
        )
    }

    /// Weights, meta and tokenizer compiled into the `cyore` binary.
    pub fn from_static(
        weights: &'static [u8],
        meta_json: &str,
        tokenizer_json: &str,
    ) -> Result<Self, String> {
        Self::from_parts(
            meta_json,
            tokenizer_json,
            BurnpackStore::from_static(weights),
            "embedded GPT",
        )
    }

    fn from_parts(
        meta_json: &str,
        tokenizer_json: &str,
        mut store: BurnpackStore,
        origin: &str,
    ) -> Result<Self, String> {
        let meta: GptMeta =
            serde_json::from_str(meta_json).map_err(|e| format!("{origin}: {e}"))?;
        let tokenizer = Bpe::from_json(tokenizer_json).map_err(|e| format!("{origin}: {e}"))?;
        if tokenizer.vocab_size() != meta.config.vocab_size {
            return Err(format!(
                "{origin}: the tokenizer has {} tokens but the model expects {}",
                tokenizer.vocab_size(),
                meta.config.vocab_size
            ));
        }
        let device = Device::flex();
        let mut model = Gpt::new(&meta.config, &device);
        model
            .load_from(&mut store)
            .map_err(|e| format!("{origin}: could not load weights: {e:?}"))?;
        Self::new(model, meta, tokenizer)
    }

    pub fn save(&self, dir: &Path) -> Result<(), String> {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("could not create {}: {e}", dir.display()))?;
        self.save_weights(&dir.join(MODEL_FILE))?;
        self.tokenizer.save(&dir.join(TOKENIZER_FILE))?;
        let json = serde_json::to_string_pretty(&self.meta).map_err(|e| e.to_string())?;
        let tmp = dir.join(format!("{META_FILE}.tmp"));
        std::fs::write(&tmp, json + "\n")
            .and_then(|_| std::fs::rename(&tmp, dir.join(META_FILE)))
            .map_err(|e| format!("could not write {}: {e}", dir.join(META_FILE).display()))
    }

    fn save_weights(&self, path: &Path) -> Result<(), String> {
        let mut store = BurnpackStore::from_file(path).overwrite(true);
        self.model
            .clone()
            .save_into(&mut store)
            .map_err(|e| format!("could not save {}: {e:?}", path.display()))
    }

    /// An int8 copy: one byte per weight, one scale per tensor (s = max|w| / 127), as for the
    /// other brains.
    pub fn quantized(&self) -> Self {
        let device = Device::flex();
        let scheme = device
            .settings()
            .quantization
            .scheme
            .with_value(QuantValue::Q8S);
        let mut quantizer = Quantizer::new(Calibration::MinMax, scheme);
        GptPredictor {
            model: self.model.clone().quantize_weights(&mut quantizer),
            meta: self.meta.clone(),
            tokenizer: self.tokenizer.clone(),
            templates: self.templates.clone(),
            token_bytes: self.token_bytes.clone(),
        }
    }

    /// Save the weights only, as `model-q8.bpk`, next to an existing meta and tokenizer.
    pub fn save_q8(&self, dir: &Path) -> Result<(), String> {
        self.save_weights(&dir.join(MODEL_Q8_FILE))
    }

    /// The same model with this word list in its meta (see `GptMeta::words`).
    pub fn with_words(mut self, words: Vec<String>) -> Self {
        self.meta.words = words;
        self
    }

    /// The known words for typo correction.
    pub fn words(&self) -> &[String] {
        &self.meta.words
    }

    pub fn meta(&self) -> &GptMeta {
        &self.meta
    }

    pub fn tokenizer(&self) -> &Bpe {
        &self.tokenizer
    }

    pub fn model(&self) -> &Gpt {
        &self.model
    }

    /// Continue any prompt; returns the generated text (with special tokens) and its tokens.
    pub fn continue_prompt(&self, prompt: &str, sampling: &Sampling) -> (String, Generated) {
        self.continue_prompt_with(prompt, sampling, &mut |_| true)
    }

    /// `continue_prompt`, calling `on_text` with the text generated so far after every token
    /// (`false` stops). Byte-level tokens can end inside a multi-byte character: such a step is
    /// skipped until the character is complete, so `on_text` never sees a broken character.
    pub fn continue_prompt_with(
        &self,
        prompt: &str,
        sampling: &Sampling,
        on_text: &mut dyn FnMut(&str) -> bool,
    ) -> (String, Generated) {
        let ids = self.tokenizer.encode(prompt);
        let stop = self.tokenizer.special_id(bpe::END).unwrap_or(0);
        let special = |name| self.tokenizer.special_id(name).unwrap_or(u32::MAX);
        let copy = CopyGuide::new(
            &self.token_bytes,
            current_request(prompt),
            &self.meta.words,
            special(bpe::CMD),
            special(bpe::CMD_END),
            sampling.copy_boost,
        );
        let generated = generate_guided(
            &self.model,
            &self.meta.config,
            &ids,
            stop,
            MAX_NEW_TOKENS,
            sampling,
            &|so_far, p| copy.apply(so_far, p),
            &mut |so_far| {
                let text = self.tokenizer.decode(&so_far.ids);
                text.ends_with('\u{fffd}') || on_text(&text)
            },
        );
        (self.tokenizer.decode(&generated.ids), generated)
    }

    /// Cyore's reply to a request, and how sure the model was of its first command: the
    /// geometric mean of the probabilities of the tokens from `<|cmd|>` to `<|/cmd|>`
    /// (1.0 when there is no command).
    pub fn reply(&self, request: &str, sampling: &Sampling) -> (Reply, f32) {
        let (_, reply, confidence) = self.reply_with_text(request, sampling);
        (reply, confidence)
    }

    /// Like `reply`, also returning the raw generated text (special tokens included).
    pub fn reply_with_text(&self, request: &str, sampling: &Sampling) -> (String, Reply, f32) {
        self.reply_streaming(request, sampling, &mut |_| true)
    }

    /// `reply_with_text`, calling `on_reply` with the reply as parsed so far after every token
    /// (`false` stops: the reply comes back unfinished). Shows words as they are written.
    pub fn reply_streaming(
        &self,
        request: &str,
        sampling: &Sampling,
        on_reply: &mut dyn FnMut(&Reply) -> bool,
    ) -> (String, Reply, f32) {
        self.reply_to_prompt(&request_prompt(request), sampling, on_reply)
    }

    /// Is this model given the earlier turns? Only when it was trained on conversations and
    /// `CONVERSATION_CONTEXT` is on.
    pub fn uses_turns(&self) -> bool {
        CONVERSATION_CONTEXT && self.meta.turns
    }

    /// The prompt this model gets for `request` after the earlier `turns`, and how many turns
    /// it holds: the newest turns that fit in half the context (the other half is room for the
    /// answer), or the request alone (`uses_turns`).
    pub fn context_prompt(&self, turns: &[Turn], request: &str) -> (String, usize) {
        if !self.uses_turns() || turns.is_empty() {
            return (request_prompt(request), 0);
        }
        conversation_prompt(
            &self.tokenizer,
            turns,
            request,
            self.meta.config.context / 2,
        )
    }

    /// How many tokens of the model's context `prompt` takes, and the context size.
    pub fn context_use(&self, prompt: &str) -> (usize, usize) {
        (
            self.tokenizer.encode(prompt).len(),
            self.meta.config.context,
        )
    }

    /// `reply_streaming` in a conversation: the earlier `turns` go before the request
    /// (`context_prompt`).
    pub fn reply_in_context_streaming(
        &self,
        turns: &[Turn],
        request: &str,
        sampling: &Sampling,
        on_reply: &mut dyn FnMut(&Reply) -> bool,
    ) -> (String, Reply, f32) {
        let (prompt, _) = self.context_prompt(turns, request);
        self.reply_to_prompt(&prompt, sampling, on_reply)
    }

    fn reply_to_prompt(
        &self,
        prompt: &str,
        sampling: &Sampling,
        on_reply: &mut dyn FnMut(&Reply) -> bool,
    ) -> (String, Reply, f32) {
        let (text, generated) = self.continue_prompt_with(prompt, sampling, &mut |so_far| {
            on_reply(&parse_reply(so_far))
        });
        let mut reply = parse_reply(&text);
        if generated.looped {
            reply = cut_loop(reply);
        }
        reply.sureness = sureness(&generated);
        (text, reply, self.command_confidence(&generated))
    }

    /// Explain `output` (what `command` printed) in answer to `question`.
    pub fn explain(&self, command: &str, output: &str, question: &str) -> Reply {
        self.explain_streaming(command, output, question, &mut |_| true)
    }

    /// `explain`, calling `on_reply` with the explanation so far after every token (`false`
    /// stops).
    pub fn explain_streaming(
        &self,
        command: &str,
        output: &str,
        question: &str,
        on_reply: &mut dyn FnMut(&Reply) -> bool,
    ) -> Reply {
        let budget = self.meta.config.context.saturating_sub(MAX_NEW_TOKENS / 2);
        let prompt = explain_prompt(&self.tokenizer, command, output, question, budget);
        let (text, generated) =
            self.continue_prompt_with(&prompt, &Sampling::default(), &mut |so_far| {
                on_reply(&parse_reply(so_far))
            });
        let mut reply = parse_reply(&text);
        if generated.looped {
            reply = cut_loop(reply);
        }
        reply.sureness = sureness(&generated);
        reply
    }

    fn command_confidence(&self, generated: &Generated) -> f32 {
        let (Some(open), Some(close)) = (
            self.tokenizer.special_id(bpe::CMD),
            self.tokenizer.special_id(bpe::CMD_END),
        ) else {
            return 0.0;
        };
        let Some(start) = generated.ids.iter().position(|&i| i == open) else {
            return 1.0;
        };
        let end = generated.ids[start..]
            .iter()
            .position(|&i| i == close)
            .map_or(generated.ids.len(), |e| start + e + 1);
        let probs = &generated.probs[start..end];
        let mean_log = probs.iter().map(|p| p.max(1e-9).ln()).sum::<f32>() / probs.len() as f32;
        mean_log.exp()
    }

    /// The intent and slot values a command belongs to (its template), if any.
    pub fn match_command(&self, command: &str) -> Option<(String, BTreeMap<String, String>)> {
        self.templates
            .iter()
            .find_map(|(name, t)| t.matches(command).map(|slots| (name.clone(), slots)))
    }

    /// A `Prediction`, like the other brains give, from the reply's first command. A reply in
    /// words only has no command and says so in `reason`.
    pub fn to_prediction(
        &self,
        request: &str,
        reply: &Reply,
        confidence: f32,
        threshold: f32,
    ) -> Prediction {
        let tokens = tokenize(request);
        let first = reply.commands.first();
        let matched = first.and_then(|c| self.match_command(c));
        let (intent, slots) = match (first, matched) {
            (None, _) => (UNKNOWN.to_string(), BTreeMap::new()),
            (Some(_), Some((intent, slots))) => (intent, slots),
            (Some(c), None) => (format!("<new: {c}>"), BTreeMap::new()),
        };
        // Tags for the shared metrics: a request word that is a slot value is B-<slot>.
        let tags = tokens
            .iter()
            .map(|t| {
                slots
                    .iter()
                    .find(|(_, v)| *v == t)
                    .map_or("O".to_string(), |(k, _)| format!("B-{k}"))
            })
            .collect();
        let (command, reason) = match first {
            None if !reply.finished => (None, Some("the model wrote no valid reply".to_string())),
            None => (None, Some("this request is not supported".to_string())),
            Some(_) if confidence < threshold => (
                None,
                Some(format!("not sure (top guesses: {intent} {confidence:.2})")),
            ),
            Some(c) => (Some(c.clone()), None),
        };
        Prediction {
            tokens,
            tags,
            top: vec![(intent.clone(), confidence)],
            intent,
            confidence,
            slots,
            command,
            reason,
        }
    }

    pub fn predict(&self, request: &str, threshold: f32) -> Prediction {
        self.predict_with(request, threshold, &Sampling::default())
    }

    pub fn predict_with(&self, request: &str, threshold: f32, sampling: &Sampling) -> Prediction {
        let (reply, confidence) = self.reply(request, sampling);
        self.to_prediction(request, &reply, confidence, threshold)
    }

    pub fn predict_examples(&self, examples: &[Example]) -> Vec<Prediction> {
        self.predict_examples_with(examples, &Sampling::default())
    }

    /// `predict_examples` with other sampling (`intent eval-gpt --copy-boost B`).
    pub fn predict_examples_with(
        &self,
        examples: &[Example],
        sampling: &Sampling,
    ) -> Vec<Prediction> {
        examples
            .iter()
            .map(|e| self.predict_with(&e.text, 0.0, sampling))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_known_words_skip_names_and_rare_words() {
        let ex = |tokens: &[&str], tags: &[&str]| Example {
            text: tokens.join(" "),
            tokens: tokens.iter().map(|t| t.to_string()).collect(),
            tags: tags.iter().map(|t| t.to_string()).collect(),
            intent: "list_files".into(),
            slots: BTreeMap::new(),
            command: None,
        };
        let examples = [
            ex(
                &["Show", "the", "files", "in", "src"],
                &["O", "O", "O", "O", "B-dir"],
            ),
            ex(&["show", "files", "in", "docs"], &["O", "O", "O", "B-dir"]),
        ];
        // "src" and "docs" are names; "the" occurs once; the rest twice (case ignored).
        assert_eq!(known_words(&examples, 2), ["files", "in", "show"]);
        assert_eq!(known_words(&examples, 1), ["files", "in", "show", "the"]);
    }

    fn ints(values: &[i64], shape: [usize; 2], device: &Device) -> Tensor<2, Int> {
        Tensor::from_data(TensorData::new(values.to_vec(), shape), device)
    }

    fn floats(t: Tensor<3>) -> Vec<f32> {
        t.into_data().iter::<f32>().collect()
    }

    #[test]
    fn test_small_has_at_most_three_million_weights() {
        let c = GptConfig::small(2048);
        assert!(c.parameters() <= 3_000_000, "{}", c.parameters());
        assert!(c.parameters() > 1_500_000, "{}", c.parameters());
        // The formula agrees with what Burn actually allocates.
        let tiny = GptConfig::tiny(300);
        let model = Gpt::new(&tiny, &Device::flex());
        assert_eq!(model.num_params(), tiny.parameters());
    }

    #[test]
    fn test_shapes() {
        let device = Device::flex();
        let model = Gpt::new(&GptConfig::tiny(50), &device);
        let out = model.forward(ints(&[1, 2, 3, 4, 5, 6], [2, 3], &device));
        assert_eq!(out.dims(), [2, 3, 50]);
    }

    /// Changing token t+1 must not change the scores at positions ≤ t.
    #[test]
    fn test_future_tokens_do_not_leak() {
        let device = Device::flex();
        let model = Gpt::new(&GptConfig::tiny(50), &device);
        let a = floats(model.forward(ints(&[3, 7, 9, 11], [1, 4], &device)));
        let b = floats(model.forward(ints(&[3, 7, 20, 42], [1, 4], &device)));
        let v = 50;
        for i in 0..2 * v {
            assert!((a[i] - b[i]).abs() < 1e-5, "position {} changed", i / v);
        }
        assert!((2 * v..3 * v).any(|i| (a[i] - b[i]).abs() > 1e-5));
    }

    /// The loss only counts weighted targets: changing a target whose weight is 0 changes nothing.
    #[test]
    fn test_loss_ignores_unweighted_targets() {
        let device = Device::flex();
        let model = Gpt::new(&GptConfig::tiny(50), &device);
        let inputs = ints(&[1, 2, 3, 4], [1, 4], &device);
        let weights = Tensor::<2>::from_data(
            TensorData::new(vec![0.0f32, 1.0, 1.0, 0.0], [1, 4]),
            &device,
        );
        let loss = |targets: &[i64]| -> f32 {
            model
                .loss(
                    inputs.clone(),
                    ints(targets, [1, 4], &device),
                    weights.clone(),
                )
                .into_scalar::<f32>()
        };
        let a = loss(&[2, 3, 4, 5]);
        assert!((a - loss(&[9, 3, 4, 33])).abs() < 1e-6);
        assert!((a - loss(&[2, 30, 4, 5])).abs() > 1e-4);
        // With uniform-ish scores the loss starts near ln V.
        assert!((a - 50f32.ln()).abs() < 0.5, "{a}");
    }

    // The gradient check lives in tests/gpt_gradient_check.rs: it needs f64, and the device's
    // number type can only be set once per process.

    /// Generation with Burn's cache gives the same scores as a full forward pass.
    #[test]
    fn test_cached_generation_matches_full_forward() {
        let device = Device::flex();
        device.seed(3);
        let config = GptConfig::tiny(40);
        let model = Gpt::new(&config, &device);
        let prompt = [1u32, 5, 9];
        let g = generate(&model, &config, &prompt, 0, 6, &Sampling::default());
        let mut ids = prompt.to_vec();
        for (&next, &prob) in g.ids.iter().zip(&g.probs) {
            let t = ids.len();
            let all: Vec<i64> = ids.iter().map(|&i| i as i64).collect();
            let logits = model.forward(ints(&all, [1, t], &device));
            let last = logits.slice([0..1, t - 1..t, 0..40]).reshape([1, 40]);
            let p: Vec<f32> = softmax(last, 1).into_data().iter::<f32>().collect();
            assert_eq!(argmax(&p), next as usize);
            assert!((p[next as usize] - prob).abs() < 1e-5);
            ids.push(next);
        }
    }

    /// A made-up vocabulary for the copy guide: ids 0/1 are <|cmd|> and <|/cmd|> (empty).
    fn copy_vocab() -> Vec<Vec<u8>> {
        [
            "", "", "ls", " -la", " Bre", "ag", "roum", "ea", ".", "go", " Z", " src", "Bre", " ",
        ]
        .iter()
        .map(|t| t.as_bytes().to_vec())
        .collect()
    }

    #[test]
    fn test_copy_guide_spells_request_words() {
        let vocab = copy_vocab();
        let guide = CopyGuide::new(&vocab, "same thing but with Breagroumea.go", &[], 0, 1, 2.0);
        // Outside a command: nothing is boosted.
        assert!(guide.candidates(&[2]).is_empty());
        assert!(guide.candidates(&[0, 2, 1]).is_empty());
        // After `ls -la`: a new word may start with " Bre" (in the request), not " Z" or " src".
        assert_eq!(guide.candidates(&[0, 2, 3]), [4]);
        // After " Bre": "ag" continues "Breag…"; "roum" does not ("Breroum" is no word).
        assert_eq!(guide.candidates(&[0, 2, 3, 4]), [5]);
        // Deeper in: "Breagroum" + "ea", then "." then "go".
        assert_eq!(guide.candidates(&[0, 2, 3, 4, 5, 6]), [7]);
        assert_eq!(guide.candidates(&[0, 2, 3, 4, 5, 6, 7]), [8]);
        assert_eq!(guide.candidates(&[0, 2, 3, 4, 5, 6, 7, 8]), [9]);
        // A word gone wrong ("Z…") is not continued into a request word: only a new word,
        // after a space, may be boosted.
        let after_z = guide.candidates(&[0, 2, 3, 10]);
        assert!(
            after_z.iter().all(|&t| vocab[t].first() == Some(&b' ')),
            "{after_z:?}"
        );
        // After a quote a word starts without a space: `ls "` may go on with "Bre" (id 12).
        let mut quoting = vocab.clone();
        quoting.push(b" \"".to_vec()); // id 14
        let quoted = CopyGuide::new(&quoting, "find \"Breagroumea\" in src", &[], 0, 1, 2.0);
        assert!(quoted.candidates(&[0, 2, 14]).contains(&12));
        assert!(!guide.candidates(&[0, 2, 14]).contains(&12));
    }

    #[test]
    fn test_copy_guide_copies_names_not_plain_words() {
        let vocab = copy_vocab();
        let known = ["in".to_string(), "list".to_string(), "src".to_string()];
        // "src" is a plain word here: nothing in the request is a name.
        let plain = CopyGuide::new(&vocab, "list src", &known, 0, 1, 2.0);
        assert!(plain.candidates(&[0, 2, 3]).is_empty());
        // Case and punctuation do not hide a plain word ("Src?"); a name stays one.
        let named = CopyGuide::new(&vocab, "list Src? in Breagroumea.go", &known, 0, 1, 2.0);
        assert_eq!(named.candidates(&[0, 2, 3]), [4]);
    }

    #[test]
    fn test_copy_lock_finishes_names_exactly() {
        let vocab = copy_vocab();
        let guide = CopyGuide::new(&vocab, "repeat that for Breagroumea.go?", &[], 0, 1, 2.0);
        // Halfway through "Breagroumea.go": only "ag" may follow " Bre" (not <|/cmd|>, not " Z").
        let allowed = guide.lock(&[0, 2, 3, 4]).unwrap();
        let ids: Vec<usize> = (0..vocab.len()).filter(|&i| allowed[i]).collect();
        assert_eq!(ids, [5]);
        let mut p = vec![0.0f32; vocab.len()];
        p[1] = 0.9; // the model wants to stop at "Bre"
        p[5] = 0.1;
        guide.apply(&[0, 2, 3, 4], &mut p);
        assert!((p[5] - 1.0).abs() < 1e-6, "{p:?}");
        // The whole name written (without the sentence's "?"): only the end of the word.
        let whole = [0, 2, 3, 4, 5, 6, 7, 8, 9];
        let allowed = guide.lock(&whole).unwrap();
        assert!(allowed[1] && allowed[13], "<|/cmd|> and a space may follow");
        assert!(!allowed[5] && !allowed[8], "the name may not go on");
        // The program and options are never locked; outside a command, nothing is.
        let cat = CopyGuide::new(&vocab, "show lsx.txt", &[], 0, 1, 2.0);
        assert!(cat.lock(&[0, 2]).is_none());
        assert!(guide.lock(&[0, 2, 3]).is_none());
        assert!(guide.lock(&[2, 3, 4]).is_none());
        // A lock that would leave nothing (the model gave the name no chance) is not applied.
        let mut q = vec![0.0f32; vocab.len()];
        q[1] = 1.0;
        guide.apply(&[0, 2, 3, 4], &mut q);
        assert_eq!(q[1], 1.0);
    }

    #[test]
    fn test_copy_guide_boost_and_renormalise() {
        let vocab = copy_vocab();
        let guide = CopyGuide::new(&vocab, "with Breagroumea.go", &[], 0, 1, 2.0);
        let mut p = vec![0.0f32; vocab.len()];
        p[10] = 0.5; // " Z": the model's favourite
        p[4] = 0.2; // " Bre": in the request
        p[11] = 0.3;
        guide.apply(&[0, 2, 3], &mut p);
        assert!((p.iter().sum::<f32>() - 1.0).abs() < 1e-5);
        assert!(p[4] > p[10], "the request word wins the near tie: {p:?}");
        // A token the model is sure of is not overruled.
        let mut sure = vec![0.0f32; vocab.len()];
        sure[3] = 0.97;
        sure[4] = 0.03;
        guide.apply(&[0, 2], &mut sure);
        assert!(sure[3] > sure[4], "{sure:?}");
        // Boost 0 changes nothing.
        let off = CopyGuide::new(&vocab, "with Breagroumea.go", &[], 0, 1, 0.0);
        let mut q = vec![0.0f32; vocab.len()];
        q[10] = 0.5;
        q[4] = 0.5;
        off.apply(&[0, 2, 3], &mut q);
        assert_eq!((q[10], q[4]), (0.5, 0.5));
    }

    #[test]
    fn test_current_request_is_the_last_turn() {
        let prompt = "<|user|>show the files in src<|cyore|><|cmd|>ls -la src<|/cmd|><|end|>\
                      <|user|>try docs instead<|cyore|>";
        assert_eq!(current_request(prompt), "try docs instead");
        assert_eq!(current_request("<|user|>who am i<|cyore|>"), "who am i");
    }

    #[test]
    fn test_sampling_is_seeded() {
        let p = [0.1f32, 0.2, 0.3, 0.4];
        let s = Sampling {
            temperature: 1.0,
            top_k: 0,
            seed: 1,
            copy_boost: 0.0,
        };
        let draw = |seed| {
            let mut rng = Rng::new(seed);
            (0..20)
                .map(|_| choose(&p, &s, &mut rng))
                .collect::<Vec<_>>()
        };
        assert_eq!(draw(5), draw(5));
        // top-k 1 is greedy.
        let mut rng = Rng::new(1);
        let k1 = Sampling { top_k: 1, ..s };
        assert!((0..20).all(|_| choose(&p, &k1, &mut rng) == 3));
        assert_eq!(choose(&p, &Sampling::default(), &mut rng), 3);
    }

    #[test]
    fn test_encode_row_marks_cyore_turns() {
        let bpe = Bpe::train(&["<|user|>hi there<|cyore|>ok<|end|>"], 300);
        let row = encode_row(
            &bpe,
            "<|user|>hi<|cyore|>ok<|end|><|output|>x<|user|>y<|cyore|>z<|end|>",
        )
        .unwrap();
        let spoken: String = row
            .ids
            .iter()
            .zip(&row.spoken)
            .filter(|(_, s)| **s)
            .map(|(i, _)| bpe.decode(&[*i]))
            .collect();
        assert_eq!(spoken, "ok<|end|>z<|end|>");
    }

    #[test]
    fn test_conversation_prompt_keeps_newest_whole_turns() {
        let tokenizer = Bpe::train(
            &["<|user|>show files<|cyore|><|cmd|>ls<|/cmd|><|end|>"],
            300,
        );
        let turn = |r: &str, c: &str| Turn {
            request: r.into(),
            reply: format!("<|cmd|>{c}<|/cmd|>"),
        };
        let turns = [
            turn("one", "ls"),
            turn("two", "df -h"),
            turn("three", "pwd"),
        ];
        // Room for everything: oldest first, then the request.
        let (prompt, n) = conversation_prompt(&tokenizer, &turns, "four", 10_000);
        assert_eq!(n, 3);
        assert!(prompt.starts_with("<|user|>one<|cyore|><|cmd|>ls<|/cmd|><|end|><|user|>two"));
        assert!(prompt.ends_with("<|user|>four<|cyore|>"));
        // A tight budget keeps only the newest turns that fit, whole.
        let alone = tokenizer.encode(&request_prompt("four")).len();
        let last = tokenizer
            .encode("<|user|>three<|cyore|><|cmd|>pwd<|/cmd|><|end|>")
            .len();
        let (prompt, n) = conversation_prompt(&tokenizer, &turns, "four", alone + last);
        assert_eq!(n, 1);
        assert_eq!(
            prompt,
            "<|user|>three<|cyore|><|cmd|>pwd<|/cmd|><|end|><|user|>four<|cyore|>"
        );
        let (prompt, n) = conversation_prompt(&tokenizer, &turns, "four", alone);
        assert_eq!((prompt.as_str(), n), ("<|user|>four<|cyore|>", 0));
    }

    #[test]
    fn test_parse_reply_keeps_code_shape() {
        let r = parse_reply("Use a loop.\n\nfn main() {\n    let x  = 1;\n}\n<|end|>");
        assert_eq!(r.text, "Use a loop.\n\nfn main() {\n    let x = 1;\n}");
        assert!(r.finished);
        // A gap left by a marker at the start is not indentation.
        assert_eq!(parse_reply("<|step|> First:<|end|>").text, "First:");
    }

    #[test]
    fn test_parse_reply() {
        let r = parse_reply("<|cmd|>ls -la Downloads<|/cmd|><|end|>junk");
        assert_eq!(r.commands, ["ls -la Downloads"]);
        assert_eq!(r.text, "");
        assert!(r.finished && !r.plan);

        let r = parse_reply(
            "Three steps:<|step|><|cmd|>ip addr<|/cmd|><|step|><|cmd|>ss -tuln<|/cmd|><|end|>",
        );
        assert_eq!(r.commands, ["ip addr", "ss -tuln"]);
        assert_eq!(r.text, "Three steps:");
        assert!(r.plan);

        let r = parse_reply("grep searches   text.<|end|>");
        assert_eq!(
            (r.text.as_str(), r.commands.len()),
            ("grep searches text.", 0)
        );

        // An unclosed command never becomes a command.
        let r = parse_reply("<|cmd|>rm -rf");
        assert!(r.commands.is_empty() && !r.finished);
    }

    #[test]
    fn test_explain_prompt_fits_the_budget() {
        let bpe = Bpe::train(&["hello world"], 280);
        let output: String = (0..200).map(|i| format!("line {i}\n")).collect();
        let prompt = explain_prompt(&bpe, "ls", &output, "what is this?", 100);
        assert!(bpe.encode(&prompt).len() <= 100);
        assert!(prompt.starts_with("<|output|>$ ls\nline 0\n"));
        assert!(prompt.ends_with("<|user|>what is this?<|cyore|>"));
    }

    #[test]
    fn test_unescape_line() {
        assert_eq!(unescape_line(r"a\nb\\n c\x"), "a\nb\\n c\\x");
        assert_eq!(read_transcripts("x\n\ny\\nz\n"), ["x", "y\nz"]);
    }

    #[test]
    fn test_sureness_is_the_geometric_mean() {
        let g = |probs: &[f32]| Generated {
            ids: vec![0; probs.len()],
            probs: probs.to_vec(),
            looped: false,
        };
        assert_eq!(sureness(&g(&[])), 0.0);
        assert!((sureness(&g(&[0.5, 0.5])) - 0.5).abs() < 1e-6);
        // One very unlikely token pulls it down far more than an average would.
        assert!((sureness(&g(&[1.0, 0.01])) - 0.1).abs() < 1e-5);
    }

    #[test]
    fn test_loop_start_finds_only_real_loops() {
        // One token six times; two tokens four times; a longer piece three times.
        assert_eq!(loop_start(&[1, 2, 3, 9, 9, 9, 9, 9, 9]), Some(3));
        assert_eq!(
            loop_start(&[1, 9, 9, 9, 9, 9]),
            None,
            "five is not yet a loop"
        );
        assert_eq!(loop_start(&[5, 7, 8, 7, 8, 7, 8, 7, 8]), Some(1));
        assert_eq!(loop_start(&[1, 2, 3, 4, 2, 3, 4, 2, 3, 4]), Some(1));
        assert_eq!(loop_start(&[1, 2, 3, 4, 5, 6, 7, 8]), None);
        // Ordinary repetition ("ls -la src ... ls -la docs") is not a loop.
        assert_eq!(loop_start(&[10, 11, 12, 13, 10, 11, 14]), None);
        assert_eq!(loop_start(&[]), None);
    }

    #[test]
    fn test_cut_loop_keeps_whole_sentences() {
        let reply = |text: &str| Reply {
            text: text.to_string(),
            ..Reply::default()
        };
        let cut = cut_loop(reply(
            "grep searches for text inside files and prints the matching lines. Cyore runs it as grep -rn followed by the folder and the folder and",
        ));
        assert_eq!(
            cut.text,
            "grep searches for text inside files and prints the matching lines."
        );
        assert!(cut.finished);
        // Code: cut at the last whole line. No sentence or line: an ellipsis says it stopped.
        assert_eq!(
            cut_loop(reply("fn main() {\n    let x = x.x.x")).text,
            "fn main() {"
        );
        assert_eq!(
            cut_loop(reply("version 1.2 of the the")).text,
            "version 1.2 of the the…"
        );
        assert_eq!(cut_loop(reply("")).text, "");
    }
}
