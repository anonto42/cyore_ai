# Spec Delta

## ADDED Requirements

### Requirement: Line editing
At a terminal on Unix, the input box SHALL support ↑/↓ through this session's requests, cursor
movement and deletion keys, Ctrl-C to clear the line, and Tab completion of file and folder names.
The terminal SHALL be restored to its normal mode before the confirmation question and before any
command runs.

#### Scenario: Tab completes a folder
- **WHEN** the folder has a subfolder `agent` and the user types `cd ag` and presses Tab
- **THEN** the line becomes `cd agent/`

#### Scenario: Up recalls the last request
- **WHEN** the user has run `pwd` and presses ↑ in an empty input box
- **THEN** the line shows `pwd`
