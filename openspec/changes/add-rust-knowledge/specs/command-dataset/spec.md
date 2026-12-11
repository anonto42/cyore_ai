# Spec Delta

## ADDED Requirements

### Requirement: Rust knowledge in the GPT corpus
`gpt-corpus` SHALL read the examples in `rust-kb/src/` (or `--rust DIR`) and write one training
transcript per `ask:` question and one development transcript per `dev:` question, each answered
in words: the explanation followed by the answer code. No example question SHALL appear in both
splits.

#### Scenario: Transcripts written
- **WHEN** `make gpt-data` runs with the Rust examples present
- **THEN** the training corpus answers every `ask:` question with that example's explanation and code, and the development corpus does the same for every `dev:` question
