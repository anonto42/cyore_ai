# Spec Delta

## ADDED Requirements

### Requirement: Earlier turns in the prompt
A GPT whose meta says `turns: true` SHALL be prompted with the newest earlier turns of the
conversation before the request, in training-transcript form, keeping as many whole turns as fit
in half the context and dropping the oldest first. A GPT without it SHALL be prompted with the
request alone. Training SHALL set `turns` when the training corpus has multi-turn transcripts.

#### Scenario: Turns that do not fit
- **WHEN** the conversation has more turns than fit in half the context
- **THEN** the prompt holds the newest turns that fit, whole, and the request
