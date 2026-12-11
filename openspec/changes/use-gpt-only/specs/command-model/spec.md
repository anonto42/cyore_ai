# Spec Delta

## ADDED Requirements

### Requirement: GPT fine-tuning
`intent train-gpt --from DIR` SHALL start from the GPT saved in DIR (its weights, size and
tokenizer) instead of random weights, train for 2 epochs at learning rate 3e-4 unless told
otherwise, keep the epoch with the lowest development loss, and save as a normal training run
does. `make release` SHALL fine-tune this way when the corpus changed since the last training
and a GPT exists, and train from scratch when none exists or `GPT=1` is given.

#### Scenario: A taught request is learned
- **WHEN** a trained GPT is fine-tuned on its old transcripts plus a new one
- **THEN** it answers the new request with its command and still answers the old ones as before

#### Scenario: Size is fixed
- **WHEN** `--context` is given together with `--from`
- **THEN** the command stops with a usage error, because the weights fix the context

### Requirement: Resumable GPT training
A GPT training run SHALL save, whole file by whole file, what it needs to go on after every
epoch, and `intent train-gpt --resume` SHALL continue it from its last finished epoch with the
same batch order and learning-rate schedule. A finished run SHALL remove these files.

#### Scenario: Power cut
- **WHEN** a run is killed during epoch 4 of 4 after epoch 3 finished and `--resume` is given
- **THEN** only epoch 4 runs, the log keeps epochs 1–3, and the model is saved as by a normal run

#### Scenario: Settings fixed
- **WHEN** `--resume` is given together with `--epochs`
- **THEN** the command stops with a usage error

#### Scenario: Corpus changed
- **WHEN** `make gpt-data` changed the corpus after the run started and `--resume` is given
- **THEN** the command stops and says the run must be started again

## MODIFIED Requirements


### Requirement: Training from the command dataset
The GPT training command SHALL read the GPT corpus generated from the command dataset's training
split (`make gpt-data`), train the GPT, keep the epoch with the lowest loss on the development
corpus, and save the weights together with everything needed to use them (tokenizer, model sizes,
intent templates, the word list of its training requests) into the model directory. The
hand-written test file SHALL NOT be used for training or for choosing settings or the saved epoch.

#### Scenario: Train with defaults
- **WHEN** `make gpt-train` runs with the corpus present
- **THEN** it prints per-epoch training and development loss, saves the model to the model directory, and says how to evaluate it

#### Scenario: Missing dataset
- **WHEN** the training command runs and the corpus files (made from the dataset) do not exist
- **THEN** it exits with a non-zero status and a message that includes `make gpt-data`, without panicking

### Requirement: Prediction
Given one request, prediction SHALL return the intent of the command the GPT wrote (found by
matching the catalog's templates), its confidence (the geometric mean of the probabilities of the
command's tokens, in [0, 1]), the slot values, and the command. If the confidence is below the
threshold, the GPT wrote no command, or the command matches no template, prediction SHALL return
no command and say why.

#### Scenario: Confident request
- **WHEN** prediction runs on `show me the files in Pictures` with a trained model
- **THEN** it returns intent `list_files`, slot `dir` = `Pictures` (original case kept), and command `ls -la Pictures`

#### Scenario: Low confidence
- **WHEN** the command's confidence is below the threshold
- **THEN** no command is returned and the reason says the model is not sure, naming its guess

#### Scenario: Out-of-scope request
- **WHEN** the GPT answers in words instead of writing a command
- **THEN** no command is returned and the words are the answer

#### Scenario: Robust input
- **WHEN** prediction runs on an empty string, only punctuation, or a 200-word input
- **THEN** it returns a result without panicking (empty input gives no command)

### Requirement: Saved model round trip
A saved GPT SHALL load into an identical model: replies from the loaded model SHALL equal those
from the model that was saved.

#### Scenario: Load and predict
- **WHEN** a trained GPT is saved, loaded again, and both reply greedily to the same requests
- **THEN** the replies are identical

#### Scenario: Missing model
- **WHEN** evaluation or prediction runs and the model directory has no saved model
- **THEN** it exits with a non-zero status and a message that includes `make gpt-train`

### Requirement: Metrics report
GPT evaluation SHALL report on the test set (and, on request, the development or human set):
intent accuracy, slot token accuracy, command accuracy (predicted command string equals the
expected command, where `unknown` counts as correct when both are null), `unknown` precision and
recall, the five most frequent confused intent pairs, and accuracy and coverage at confidence
thresholds 0.5, 0.7 and 0.9.

#### Scenario: Report contents
- **WHEN** evaluation runs on the test set with a trained GPT
- **THEN** every listed metric is printed, and the number of evaluated examples equals the number of lines in the test file

### Requirement: Quality targets
With default settings, Cyore's only brain, the GPT, SHALL reach at least 70% intent accuracy and
60% command accuracy on the hand-written test set. (The earlier 95% validation-split target was
measured on the joint model's own held-out training split, which no longer exists. Owner's
decision, 2026-12-11: one brain; a miss is recorded with its numbers, never hidden.)

#### Scenario: Default training run
- **WHEN** the GPT is trained with the default corpus and settings and evaluated on the test set
- **THEN** the reported numbers are compared with both targets and recorded, met or missed

### Requirement: Reproducible training
Two GPT training runs with the same seed, corpus and settings SHALL produce the same tokenizer,
per-epoch losses and replies on the same machine.

#### Scenario: Same seed twice
- **WHEN** training runs twice with the same seed
- **THEN** the tokenizer merges, the per-epoch losses and the greedy replies are identical

## REMOVED Requirements

### Requirement: Character n-gram features
**Reason**: N-gram features belonged to the joint model, which is removed (use-gpt-only).
**Migration**: None; the GPT is the only brain.

### Requirement: Deterministic n-gram hashing
**Reason**: N-gram features are removed with the joint model.
**Migration**: None; the GPT is the only brain.

### Requirement: Older models still load
**Reason**: Concerned joint-model files without n-gram fields; the joint model is removed.
**Migration**: None; the GPT is the only brain.

### Requirement: Slot pieces hidden in training
**Reason**: A joint-model n-gram training detail; the joint model is removed.
**Migration**: None; the GPT is the only brain.

### Requirement: N-grams off by default
**Reason**: N-gram features are removed with the joint model.
**Migration**: None; the GPT is the only brain.

### Requirement: Seq2seq transformer model
**Reason**: The seq2seq transformer is replaced by the GPT (use-gpt-only).
**Migration**: None; the GPT is the only brain.

### Requirement: Causal decoding
**Reason**: Concerned the seq2seq decoder; the GPT's causal mask is specified by the Tiny GPT model requirement (add-tiny-gpt).
**Migration**: None; the GPT is the only brain.

### Requirement: Seq2seq command line
**Reason**: The seq2seq transformer and its commands are removed.
**Migration**: None; the GPT is the only brain.

### Requirement: Seq2seq evaluation record
**Reason**: The seq2seq transformer is removed; its results stay in intent/README.md as history.
**Migration**: None; the GPT is the only brain.

### Requirement: Baseline comparison
**Reason**: The bag-of-words baseline compared against the joint model, which is removed.
**Migration**: None; the GPT is the only brain.

### Requirement: Unseen words
**Reason**: Word shape classes belonged to the joint model's word vocabulary; the GPT reads bytes, so no word is ever unknown to it.
**Migration**: None; the GPT is the only brain.
