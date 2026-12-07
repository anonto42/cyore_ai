# Spec Delta

## ADDED Requirements

### Requirement: Learned forms as training data
With `--skills FILE`, the generator SHALL add each learned form whose placeholders are pool names
as an intent `learned_<tool>_<n>` with training sentences from its phrase, and skip other forms
with a warning. Learned intents SHALL have no development or test sentences.

#### Scenario: Learned form trained
- **WHEN** the skills file has `[ssh]` with `ssh version = ssh -V` and the generator runs with it
- **THEN** the training set has `learned_ssh_1` examples whose command is `ssh -V`
