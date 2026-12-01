# Spec Delta

## ADDED Requirements

### Requirement: Questions about the world
A question such as "who was …" or "tell me about …" whose subject starts with a word the model has
never seen, or for which the model has no command, SHALL be proposed as a Wikipedia search. A
question about the user or this machine SHALL be left to the model.

#### Scenario: Historical question
- **WHEN** the user asks `who was Napoleon`
- **THEN** the agent proposes the Wikipedia search for `Napoleon`

#### Scenario: Local question
- **WHEN** the user asks `what is the date`
- **THEN** the agent proposes `date`
