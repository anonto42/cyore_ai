# Spec Delta

## ADDED Requirements

### Requirement: Find files by type
The catalog SHALL have a `find_by_type` intent whose command is `find {dir=.} -name *.{ext}`,
for requests that name a file type by its extension word.

#### Scenario: Extension word
- **WHEN** the request is "find all pdf files in Downloads"
- **THEN** the example's command is `find Downloads -name *.pdf`

### Requirement: Slot after fixed text
A command template SHALL allow a required slot after fixed text in the same word (`*.{ext}`),
filled as the text followed by the value and matched only by a word that starts with the text.

#### Scenario: Matching back
- **WHEN** `find . -name *.pdf` is matched against `find {dir=.} -name *.{ext}`
- **THEN** the slot `ext` is `pdf`

### Requirement: Compressing and wiping are out of scope
Requests to compress, archive or extract folders, and to delete or wipe everything in a folder,
SHALL be `unknown` examples.

#### Scenario: Compress
- **WHEN** the request is "compress the photos folder"
- **THEN** it is an `unknown` example, with no command
