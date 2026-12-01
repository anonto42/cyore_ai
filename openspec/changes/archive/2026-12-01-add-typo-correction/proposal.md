# Proposal

## Why

A misspelled word is unknown to the models, which then guess from the rest of the sentence:
"how many comands i have" became `nproc` with 0.99 confidence (transformer).

## What Changes

- `typo.rs`: before the model reads a request, each unknown plain lowercase word of 6+ letters
  is replaced by the one known word (the model's vocabulary) a single edit away with the same
  first letter. Capitalised words, words with dots, slashes or digits, short words and ties are
  left alone. The proposal's reason shows `read "comands" as "commands"`.
- If the model used a corrected word as a value (a folder name), the agent puts back what was
  typed, in the slots and the command (`restore`).
- `Vocab::words`, `Predictor::vocab`, `Seq2SeqPredictor::vocab` expose the vocabulary.
- Measured on development data only: both brains 93.6% → 93.6%, 1 of 377 sentences changed.

### Non-goals
- No model retraining; character n-grams stay off.

## Capabilities

### Modified Capabilities
- `command-agent`: typo correction.

## Impact
- New `agent/src/typo.rs`; `agent/src/tools.rs` (Interpreter::known_words, ModelTool),
  `intent/src/{vocab,predict,seq2seq}.rs` (accessors), docs.
