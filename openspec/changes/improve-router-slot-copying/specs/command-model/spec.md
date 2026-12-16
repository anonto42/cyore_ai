# Spec Delta

## ADDED Requirements

### Requirement: Router slot word swap
Router training SHALL, with probability `slot_swap`, show a slot value in a training batch as a
random word id from the router's vocabulary instead of its shape token, using the seeded `Rng`.
Context words SHALL NOT be swapped, and evaluation and prediction SHALL NOT be augmented.
`intent train-router --slot-swap P` SHALL set the probability, whose default is chosen on the
development set.

#### Scenario: Only slot values, only in training
- **WHEN** a batch with one context word and one slot value is built for training with `slot_swap` 1
- **THEN** the slot value's id is a vocabulary word id and the context word's id is unchanged

#### Scenario: Evaluation unchanged
- **WHEN** the same batch is built for evaluation
- **THEN** no id is changed

#### Scenario: Reproducible
- **WHEN** two batches are built with the same seed and `slot_swap` 0.5
- **THEN** they are identical
