# Spec Delta

## ADDED Requirements

### Requirement: Output is explained by rules
The agent SHALL explain the last command's output only with rules written for that command, taking
every name and number from the output. It SHALL NOT use a language model for it.

#### Scenario: A nearly full disk
- **WHEN** `df -h` shows `/` at 99% and the user asks "what does this mean?"
- **THEN** the agent names that disk, its free space and 99%, and advises to free space

#### Scenario: A command without rules
- **WHEN** the user asks "what does this mean?" after `lscpu`
- **THEN** the agent says it cannot explain that output and lists the commands it can explain
