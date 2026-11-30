# Spec Delta

## ADDED Requirements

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
