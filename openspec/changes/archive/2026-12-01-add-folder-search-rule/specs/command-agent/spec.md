# Spec Delta

## ADDED Requirements

### Requirement: Folder search keeps the folder
A request of exactly the shape "<search verb> <folder> for <word>" SHALL be proposed as
`grep -rn <word> <folder>`.

#### Scenario: Grep a folder
- **WHEN** the user types `grep src for TODO`
- **THEN** the agent proposes `grep -rn TODO src`
