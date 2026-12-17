# Spec Delta

## ADDED Requirements

### Requirement: Plain answers instead of guesses
The agent SHALL NOT propose a command the GPT guessed when the router is sure the request is
not one it supports, or when every word is unknown to both brains; it SHALL say so instead.
Requests to copy, move, rename, delete or format files, and requests with shell syntax, SHALL
be answered in words, never with a proposed command.

#### Scenario: Deleting a file
- **WHEN** the owner types "remove notes.txt"
- **THEN** Cyore says it doesn't delete anything, and nothing is proposed

#### Scenario: Shell syntax
- **WHEN** the owner types `echo hi > x.txt`
- **THEN** Cyore says `>` is shell syntax and that it runs no shell

### Requirement: A sentence as a note
`remember that <sentence>` SHALL save the sentence as a note, titled by its first words.

#### Scenario: Remembering a fact
- **WHEN** the owner types "remember that the backup runs on friday"
- **THEN** a note "the backup runs on friday" is saved and `recall backup` finds it
