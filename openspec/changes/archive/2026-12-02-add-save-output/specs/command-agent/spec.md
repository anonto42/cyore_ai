# Spec Delta

## ADDED Requirements

### Requirement: Save the last output
`save it to <file>` SHALL show how much will be written where, and after `y` write the last
command's output to a new file. It SHALL NOT overwrite an existing file and SHALL refuse the root
and system folders.

#### Scenario: Report saved
- **WHEN** the user types `give me a report about the Eiffel Tower and save it to eiffel.txt` and answers `y` twice
- **THEN** the report is shown and `eiffel.txt` holds it

#### Scenario: No overwrite
- **WHEN** `listing.txt` exists and the user types `save it to listing.txt`
- **THEN** nothing is written and the agent says the file exists
