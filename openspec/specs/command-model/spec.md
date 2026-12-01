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

### Requirement: Seq2seq transformer model
The `intent` crate SHALL provide an encoder–decoder transformer that turns a request into a
command template token sequence (placeholders such as `{dir}` instead of slot values), or the
single token `<none>` for an out-of-scope request, and a slot-tagging head on the encoder whose
tags fill the placeholders. It SHALL use a causal mask in the decoder and sinusoidal positional
encodings, with `d_model` at most 64 and at most 2 layers on each side.

#### Scenario: Write a command
- **WHEN** the trained transformer predicts "show the files in Downloads"
- **THEN** it decodes a template such as `ls -la {dir}`, tags `Downloads` as the folder, and returns `ls -la Downloads`

#### Scenario: Unseen slot value
- **WHEN** a request contains a file name never seen in training
- **THEN** the placeholder is filled with that file name from the request

#### Scenario: Out of scope
- **WHEN** the transformer decodes `<none>`
- **THEN** the prediction has intent `unknown` and no command

#### Scenario: Missing value
- **WHEN** the decoded template has a placeholder but no input word is tagged for it
- **THEN** no command is returned and the reason names the missing slot

### Requirement: Causal decoding
During training and prediction, an output position SHALL only attend to itself and earlier
output positions, and greedy decoding SHALL stop at the end token or after 16 tokens.

#### Scenario: Future tokens do not leak
- **WHEN** the decoder's input differs only at position t+1
- **THEN** its outputs at positions 0..=t are unchanged

#### Scenario: Stop at the end token
- **WHEN** the decoder produces `<eos>`
- **THEN** decoding stops and `<eos>` is not part of the template

### Requirement: Seq2seq command line
`intent train-seq2seq` SHALL train and save the transformer to `data/models/seq2seq/` (or
`--out DIR`), `intent eval-seq2seq [--set dev|test]` SHALL report the same metrics as
`intent eval`, and `intent predict-seq2seq <request>` SHALL print the decoded template, the
filled command or the reason there is none, and the confidence.

#### Scenario: Round trip
- **WHEN** a trained transformer is saved and loaded again
- **THEN** it gives the same predictions and confidences

#### Scenario: Same metrics
- **WHEN** `intent eval-seq2seq --set dev` runs
- **THEN** it prints intent, slot-tag and command accuracy and unknown precision and recall, computed by the same code as `intent eval`

### Requirement: Seq2seq evaluation record
The transformer's development results over seeds 1, 2, 3 and 42 and one final test result
SHALL be recorded next to the joint model's, whichever is better.

#### Scenario: Record
- **WHEN** the change is finished
- **THEN** `intent/README.md` shows the transformer's development and test results beside the joint model's

### Requirement: Training from the command dataset
The training command SHALL read the generated command dataset, hold out a seeded validation split from the training file, train the joint intent and slot model, keep the epoch that does best on the hand-written development set, and save the weights together with everything needed to use them (vocabulary, intent list, tag list, model sizes) into the model directory. The hand-written test file SHALL NOT be used for training or for choosing hyperparameters or the saved epoch.

#### Scenario: Train with defaults
- **WHEN** the training command runs with the dataset present
- **THEN** it prints per-epoch training loss, validation intent accuracy and development accuracy, saves the model to the model directory, and prints the final metrics report

#### Scenario: Missing dataset
- **WHEN** the training command runs and the dataset files do not exist
- **THEN** it exits with a non-zero status and a message that includes `make commands-data`, without panicking

### Requirement: Baseline comparison
Training SHALL also train a bag-of-words dense intent classifier on the same split and report its validation, development and test intent accuracy next to the joint model's.

#### Scenario: Report shows both
- **WHEN** training completes
- **THEN** the report lists intent accuracy for both the baseline and the joint model

### Requirement: Unseen words
Words not in the vocabulary SHALL be mapped to shape classes, so unseen values that look like paths, file names, globs, numbers or IP addresses, or plain words are each represented by their own token rather than by one shared unknown token.

#### Scenario: Unseen file name
- **WHEN** a request contains a file name that never occurred in training, such as `budget.xlsx`
- **THEN** it is encoded as the file-name shape token, and the request is processed normally

### Requirement: Prediction
Given one request, prediction SHALL return the predicted intent, its confidence (the probability of the chosen intent, in [0, 1]), the slot values taken verbatim from the request's tokens, and the command filled from the intent's template. If the confidence is below the threshold, the intent is `unknown`, or a required slot has no value, prediction SHALL return no command and say why.

#### Scenario: Confident request
- **WHEN** prediction runs on `show me the files in Pictures` with a trained model
- **THEN** it returns intent `list_files`, slot `dir` = `Pictures` (original case kept), and command `ls -la Pictures`

#### Scenario: Low confidence
- **WHEN** the chosen intent's probability is below the threshold
- **THEN** no command is returned and the reason says the model is not sure, listing the top candidate intents

#### Scenario: Out-of-scope request
- **WHEN** the predicted intent is `unknown`
- **THEN** no command is returned and the reason says the request is not supported

#### Scenario: Robust input
- **WHEN** prediction runs on an empty string, only punctuation, or a 200-word input
- **THEN** it returns a result without panicking (empty input gives no command)

### Requirement: Saved model round trip
A saved model SHALL load into an identical model: predictions from the loaded model SHALL equal those from the model that was saved.

#### Scenario: Load and predict
- **WHEN** a trained model is saved, loaded again, and both predict on the same requests
- **THEN** intents, confidences (within 1e-6) and slots are identical

#### Scenario: Missing model
- **WHEN** evaluation or prediction runs and the model directory has no saved model
- **THEN** it exits with a non-zero status and a message that includes `make intent-train`

### Requirement: Metrics report
Evaluation SHALL report on the test set (and, on request, the development set): intent accuracy, slot token accuracy, command accuracy (predicted command string equals the expected command, where `unknown` counts as correct when both are null), `unknown` precision and recall, the five most frequent confused intent pairs, and accuracy and coverage at confidence thresholds 0.5, 0.7 and 0.9.

#### Scenario: Report contents
- **WHEN** evaluation runs on the test set with a trained model
- **THEN** every listed metric is printed, and the number of evaluated examples equals the number of lines in the test file

### Requirement: Quality targets
With default settings, the brain `cyore` uses by default SHALL reach at least 95% intent accuracy on the validation split, and at least 70% intent accuracy and 60% command accuracy on the hand-written test set. (Owner's decision, 2026-12-01: the default brain is the seq2seq transformer, which meets the targets; the joint model's own result, 64.5% / 60.2%, is recorded as a miss.)

#### Scenario: Default training run
- **WHEN** the default brain is trained (`make seq2seq-train`) and evaluated on the test set with the default dataset and settings
- **THEN** the reported numbers meet all three targets

### Requirement: Reproducible training
Two training runs with the same seed, data, and settings SHALL report identical per-epoch losses and metrics on the same machine.

#### Scenario: Same seed twice
- **WHEN** training runs twice with the same seed
- **THEN** the printed per-epoch losses and final metrics are identical
