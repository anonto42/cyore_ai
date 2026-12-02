# Spec Delta

## ADDED Requirements

### Requirement: System and search extras
The catalog SHALL include intents for network adapters and link status, DNS servers, the current
shell, the time zone, counting matching lines in a file, and finding folders by name, each mapped
to a read-only command of an allowlisted program.

#### Scenario: Time zone
- **WHEN** the generator writes the dataset
- **THEN** "what time zone am I in" style sentences are labelled `timezone` with command `date +%Z`
