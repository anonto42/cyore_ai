# Spec Delta

## ADDED Requirements

### Requirement: Questions about Cyore
The catalog SHALL include an `about_cyore` intent for questions about Cyore's tools and abilities
("what can you do", "how many tools do you have", "who are you"). Its command SHALL be the label
`cyore help`, which is never executed.

#### Scenario: Ability question labelled
- **WHEN** the generator writes the dataset
- **THEN** sentences such as "what can you do" are labelled `about_cyore` with command `cyore help`

### Requirement: Out-of-scope weight
The generator SHALL write twice `--per-intent` training examples for `unknown` and `--per-intent`
for every other intent.

#### Scenario: Default counts
- **WHEN** the generator runs with `--per-intent 150`
- **THEN** `unknown` has 300 training examples and every other intent has 150
