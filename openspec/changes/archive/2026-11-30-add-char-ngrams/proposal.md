# Proposal

## Why

The intent model scores 93–94% on development sentences but 63.6% on the test set (target
70%). The last change showed that more sentences written by the catalog's author do not close
that gap: they share the grammar's style. The remaining cause is the vocabulary itself.

The model only knows the 475 context words seen at least twice in training. **Every other word
becomes the same `<word>` token**, so "directories", "procs", "memroy", "apps" or a new verb all
look identical to the network: it cannot tell "show my directories" from "show my zebras". A
person reading an unknown word still sees its pieces ("dir…", "…ories", "proc…").

Character n-grams give the model those pieces, the way fastText does: each word is also
represented by the hashed 3- to 5-character pieces of `<word>`, so an unseen word shares
pieces, and therefore meaning, with words it has seen. This targets the test gap directly,
without new data, and it is a good lesson in how subword models work.

## What Changes

- **`intent/src/ngrams.rs`** (new): for a word, the character n-grams of length 3 to 5 of
  `<` + lowercase word + `>`, each hashed with FNV-1a (hand-written, 32-bit) into one of
  `B` buckets; at most `K` n-grams per word. Same code for training and prediction.
- **Which words get pieces**: only words whose *shape* is `<word>` (letters, not paths, file
  names, globs or numbers). Paths and file names keep only their shape token, so the model does
  not memorise the training slot values' spelling.
- **Model**: a second embedding table with `B + 1` rows (row 0 = padding). A word's vector
  becomes `word embedding + mean of its n-gram embeddings`. Everything after that (BiGRU, heads,
  loss) is unchanged. Word dropout keeps working as before and now does something useful: a
  dropped word still has its pieces, which is exactly the situation of an unseen word at test.
- **Config and storage**: `ModelConfig.ngram_buckets` (0 = off, the default when reading an older
  `meta.json`, so older models still load); the n-gram table is saved, quantized per row like
  the word embedding, and embedded in `cyore`.
- **Choice by development data**: `B` ∈ {0 (off), 2048, 4096}, four seeds each; keep the best
  mean development intent accuracy. Then one final test look, recorded.

## Outcome (2026-11-30)

N-grams did not help reliably. As designed, command accuracy fell 3–4 points: word-shaped slot
values (`spotify`, `src`) got pieces and the model learned their training spellings. A variant
added after that diagnosis (slot pieces hidden in training) gave intent +0.5 and command −0.6
against "off" (mean of 4 seeds, within seed noise) but lowered `unknown` recall from 88.7% to
80.7% (68.2% for seed 42). The owner chose to keep n-grams **off by default**; the code stays
for experiments (`--ngram-buckets`). Default training reproduces the shipped model's
predictions exactly, so no new test look was taken.
- Docs: `intent/README.md` (the math and the result), README, AGENTS.md, CHANGELOG,
  `project-status.md`.

### Non-goals

- No change to the dataset, the tokenizer, the slot tags, or the agent.
- No pretrained embeddings, no subword tokenizer library (BPE/WordPiece), no new crates.
- No n-grams for path-, file-, glob- or number-shaped tokens.
- No attention or transformer (that is the separate Stage 2 seq2seq item).

### Invariants

- Learning-plan stage: Stage 2 (follow-up to the open `add-intent-model`).
- Correct gradients: the backward pass comes from Burn's autodiff over standard tensor ops;
  tests check the n-gram extraction, the hashing, the masked mean (forward values, padding
  ignored) and that training on a tiny set lowers the loss.
- Reproducibility: same seed → same model; hashing is deterministic across platforms (FNV-1a on
  UTF-8 bytes, no `std` hasher, which is randomly seeded).
- Footprint: `B = 4096` adds 4097 × 64 weights (≈ 1 MB f32, ≈ 260 KB int8) to the model; `cyore`
  stays a few MB and far under 100 MB of RAM. int8 stays within 1 point of f32.
- Test is looked at once, at the end (sixth look overall), and recorded; the human set is never
  read.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `command-model`: words are also represented by hashed character n-grams.

## Impact

- New: `intent/src/ngrams.rs`.
- Changed: `intent/src/model.rs` (second embedding, pooling), `batch.rs` (n-gram tensors),
  `predict.rs`, `store.rs` (per-row quantization of the new table), `train.rs`/`main.rs`
  (config), tests; docs.
- Model files change (`model.bpk`, `model-q8.bpk`, `meta.json`); `cyore` embeds the new model.
- Training time grows somewhat (one more embedding lookup per word).
- Active change `add-intent-model` gets the result recorded.
