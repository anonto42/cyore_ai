# Spec Delta

## ADDED Requirements

### Requirement: Several values are files or folders
A request SHALL be spread over several values ("show the size of src, logs and notes.txt") only
when every added value is a file or folder: it contains `.`, `/` or `~`, or exists.

#### Scenario: Files
- **WHEN** the user asks "count the lines in notes.txt, data.json and src/main.rs"
- **THEN** it becomes three steps

#### Scenario: Words that belong together
- **WHEN** the user asks "search for cats and dogs"
- **THEN** it is not split into a plan
