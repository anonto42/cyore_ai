# Spec Delta

## ADDED Requirements

### Requirement: Quoted values with spaces
A quoted value in a request SHALL be treated as one value: the model SHALL see a one-word stand-in
of the same shape, and the proposed command SHALL contain the real value as a single argument,
shown in double quotes. If the command does not use every quoted value, no command SHALL be
proposed. An unclosed quote SHALL produce a message and no command.

#### Scenario: Folder with a space
- **WHEN** the user types `show the files in "My Files"` in dry-run mode
- **THEN** the agent shows `ls -la "My Files"` and the program `ls` would receive the single argument `My Files`

#### Scenario: Apostrophe is not a quote
- **WHEN** the user types `what's in "Old Photos"`
- **THEN** only `Old Photos` is treated as a quoted value

#### Scenario: Value not used
- **WHEN** the model's command for a request with a quoted value does not contain that value
- **THEN** no command is proposed and the agent names the value it could not place

#### Scenario: Unclosed quote
- **WHEN** the user types `list "My Files`
- **THEN** the agent says the quote is not closed and proposes nothing

#### Scenario: Shell syntax inside quotes
- **WHEN** the user types `show the files in "a;b c"`
- **THEN** no command is run
