# Design: a tiny GPT brain

## Context

See proposal.md (Why). Today `intent/src/seq2seq.rs` is an encoder–decoder with a word-level input
vocabulary (862 words, unknown words become shape tokens such as `<path>`) and a 131-token output
vocabulary of template pieces. It cannot write a word that is not in those lists. Training and
inference run on Burn 0.22.1 with the `flex` CPU backend. The development machine has 12 CPU
threads and no GPU, so training must fit a CPU budget of about 1–2 hours for the default size.

## Goals / Non-Goals

Goals: one next-token model that writes commands, explains output, plans and chats; open
vocabulary (bytes); ≤ 8 MB added to the binary; < 100 MB peak RAM; deterministic greedy decoding
for commands.

Non-goals (design level): no KV-cache written by hand (Burn's encoder already has an
autoregressive cache); no sampling tricks beyond temperature and top-k; no RLHF or preference
tuning; no retrieval.

## Decisions

### 1. Byte-level BPE, written from scratch (not word-level, not a tokenizer crate)

A word vocabulary cannot copy `/var/log/syslog`, `83%` or `192.168.1.4` out of command output.
Bytes can, but a byte-only model needs ~4× longer sequences, and attention cost grows with the
square of the length. BPE is the usual middle ground: it starts from the 256 bytes and repeatedly
merges the most frequent adjacent pair.

- Training: count pairs over the corpus (pre-split on whitespace/punctuation boundaries so merges
  never cross words, as GPT-2 does); merge the top pair; repeat until `vocab = 256 + merges +
  specials` reaches 2,048. Ties break by the smaller pair id, so training is deterministic.
- Encoding: apply the merges in rank order. Special tokens (`<|user|>` …) are matched first and
  never split.
- Decoding: concatenate the bytes. `decode(encode(s)) == s` for every UTF-8 string, which a
  property test checks.
- Saved as `tokenizer.json` (ordered merge list + specials) next to the model.

Alternatives: the `tokenizers` crate (heavy, many deps, and it hides the algorithm being learned);
SentencePiece (C++). Rejected for the footprint and learning goals.

### 2. Decoder-only GPT, built on Burn's encoder stack with a causal mask

The forward pass for token ids `x₁…x_T` (T ≤ ctx = 512), with model width d, h heads, L layers
and vocabulary V:

```
h⁰_t = E[x_t] + P[t]                                 E ∈ ℝ^{V×d}, P ∈ ℝ^{ctx×d}
for l in 1..L:                                       (pre-norm block)
  a  = LN(hˡ⁻¹)
  Q,K,V = a·W_q, a·W_k, a·W_v                        split into h heads of size d/h
  A_ij = softmax_j( Q_i·K_jᵀ / √(d/h) + M_ij )       M_ij = 0 if j ≤ i else −∞  (causal)
  hˡ' = hˡ⁻¹ + concat_heads(A·V)·W_o
  hˡ  = hˡ' + W₂·GELU(W₁·LN(hˡ') + b₁) + b₂          W₁: d→4d, W₂: 4d→d
logits_t = LN(hᴸ_t) · Eᵀ                             output head tied to E
p(x_{t+1} | x_≤t) = softmax(logits_t)
```

Loss: the mean cross-entropy of the next token, counted only at positions that belong to Cyore's
turn (after `<|cyore|>` up to and including `<|end|>`). Positions in the user's text and in
command output are masked out (m_t = 0), so the model learns to answer and does not waste
capacity learning to imitate the user or invent outputs:

```
𝓛 = − Σ_t m_t · log p(x_{t+1} | x_≤t)  /  Σ_t m_t
```

Gradients: Burn's autodiff computes them. Because this config asks for a gradient check on every
backward pass, a test compares autodiff's ∂𝓛/∂θ with central differences
(𝓛(θ+ε) − 𝓛(θ−ε)) / 2ε for a few entries of E, W_q and W₂ on a tiny GPT (d 8, 1 layer, V 300),
in f64-like tolerance (relative error < 1e-2 on f32).

Implementation: Burn's `TransformerEncoder` with `norm_first(true)`, GELU, the mask from
`generate_autoregressive_mask` (already used by seq2seq), and its
`forward_autoregressive_inference` cache for generation. The tied head is `matmul(h, Eᵀ)`, which
saves V·d parameters (≈0.4–0.5M, about 20% of `small`).

Alternatives: keep encoder–decoder (seq2seq) and only widen its output vocabulary. Rejected: an
encoder–decoder needs a separate "source" for every job, and the four jobs (command, explain,
plan, chat) are naturally one continuing transcript. Decoder-only is also what "like GPT" means
and what the learning plan studies next.

### 3. Sizes

| config | d | heads | layers | ctx | V | params | int8 |
|---|---|---|---|---|---|---|---|
| `tiny` (tests only) | 8 | 2 | 1 | 32 | 300 | ~5K | – |
| `small` (default) | 192 | 4 | 4 | 512 | 2048 | ≈2.3M | ≈2.3 MB |
| `base` | 256 | 4 | 6 | 512 | 2048 | ≈5.4M | ≈5.4 MB |

The context was first 256. Measured on the corpus, 4.5% of training and 11% of development
transcripts were longer (command output costs one token per digit), almost all of them the
explain-output transcripts. At 512, about 1% and 3% are, so 512 it is; transcripts that still do not
fit are left out of training rather than cut (cutting the output would teach the model to quote
numbers it never saw).

Per layer ≈ 12·d² weights (4d² attention + 8d² MLP). Inference RAM: weights + activations + the
cache (2·L·ctx·d floats ≈ 1.6 MB for `small`), well under 100 MB. Training compute ≈ 6·N·tokens:
`small` on ~10M tokens ≈ 1.3·10¹⁴ FLOPs. The first task measures real throughput on this CPU
and records it. Measured (12-thread laptop, release, `small`, 512 context): ≈2,600 tokens/s on one
thread, ≈3,000–3,400 tokens/s with Burn's rayon + SIMD kernels (`intent --features fast-train`,
training only; the shipped binary leaves them off). The corpus is ≈1M tokens, so an epoch takes
≈5–6 minutes. If `small` takes over 2 h, the corpus is trimmed or the epochs cut before the
model is shrunk.

### 4. Transcript format (one format for four jobs)

```
<|user|>show the files in Downloads<|cyore|><|cmd|>ls -la Downloads<|/cmd|><|end|>
<|output|>$ df -h
Filesystem Size Used Avail Use% Mounted on
/dev/sda2  234G 194G  40G  83% /
<|user|>what does this mean<|cyore|>Your main disk (/) is 83% full: 40G of 234G is free.<|end|>
<|user|>check my network setup<|cyore|>Three steps:<|step|><|cmd|>ip addr<|/cmd|><|step|><|cmd|>ip route<|/cmd|><|step|><|cmd|>ss -tln<|/cmd|><|end|>
<|user|>what is nmap<|cyore|>nmap scans hosts for open ports. Cyore runs it only on your own machine and private networks.<|end|>
<|user|>book me a flight<|cyore|>I can't do that. I write and explain terminal commands.<|end|>
```

Generation always stops at `<|end|>` or after 128 new tokens. Output longer than the context is cut
to the last lines that fit (the newest output matters most for "what does this mean").

### 5. Corpus sources and held-out splits

- Commands: from `data/commands/train.jsonl` only. Dev and test stay the hand-written files, so
  the GPT's command accuracy is comparable with the other brains. Slot values in the corpus come
  from the train pools, and dev/test values stay unseen.
- Explanation cards: hand-written per allowlisted program in `dataset/src/cards.rs` (2–4
  sentences each, several question phrasings), validated like the catalog (every program named
  must be on the allowlist).
- Synthetic outputs: one small seeded generator per command (`dataset/src/outputs.rs`) makes
  realistic output with random values. The explanation is filled from the same values, so it is
  always correct. The held-out split uses different value ranges and device names.
- Plans: goals map to 2–4 catalog intents. The goal phrasings are split into train and dev.
- Optional later: tldr-pages (CC BY 4.0) for the allowlisted tools, with attribution. It is not
  needed for the first model and is not fetched by default.

### 6. Decoding and the agent

- Commands: greedy decoding (temperature 0), so the same request always gives the same proposal.
  Confidence = the geometric mean of the chosen tokens' probabilities inside `<|cmd|>…<|/cmd|>`;
  it uses the same threshold logic as the other brains (unsure → ask, do not guess).
- Chat and explain: greedy by default. `--temperature`/`--top-k` exist only on `intent
  chat-gpt`, with a seeded `Rng`.
- `GptInterpreter: Interpreter` returns a `Prediction` built from the decoded command. Free text
  goes into a new `Decision::Say(text)`, and plans into the existing multi-step path (one
  `CheckedCommand` per step, each confirmed).
- Fallback becomes a chain: the chosen brain, then the others in a fixed order. The rule stays
  the same: a refusal is kept, and "no command" asks the next brain.
- `/explain` sends `<|output|>` + the last output (memory already holds it) + the user's question.
  The output never leaves the machine.

## Risks / Trade-offs

- [A tiny LM hallucinates numbers when explaining output] → Train only on explanations built from
  the same values. Eval: a faithfulness check where every number in the explanation must appear
  in the output. Show explanations labelled as the model's reading, never as facts.
- [Command accuracy may be lower than the specialised brains] → The default does not change. The
  GPT is one link in the fallback chain, and the decision to switch is the owner's, based on dev.
- [CPU training time] → Measure first. `small` is the default. Training checkpoints every epoch
  and can resume. `make release` trains the GPT only when its data or code changed.
- [Corpus is synthetic, so phrasing is narrow] → Reuse the dataset's grammar (already broadened
  from dev errors) and add more hand-written phrasings, guided by dev only.
- [Binary grows] → The budget is ≤ 8 MB for `small`. Measure after the embed. `base` is opt-in and
  never shipped unless the measured binary stays ≤ 30 MB.
- [Prompt injection through command output (an output that says "run rm -rf")] → Output text is
  masked from the loss and only ever feeds an explanation (a `Say`). Any `<|cmd|>` the model writes
  still goes through the safety check and `y`. The blocklist cannot be bypassed by any model text.

## Migration Plan

Additive. The existing brains, their files and the default are untouched. If the GPT model is
absent at build time, `build.rs` embeds an empty placeholder (as it already does), and `--brain
gpt` then says that the model is not built in. Rollback means deleting `data/models/gpt/` and
rebuilding.

## Open Questions

- Whether `base` gives enough gain over `small` on dev to be worth +3 MB. This is answered by
  measurement in tasks 8–9 and does not change the specs.
- Whether to add tldr-pages to the corpus later. It is optional and does not change the design.
