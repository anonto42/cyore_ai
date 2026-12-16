# Spec Delta

## ADDED Requirements

### Requirement: Learning a tool's commands from its manual
After `learn <tool>` (and its Wikipedia report), when the tool is installed, the agent SHALL
propose reading its manual with `man -P cat <tool>` (shown and confirmed). The commands found
SHALL be shown and saved as learned forms only after the user answers `y` to them; when none are
found, the agent SHALL explain how to teach forms by hand. `learn the <tool> commands` SHALL do
the same without the Wikipedia report.

#### Scenario: Learn the tmux commands
- **WHEN** the user types `learn the tmux commands`, answers `y` to `man -P cat tmux`, and `y`
  to the list shown
- **THEN** forms such as `tmux list sessions` and `tmux ls` → `tmux list-sessions` are saved,
  `tmux kill-server` is listed as left out, and typing `tmux ls` proposes `tmux list-sessions`

#### Scenario: Not saved without yes
- **WHEN** the user answers `n` to the list of commands found
- **THEN** no form is saved, and the agent explains how to teach forms by hand

#### Scenario: A manual with no commands
- **WHEN** the user types `learn ssh` and answers `y` to the report and the manual
- **THEN** the agent finds no commands and says to teach forms such as `teach ssh version = ssh -V`

### Requirement: Reading a manual
The agent SHALL run `man` only as `man -P cat <program>`, with one plain program name. Forms
found in a manual SHALL be fixed commands with no values, SHALL leave out subcommands that end,
delete or change things or run other code, and SHALL pass the same checks as a taught form.

#### Scenario: man with a pager or a file
- **WHEN** the command is `man -P less tmux` or `man -P cat ./page.1`
- **THEN** it is refused

#### Scenario: A risky subcommand
- **WHEN** the tmux manual lists `kill-server` and `send-keys`
- **THEN** neither is offered as a learned form
