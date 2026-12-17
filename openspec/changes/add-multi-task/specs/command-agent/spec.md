# Spec Delta

## ADDED Requirements

### Requirement: Several tasks in one sentence
The agent SHALL split a request into tasks at the numbers of a numbered list, and at "and",
"also", "plus", "after that" and commas when every part is a request it is sure of on its own,
and SHALL run each task as a step of its own, shown, checked and confirmed separately.

#### Scenario: Two tasks joined by and
- **WHEN** the owner types "show disk space and list the files"
- **THEN** `df -h` and `ls -la` are proposed as steps 1 and 2, each needing y

#### Scenario: Plan and summary
- **WHEN** a request has three steps and the owner answers y, n, y
- **THEN** the plan lists the three steps first, and the summary says "2 ran, 1 skipped"

#### Scenario: One task with and in it
- **WHEN** the owner types "search for cats and dogs"
- **THEN** it is read as one request, not split
