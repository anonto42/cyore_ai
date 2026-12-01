# Spec Delta

## ADDED Requirements

### Requirement: Default training size
With default settings the generator SHALL write 300 training examples per intent and 600 for
`unknown`.

#### Scenario: Default run
- **WHEN** `make commands-data` runs with default settings
- **THEN** the training file has 15,900 examples
