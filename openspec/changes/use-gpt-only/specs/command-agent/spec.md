# Spec Delta

## ADDED Requirements

### Requirement: One brain
`cyore` SHALL have one brain, the tiny GPT, built into the binary when it was trained before the
build and loaded from `--model DIR` otherwise. `--brain gpt` SHALL still be accepted and change
nothing; `--brain` with any other name SHALL be a usage error that says Cyore has one brain, the
GPT. Every command the GPT proposes SHALL pass the safety check and need `y`.

#### Scenario: One brain
- **WHEN** the user runs `cyore --dry-run show the files in Projects`
- **THEN** the GPT interprets the request and the agent shows `ls -la Projects` without running it

#### Scenario: Old flag kept working
- **WHEN** the user runs `cyore --brain gpt --dry-run show the files in Projects`
- **THEN** it behaves exactly as without `--brain`

#### Scenario: Removed brain
- **WHEN** the user runs `cyore --brain joint`
- **THEN** cyore prints a usage error saying Cyore has one brain, the GPT, and exits with a non-zero status

## MODIFIED Requirements

### Requirement: Uncertain and unsupported requests
The agent SHALL NOT propose a command when the model's confidence is below the threshold (default
0.7), when the model writes no command, or when its command matches no known command form.
Instead it SHALL explain why and, when unsure, show its guess and ask the user to rephrase.

#### Scenario: Low confidence
- **WHEN** the model's confidence for a request is 0.4
- **THEN** no command is shown or run, and the agent asks the user to rephrase, naming its guess

## REMOVED Requirements

### Requirement: Choosing the brain
**Reason**: Replaced by "One brain" (use-gpt-only): the joint model and the transformer are removed.
**Migration**: `--brain gpt` keeps working; other names get a usage error that explains why.

### Requirement: Brain fallback
**Reason**: There is one brain (use-gpt-only); nothing to fall back to.
**Migration**: None. A request the GPT cannot turn into a command is answered "not sure" or in words.
