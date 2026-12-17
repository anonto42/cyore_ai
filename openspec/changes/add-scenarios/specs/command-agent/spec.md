# Spec Delta

## ADDED Requirements

### Requirement: Scenario tests of the real agent
The project SHALL keep scenario cases for every feature, run against the real `cyore` binary
with its embedded models, each in a fresh configuration, with `make scenarios`.

#### Scenario: Running the scenarios
- **WHEN** the owner runs `make scenarios` with trained models
- **THEN** every case runs and the failures are listed with the end of their output

### Requirement: Typed commands are never guessed at
A line whose first word is a blocked program followed only by options, paths or "now", or an
installed program that is not allowed followed by command syntax, SHALL be treated as a typed
command and refused by the safety check, never turned into another command by a model.

#### Scenario: Shutdown
- **WHEN** the owner types `shutdown now`
- **THEN** Cyore refuses it as blocked and proposes nothing
