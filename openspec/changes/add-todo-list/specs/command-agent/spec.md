# Spec Delta

## ADDED Requirements

### Requirement: A to-do list
The agent SHALL keep a to-do list the owner edits with `todo` commands or plain words, saved in
`todo.txt` unless in a dry run, and SHALL never propose or run a command for it.

#### Scenario: Adding and finishing an item
- **WHEN** the owner types "add call mom to my todo list" and then "mark 1 as done"
- **THEN** the item is saved as `[x] call mom` and `todo` lists it as done

#### Scenario: Not a dataset request
- **WHEN** the owner types "remove notes.txt"
- **THEN** it is not read as a to-do request
