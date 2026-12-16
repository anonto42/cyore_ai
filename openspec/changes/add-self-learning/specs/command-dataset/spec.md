# Spec Delta

## ADDED Requirements

### Requirement: One intent per learned command
When learned forms become training intents, all phrases for the same command of the same tool
SHALL be phrasings of one intent.

#### Scenario: A name and a short name
- **WHEN** `tmux list sessions` and `tmux ls` both map to `tmux list-sessions`
- **THEN** the generator makes one `learned_tmux_<n>` intent with both phrasings
