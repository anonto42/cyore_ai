# Spec Delta

## ADDED Requirements

### Requirement: Research topic vocabulary
The `{topic}` slot's training pool SHALL cover a broad spread of subject kinds, not only brands, so
the model learns `web_research` by its wording rather than by memorising specific topic tokens. Every
training topic SHALL be a single word, SHALL NOT be an allowlist program name, and SHALL NOT appear in
the held-out (`test`) topic pool.

#### Scenario: Topics are varied, not only brands
- **WHEN** the dataset is generated
- **THEN** the `{topic}` training pool includes research subjects that are not brands (for example a
  science, a place and a hobby), each a single word

#### Scenario: Held-out topics stay unseen
- **WHEN** the dataset is generated
- **THEN** no training topic equals any topic in the held-out pool, and generation still drops any
  training sentence equal to a dev or test sentence
