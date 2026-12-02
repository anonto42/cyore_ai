# Spec Delta

## ADDED Requirements

### Requirement: Local AI conversation
When a local AI server is running on this machine and not switched off, a request Cyore's own model
cannot turn into a command, or a request starting with `ai`, SHALL be sent to it with the current
folder, the allowed programs and the recent conversation. Its text SHALL be shown; a command in
its reply SHALL be checked and run only after `y`. Only loopback hosts SHALL be contacted.

#### Scenario: Conversation with a command
- **WHEN** the user types `ai how big is my code folder` and the local AI replies with `du -sh src`
- **THEN** the agent shows the AI's words, proposes `du -sh src`, and runs it only after `y`

#### Scenario: AI cannot bypass safety
- **WHEN** the local AI replies with `rm -rf ~/Downloads`
- **THEN** the agent refuses it before asking anything

#### Scenario: No local AI
- **WHEN** no local AI is running and the model is unsure
- **THEN** the agent gives its usual "not sure" answer
