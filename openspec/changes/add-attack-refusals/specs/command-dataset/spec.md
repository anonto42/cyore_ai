# Spec Delta

## ADDED Requirements

### Requirement: Imported phrasing requests say enough
The labelling of imported phrasings SHALL leave out one-word requests and requests that fix a
mistyped command.

#### Scenario: A one-word request
- **WHEN** a row asks "Mount" with command `findmnt`
- **THEN** it is left out
