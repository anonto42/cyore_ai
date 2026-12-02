# Spec Delta

## ADDED Requirements

### Requirement: Follow-ups
A request such as "now the same for X" or "what about X" SHALL propose the last command with X in
place of its value, checked and confirmed like any other proposal.

#### Scenario: Same for another folder
- **WHEN** the last command was `du -sh agent` and the user types `now the same for dataset`
- **THEN** the agent proposes `du -sh dataset`

### Requirement: Greetings are not commands
Greetings and thanks SHALL get a short answer from Cyore and SHALL NOT be proposed as commands.

#### Scenario: Hi there
- **WHEN** the user types `hi there`
- **THEN** the agent says hello and proposes nothing
