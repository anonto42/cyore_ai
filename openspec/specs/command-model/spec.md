# command-model Specification

## Purpose
The Stage 2 intent + slot model (`intent/`): how a request's words are turned into numbers and classified into one of the command intents with its slot values. This spec currently holds the optional character n-gram features; the model's core requirements (training, prediction, quality targets) are still in the open `add-intent-model` change and join this spec when it is archived.

## Requirements

### Requirement: Character n-gram features
When the model is configured with `ngram_buckets` greater than zero, each word whose shape is
`<word>` SHALL also be represented by the mean of the embeddings of its character n-grams
(lengths 3 to 5 of the lowercased word with `<` and `>` markers, at most 24, hashed with FNV-1a
into the buckets), added to its word embedding. Path-, file-, glob- and number-shaped tokens
SHALL get no n-grams. Training and prediction SHALL compute the n-grams identically.

#### Scenario: Pieces of a word
- **WHEN** the n-grams of `procs` are computed
- **THEN** they are the hashes of `<pr`, `pro`, `roc`, `ocs`, `cs>`, `<pro`, `proc`, `rocs`, `ocs>`, `<proc`, `procs`, `rocs>`

#### Scenario: Unseen word gets a representation
- **WHEN** a request contains a word outside the vocabulary
- **THEN** the word's input vector includes its n-gram embeddings, so two different unseen words do not get the same input vector

#### Scenario: No pieces for paths and file names
- **WHEN** a request contains `~/notes` or `budget.xlsx`
- **THEN** those tokens get no n-grams

### Requirement: Deterministic n-gram hashing
The n-gram hash SHALL be FNV-1a (32-bit) over the n-gram's UTF-8 bytes, so the same word gives
the same buckets on every run and platform.

#### Scenario: Known hash values
- **WHEN** FNV-1a is computed for the empty string and for `a`
- **THEN** the results are 2166136261 and 3826002220

### Requirement: Older models still load
A saved model without `ngram_buckets` in its configuration SHALL load as a model without
n-gram features and predict exactly as before.

#### Scenario: Old meta.json
- **WHEN** a `meta.json` written before this change is loaded
- **THEN** `ngram_buckets` is 0 and no n-gram table is expected in the weights

### Requirement: Slot pieces hidden in training
During training, tokens tagged as slot values SHALL contribute no n-gram pieces, so the model
learns pieces of context words rather than the spelling of training slot values. Evaluation and
prediction SHALL NOT use tags, so every word-shaped token keeps its pieces there.

#### Scenario: Training batch
- **WHEN** a training batch is built for a sentence with a slot value
- **THEN** the slot value's n-gram ids are all 0 and the context words keep theirs

#### Scenario: Evaluation batch
- **WHEN** an evaluation batch is built for the same sentence
- **THEN** every token keeps its n-gram ids

### Requirement: N-grams off by default
`intent train` SHALL default to `ngram_buckets` 0 (no n-grams) and accept `--ngram-buckets B` to
turn them on. The choice SHALL be recorded with the development results that led to it.

#### Scenario: Record
- **WHEN** the change is finished
- **THEN** `project-status.md` records the development results for every setting tried, unknown recall, and the owner's decision to keep n-grams off

#### Scenario: Default training reproduces the shipped model
- **WHEN** `intent train` runs with the defaults and seed 42
- **THEN** its predictions and confidences equal those of the model trained before this change
