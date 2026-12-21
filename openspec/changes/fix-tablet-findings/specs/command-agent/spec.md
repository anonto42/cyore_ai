# Spec Delta

## ADDED Requirements

### Requirement: Everyday English is not run as a typed command
A line that starts with a program's name SHALL NOT be taken as a typed command when a later word
is a contraction (`i'm`, `don't`) or `im`.

#### Scenario: A question that starts with "which"
- **WHEN** the user types "which os i'm using"
- **THEN** no `which` command is proposed and the request goes to the brains

### Requirement: Common slips in short words
Typo correction SHALL fix a fixed list of common slips in short words ("wich" → "which") when the
slip is not a word the model knows and the correction is.

#### Scenario: "wich"
- **WHEN** the user types "wich os i'm using"
- **THEN** the model reads "which os i'm using"

### Requirement: Software the user has
A question about how many or which tools, programs or apps the user has ("how many tools i have")
SHALL be answered with the installed-software count, not with Cyore's own tool overview.

#### Scenario: "how many tools i have"
- **WHEN** the user asks "how many tools i have"
- **THEN** the read-only `packages` count is proposed
