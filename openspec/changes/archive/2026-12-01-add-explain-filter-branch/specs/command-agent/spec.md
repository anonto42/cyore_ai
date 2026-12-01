# Spec Delta

## ADDED Requirements

### Requirement: Explain a command
Answering `?` at the confirmation SHALL explain each part of the proposed command and ask again,
without running it. `explain <command>` SHALL explain a command without running it.

#### Scenario: Explain before running
- **WHEN** the agent proposes `df -h` and the user answers `?` and then `y`
- **THEN** the explanation is shown, the question is asked again, and `df -h` runs once

### Requirement: Filter the last output
`filter <word>` SHALL show the lines of the last command's output that contain the word, ignoring
case, without running anything.

#### Scenario: Filter processes
- **WHEN** `ps aux` has run and the user types `filter firefox`
- **THEN** only the lines with "firefox" are shown, with how many of all lines they are

### Requirement: Git branch in the status line
The status line SHALL show the git branch of the current folder when it is inside a repository.

#### Scenario: On a branch
- **WHEN** the current folder is in a repository on branch `main`
- **THEN** the status line contains `on main`
