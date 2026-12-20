# Spec Delta

## ADDED Requirements

### Requirement: Options described in lowercase
An option entry whose description starts in lowercase after the manual's wide gap SHALL be read as
an option without a value when it follows another option entry, and SHALL NOT be read as an option
when it follows a row that is not one.

#### Scenario: od's formats
- **WHEN** od is learned and the user asks "dump notes.txt as hex with od"
- **THEN** `od -x notes.txt` is proposed

### Requirement: No phrase from a negation
A learned form SHALL NOT get a phrase from a description that starts with a negation.

#### Scenario: nl
- **WHEN** nl is learned and the user asks "show notes.txt with line numbers using nl"
- **THEN** `nl notes.txt` is proposed, not `nl -p notes.txt`
