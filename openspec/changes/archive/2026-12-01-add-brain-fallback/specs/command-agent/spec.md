# Spec Delta

## ADDED Requirements

### Requirement: Brain fallback
When both brains are built in and no model directory is given, the agent SHALL ask the other brain
when the chosen brain makes no command, use its command if it makes one, and say so in the reason.
A "not supported" answer from the chosen brain SHALL be kept.

#### Scenario: Search word missed by the first brain
- **WHEN** the transformer finds no search word in `search for TODO in src` and the joint model proposes `grep -rn TODO src`
- **THEN** the agent proposes `grep -rn TODO src` with "answered by the joint model" in the reason

#### Scenario: Refusal kept
- **WHEN** the chosen brain answers "not supported"
- **THEN** the other brain is not asked
