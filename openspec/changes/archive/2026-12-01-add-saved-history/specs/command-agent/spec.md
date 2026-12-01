# Spec Delta

## ADDED Requirements

### Requirement: Saved history
Requests typed in the input box SHALL be appended to a history file readable only by the user, and
↑ SHALL reach the last 500 of them in a later session. `quit`, `exit` and `bye` SHALL NOT be saved.

#### Scenario: Recall after restart
- **WHEN** the user typed `pwd`, quit, and starts Cyore again and presses ↑
- **THEN** the input box shows `pwd`
