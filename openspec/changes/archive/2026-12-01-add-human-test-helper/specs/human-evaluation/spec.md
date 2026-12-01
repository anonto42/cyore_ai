# Spec Delta

## ADDED Requirements

### Requirement: Guided writing of the human test set
`make human-add` SHALL ask for a request, its intent and its value words, append only lines that
pass the human test set parser, and SHALL NOT read or print the existing contents of the file.

#### Scenario: One request added
- **WHEN** the user enters `how many lines are in notes.txt?`, intent `count_lines` and value `notes.txt`
- **THEN** the line `count_lines  how many lines are in [file: notes.txt]?` is appended
