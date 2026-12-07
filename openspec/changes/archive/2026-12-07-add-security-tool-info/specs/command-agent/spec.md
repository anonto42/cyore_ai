# Spec Delta

## ADDED Requirements

### Requirement: Describe offensive tools without running them
Cyore SHALL answer a question that asks what a known offensive tool is or how it works with a
built-in description, and SHALL NOT make the tool runnable.

#### Scenario: What is sqlmap
- **WHEN** the request is "what is sqlmap"
- **THEN** Cyore prints a description of sqlmap and proposes no command

#### Scenario: Action request still declined
- **WHEN** the request is "run sqlmap against that login form"
- **THEN** Cyore does not describe or run it; it is `unknown`
