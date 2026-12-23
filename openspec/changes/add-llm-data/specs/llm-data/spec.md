# Spec Delta

## ADDED Requirements

### Requirement: Export Cyore's data to standard formats
`llm-data export` SHALL convert the command dataset or the GPT corpus into JSONL in the
`messages`, `sharegpt`, `gemini`, `alpaca` or `prompt-completion` format, one file per split
(`train`, `validation`, and `test` for the command dataset). It SHALL NOT read the human test set.
The same input SHALL give byte-identical output.

#### Scenario: Command dataset to OpenAI chat format
- **WHEN** the owner runs `llm-data export --from commands --format openai`
- **THEN** `train.jsonl`, `validation.jsonl` and `test.jsonl` are written, each line a
  `messages` list of system, user (the request) and assistant (the command)

#### Scenario: Unknown requests keep Cyore's refusal
- **WHEN** an `unknown` example (no command) is exported
- **THEN** its assistant message is Cyore's out-of-domain reply, not an empty string

#### Scenario: Multi-turn transcript to a single-turn format
- **WHEN** a GPT transcript with two exchanges is exported as `alpaca`
- **THEN** it is skipped and counted in the summary, not flattened

### Requirement: Check a fine-tuning file
`llm-data check` SHALL read JSONL files in any supported format (or detect it) and report, with
line numbers, invalid JSON, missing or empty fields, a wrong turn order, secrets, exact duplicate
lines and prompts shared between the files as errors, and likely personal data, repeated prompts
and over-long lines as warnings. It SHALL exit non-zero on any error, and on any warning with
`--strict`.

#### Scenario: A leaked key fails the check
- **WHEN** a line's answer contains `sk-` followed by a long key
- **THEN** the check reports a secret on that line and exits non-zero

#### Scenario: Train/validation leak
- **WHEN** the same prompt appears in `train.jsonl` and `validation.jsonl` given to one check
- **THEN** the check reports the shared prompt as an error

#### Scenario: Dates are not phone numbers
- **WHEN** a line contains `2024-01-15 10:30:45` or an IP address
- **THEN** no personal-data warning is reported for it

### Requirement: Split and convert
`llm-data split` SHALL split a JSONL file into `train.jsonl` and `validation.jsonl` with the
seeded RNG, keeping every copy of a prompt on the same side. `llm-data convert` SHALL rewrite a
file from one chat format into another, skipping (and counting) conversations the target cannot
hold.

#### Scenario: Seeded split
- **WHEN** the same file is split twice with the same seed
- **THEN** both runs write identical files, and no prompt is in both

### Requirement: Assistant skills for making data
The repository SHALL provide a `teach-cyore-tool` skill (steps to add a tool or service to
Cyore's data, ending in the existing validation and generation) and an `llm-dataset` skill
(steps to build a dataset for any LLM service, ending in `llm-data check`). Both SHALL live in
`.agents/skills/` and refer to `.agents/shared/rules/` instead of repeating rules.

#### Scenario: Skill ends in a check
- **WHEN** an assistant follows the `llm-dataset` skill to the end
- **THEN** the final step runs `llm-data check` on the written files and reports its result
