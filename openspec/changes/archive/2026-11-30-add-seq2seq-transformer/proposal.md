# Proposal

## Why

Stage 2 of the learning plan (README.md) ends with a **tiny seq2seq transformer**: a model that
*writes* a command token by token instead of choosing one of 50 intents. It is the last
unstarted milestone of Stage 2, and the one with the most learning value: attention,
positional encoding, an encoder–decoder and autoregressive decoding are the building blocks of
large language models, here at toy scale (64-number vectors, two layers, minutes of CPU
training).

## What Changes

- **A second model in `intent/`** (`seq2seq.rs`): encoder–decoder transformer on Burn 0.22
  (`TransformerEncoder`, `TransformerDecoder`, sinusoidal `PositionalEncoding`, causal mask),
  `d_model` 64, 4 heads, 2 layers on each side.
- **What it writes**: the command *template* with placeholders, e.g. `ls -la {dir}` or
  `grep -rn {text} .`, or the single token `<none>` for an out-of-scope request. Slot values
  are **not** generated: a slot-tagging head on the encoder (the same idea as the joint
  model's) marks which input word is `{dir}`, `{file}`, …, and the placeholders are filled
  with those words. Unseen slot values (`budget.xlsx`) therefore still work, because the
  tagger sees shape tokens and context, never a value's spelling.
- **Training**: teacher forcing, cross-entropy over output tokens (padding ignored) plus the
  slot-tag cross-entropy; Adam; seeded; the epoch kept is the one with the best development
  exact-command accuracy (as for the joint model).
- **Prediction**: greedy decoding until `<eos>` (at most 16 tokens); confidence = the product
  of the chosen tokens' probabilities; intent = the intent whose training template equals the
  decoded template (a template never seen in training counts as no known intent).
- **CLI**: `intent train-seq2seq`, `intent eval-seq2seq [--set dev|test]`,
  `intent predict-seq2seq <request>`; model saved in `data/models/seq2seq/`.
- **Evaluation**: the same `metrics::evaluate` as the joint model (intent, command, slot tags,
  unknown precision/recall), four seeds on development data, one final test look.
- Docs: `intent/README.md` section (math, slots, results).

### Non-goals

- Not wired into the `cyore` agent in this change (the joint model stays the agent's model);
  a later change can switch if the transformer is better.
- No generation of slot values (no copy/pointer network): tagging is simpler and handles
  unseen values by construction.
- No beam search, no pretrained weights, no new crates, no change to the dataset or to the
  joint model's behaviour and defaults.
- With this dataset every training target is one of 50 templates, so the decoder never sees an
  example of a *new* command; writing genuinely new commands needs data that contains them.
  This is stated honestly in the docs.

### Invariants

- Learning-plan stage: Stage 2 (the "tiny seq2seq transformer" item).
- Reproducibility: same seed → same model predictions.
- Correct gradients: Burn's autodiff over standard modules; tests check the causal mask
  numerically (a future target token cannot change earlier outputs), the positional encoding
  values, output shapes, and that training on a tiny set reaches 100% (the loss goes down).
- Evaluation rules: development data for every choice, test looked at once at the end and
  recorded; the human set is never read.
- Footprint: tiny (well under 1 MB of weights); the agent binary is unchanged.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `command-model`: adds the seq2seq transformer model, its CLI and its evaluation.

## Impact

- New: `intent/src/seq2seq.rs` (model, data, training, prediction, save/load).
- Changed: `intent/src/main.rs` (three subcommands), `intent/src/lib.rs`, `intent/src/train.rs`
  (`track_best` becomes `pub(crate)`, no behaviour change), `intent/README.md`.
- New model directory `data/models/seq2seq/` (git-ignored).
- No new dependencies.
