# Spec Delta

## ADDED Requirements

### Requirement: Permission box
At a terminal, the agent SHALL ask about each command with a box offering Yes, Explain it first and
No, chosen with the arrow keys and Enter, a number, `y` or `n`; Esc SHALL mean No. Explain SHALL show
the explanation and ask again. There SHALL be no option to stop asking.

#### Scenario: Esc declines
- **WHEN** the permission box is shown and the user presses Esc
- **THEN** the command does not run and the agent says it was skipped

### Requirement: Stop a running command
At a terminal, a spinner SHALL show while a command runs without output, and Esc SHALL stop a
running process, which is reported as stopped.

#### Scenario: Stop a long ping
- **WHEN** `ping -c 30 127.0.0.1` runs and the user presses Esc
- **THEN** the process is killed and the agent shows "stopped (Esc)"

### Requirement: Slash commands and folding
The agent SHALL accept `/help`, `/status`, `/clear`, `/history`, `/output`, `/shortcuts` and `/exit`.
At a terminal, command output longer than 12 lines SHALL be shown as its first 10 lines and a note,
and `/output` SHALL show it in full.

#### Scenario: See folded output
- **WHEN** `ls -la agent/src` printed 24 lines and the user types `/output`
- **THEN** all 24 lines are shown
