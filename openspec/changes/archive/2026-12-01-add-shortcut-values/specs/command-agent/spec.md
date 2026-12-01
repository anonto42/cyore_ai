# Spec Delta

## ADDED Requirements

### Requirement: Shortcut values
A shortcut phrase MAY contain `{name}` placeholders used in its command. A request that fits the
phrase word for word SHALL propose the command with the request's words filled in, each value
treated as a slot.

#### Scenario: Backup a file
- **WHEN** the user has taught `backup {file} = cp {file} backup/` and types `backup notes.txt`
- **THEN** the agent proposes `cp -n -v notes.txt backup/` after the safety check

#### Scenario: Phrase without a fixed word
- **WHEN** the user types `teach {x} = ls {x}`
- **THEN** nothing is saved and the agent says the phrase needs a fixed word
