# Spec Delta

## ADDED Requirements

### Requirement: GPT corpus
The dataset generator SHALL write a chat-format GPT corpus (`make gpt-data`, into git-ignored
`data/gpt/{train,dev}.txt`) built from the command dataset's train split, hand-written
explanation cards for the allowlisted programs, seeded synthetic outputs of common read-only
commands paired with explanations computed from the same values, and multi-step plans made of
catalog intents. The hand-written command dev and test files SHALL NOT appear in the GPT train
corpus.

#### Scenario: Every command in the corpus is safe
- **WHEN** the corpus is generated
- **THEN** every text inside `<|cmd|>…<|/cmd|>` passes the same allowlist and blocklist validation as the command dataset, or generation fails before any file is written

#### Scenario: Explanations match their output
- **WHEN** a synthetic output and its explanation are generated
- **THEN** every number in the explanation appears in that output

#### Scenario: Held-out values
- **WHEN** the dev corpus is generated
- **THEN** its synthetic outputs use value ranges and names not used in train, and its plan goals use phrasings not used in train

#### Scenario: Reproducible
- **WHEN** `make gpt-data` runs twice with the same seed
- **THEN** the files are byte-identical
