# Spec Delta

## ADDED Requirements

### Requirement: Findings bound to evidence
`finding <description>` SHALL save the description bound to the last command that ran, its outcome,
the folder it ran in, and its captured output. When no command has run, Cyore SHALL save nothing
and say there is no evidence to bind yet. A finding SHALL be one Markdown file under the findings
folder, SHALL work for the session in a dry run without being written, and SHALL be bounded in
number like notes.

#### Scenario: Saving a finding after a command
- **WHEN** a command has run and the user types "finding login form has no rate limit"
- **THEN** a finding is saved whose evidence is that command, its outcome and its output

#### Scenario: Nothing to bind yet
- **WHEN** no command has run and the user types "finding something"
- **THEN** Cyore says there is no evidence to bind yet and saves nothing

### Requirement: Listing and reading findings
`findings` SHALL list saved findings with their id, status, description and command. `findings <n>`
SHALL show one finding in full, including the captured output that proves it. `findings forget <n>`
SHALL remove one. Each finding SHALL carry a status that starts as `open`.

#### Scenario: Listing
- **WHEN** the user types "findings"
- **THEN** each saved finding is listed with its id, status, description and command

#### Scenario: Reading one
- **WHEN** the user types "findings 1"
- **THEN** finding 1 is shown with its description, status, command, outcome and captured output
