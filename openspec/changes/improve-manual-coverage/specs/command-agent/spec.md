## ADDED Requirements

### Requirement: Options found by their description
When no learned phrase fits a request that names a learned tool, the agent SHALL propose a learned
option only if its manual description says every meaningful word of the request and exactly one
option fits best, and SHALL show that description.

#### Scenario: A table
- **WHEN** column is learned and the user says "make a table of people.txt with column"
- **THEN** `column -t people.txt` is proposed

#### Scenario: Another subject
- **WHEN** eza is learned and the user says "list docs with details using eza"
- **THEN** `eza -M docs` ("Show mount details") is not proposed
