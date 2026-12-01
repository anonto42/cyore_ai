# Spec Delta

## ADDED Requirements

### Requirement: Typo correction
Before the model reads a request, the agent SHALL replace an unknown plain lowercase word of at least
6 letters by the only known word one edit away with the same first letter, SHALL say so in the
proposal's reason, and SHALL keep the typed word wherever the model used it as a value.

#### Scenario: Misspelled question
- **WHEN** the user asks `how many comands i have`
- **THEN** the model reads `how many commands i have` and the agent answers with its help

#### Scenario: Names unchanged
- **WHEN** the user mentions `Comands.txt` or `~/comands`
- **THEN** the word is passed to the model unchanged
