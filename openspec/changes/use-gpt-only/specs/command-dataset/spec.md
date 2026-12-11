# Spec Delta

## ADDED Requirements

### Requirement: Learned tools in the GPT corpus
`gpt-corpus --skills FILE` (passed by `make gpt-data` and `make release` when the owner's skills
file exists) SHALL accept the commands of learned tools in exactly their taught forms, the same
rule the agent's safety check applies, and SHALL still refuse every other command whose program is
not on the allowlist. Training requests with names, learned ones included, SHALL also appear with
made-up names, so the GPT learns to copy the names it is given.

#### Scenario: Taught tool
- **WHEN** the skills file teaches `tree of {dir} = tree {dir}` and the dataset was generated with it
- **THEN** the corpus builds and contains `tree <name>` commands for many different names

#### Scenario: Untaught shape
- **WHEN** a corpus command is `tree -a src` and only `tree {dir}` was taught
- **THEN** the corpus build fails, naming the command
