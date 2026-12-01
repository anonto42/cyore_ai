# Spec Delta

## ADDED Requirements

### Requirement: Live output
While a confirmed process runs, the agent SHALL show each output line as soon as it is written,
within the same output limits, except for built-in programs and web pages, which are shown when
they finish.

#### Scenario: Ping shows replies as they come
- **WHEN** the user runs `ping -c 4 127.0.0.1` and answers `y`
- **THEN** each reply line appears about one second after the previous one, before the command ends
