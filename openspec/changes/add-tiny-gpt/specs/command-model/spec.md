# Spec Delta

## ADDED Requirements

### Requirement: Byte-level BPE tokenizer
The `intent` crate SHALL provide a byte-level BPE tokenizer, written with the standard library
only, that learns merges from the GPT corpus deterministically, keeps the special tokens
(`<|user|>`, `<|cyore|>`, `<|cmd|>`, `<|/cmd|>`, `<|output|>`, `<|step|>`, `<|end|>`) whole, and
is saved with the model as `tokenizer.json`.

#### Scenario: Exact round trip
- **WHEN** any UTF-8 string, including paths, numbers and command output, is encoded and decoded
- **THEN** the decoded string equals the original

#### Scenario: Specials are never split
- **WHEN** a transcript containing `<|cmd|>ls -la<|/cmd|>` is encoded
- **THEN** `<|cmd|>` and `<|/cmd|>` are each exactly one token

#### Scenario: Deterministic training
- **WHEN** the tokenizer is trained twice on the same corpus
- **THEN** both merge lists are identical

### Requirement: Tiny GPT model
The `intent` crate SHALL provide a decoder-only transformer (token and position embeddings,
pre-norm blocks of causal self-attention and a GELU MLP, an output head tied to the token
embedding) that predicts the next token. Its default `small` size SHALL have at most 3 million
parameters and a context of 256 tokens.

#### Scenario: Future tokens do not leak
- **WHEN** the input differs only at position t+1
- **THEN** the output scores at positions 0..=t are unchanged

#### Scenario: Gradient check
- **WHEN** autodiff gradients of the loss on a tiny GPT are compared with central finite differences for sampled weights
- **THEN** the relative error is below 1e-2

#### Scenario: Loss only on Cyore's turns
- **WHEN** the loss is computed for a transcript
- **THEN** positions in the user's text and in command output do not contribute to it

### Requirement: GPT command line
`intent` SHALL offer `train-gpt` (train the tokenizer and the GPT, keep the lowest-dev-loss epoch,
save to `data/models/gpt/` or `--out DIR`), `eval-gpt [--set dev|test]`, `predict-gpt <request>`,
`chat-gpt` and `quantize-gpt` (int8 `model-q8.bpk`).

#### Scenario: Shared metrics
- **WHEN** `intent eval-gpt --set dev` runs
- **THEN** it prints the command metrics computed by the same code as `intent eval`, plus dev perplexity and explanation faithfulness

#### Scenario: Round trip
- **WHEN** a trained GPT is saved and loaded again (f32 or int8)
- **THEN** greedy generation gives the same replies as before saving (f32) or the same commands on dev as the f32 model in at least 98% of cases (int8)

#### Scenario: Reproducible
- **WHEN** `intent train-gpt` runs twice with the same seed and corpus
- **THEN** the tokenizer, the chosen epoch and the greedy dev replies are identical

#### Scenario: Missing corpus
- **WHEN** `intent train-gpt` runs and the GPT corpus does not exist
- **THEN** it exits non-zero with a message that includes `make gpt-data`, without panicking

### Requirement: GPT evaluation record
The GPT's dev command accuracy, dev perplexity and dev explanation faithfulness SHALL be recorded
next to the other brains' results, with one final test result taken once at the end.

#### Scenario: Faithful explanations
- **WHEN** `intent eval-gpt --set dev` explains held-out synthetic outputs
- **THEN** it reports the share of explanations in which every number mentioned appears in the output

#### Scenario: Record
- **WHEN** the change is finished
- **THEN** `intent/README.md` and `project-status.md` show the GPT's results beside the transformer's and the joint model's
