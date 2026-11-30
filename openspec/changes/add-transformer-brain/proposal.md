# Proposal

## Why

The owner asked for a smarter "brain" but chose to keep Cyore's own, smallest models rather
than an outside LLM (2026-11-30). The tiny seq2seq transformer built in add-seq2seq-transformer
scored 71.6% test intent / 68.5% command (one seed, one look), against the joint model's
63.6% / 59.9%, but `cyore` cannot use it yet.

## What Changes

- `Seq2SeqPredictor::from_static(weights, meta_json)` in `intent`, like `Predictor::from_static`.
- `agent/build.rs` also embeds the transformer's int8 file and meta (`data/models/seq2seq/`, or
  `$CYORE_SEQ2SEQ_DIR`), with empty placeholders when it has not been trained, so a fresh clone
  still builds.
- `cyore --brain joint|transformer` (default `joint`). `transformer` uses the embedded
  transformer, or `--model DIR` / `data/models/seq2seq` on disk. The banner and `--help` say
  which brain and model are in use. Everything after the brain (tools, safety, `y`) is unchanged.
- `make release` and the release workflow also train and quantize the transformer (about 70 s),
  so released binaries contain both brains.
- Docs.

### Non-goals
- No outside LLM, no new dependency, no change to either model's training or numbers.
- The default stays `joint`: the transformer's out-of-scope recall on test is lower (50% vs
  58%) and its gain is one seed and one look; changing the default is a later owner decision.

### Invariants
- Stage 2/4. Nothing runs without `y`; `safety::check` stays the single choke point.
- The single-file binary stays far inside the 30 MB budget (about +240 KB).

## Capabilities
### New Capabilities
None.
### Modified Capabilities
- `command-agent`: choosing the brain.

## Impact
- `intent/src/seq2seq.rs`, `agent/build.rs`, `agent/src/{embedded,tools,main}.rs`, `Makefile`,
  `.github/workflows/release.yml`, docs.
