# Spec Delta

## ADDED Requirements

### Requirement: Choosing the brain
`cyore` SHALL accept `--brain joint` (default) or `--brain transformer`. With `transformer` it
SHALL interpret requests with the seq2seq transformer, loaded from the binary when embedded or
from disk otherwise; every proposal SHALL still pass the safety check and need `y`. An unknown
brain SHALL be a usage error.

#### Scenario: Transformer brain
- **WHEN** the user runs `cyore --brain transformer --dry-run show the files in Projects`
- **THEN** the transformer interprets the request and the agent shows `ls -la Projects` without running it

#### Scenario: Default unchanged
- **WHEN** the user runs `cyore` without `--brain`
- **THEN** the joint model interprets requests, as before

#### Scenario: Bad brain name
- **WHEN** the user runs `cyore --brain gpt`
- **THEN** cyore prints a usage error and exits with a non-zero status
