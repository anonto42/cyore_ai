# Spec Delta

## ADDED Requirements

### Requirement: Trusted GPT answers
A command the GPT proposes for a request the router passed on SHALL be shown only when the GPT is
at least 0.9 sure of it, and an explanation of output SHALL be shown only when every number in it
appears in that output.

#### Scenario: An unsure guess
- **WHEN** the user asks "open the pod bay doors" and the GPT guesses `ip route` at 0.71
- **THEN** no command is proposed

#### Scenario: An explanation with numbers the output does not have
- **WHEN** the user asks "what does this mean?" after `df -h` and the GPT's reading gives other numbers
- **THEN** Cyore says it can't explain the output reliably and shows no reading
