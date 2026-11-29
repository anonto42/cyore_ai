# Spec Delta

## ADDED Requirements

### Requirement: Synonym variants
The generator SHALL replace each training-sentence word that belongs to a synonym group in
`SYNONYMS` with another member of that group with probability `P_SYNONYM`, never touching a
slot placeholder. No word SHALL belong to two groups. The same seed SHALL give the same
dataset.

#### Scenario: A synonym is swapped
- **WHEN** the generator varies "show the biggest files in {dir}" with `P_SYNONYM` set to 1
- **THEN** the result contains "largest" instead of "biggest" and still contains `{dir}`

#### Scenario: A word in two groups
- **WHEN** a word is listed in two synonym groups
- **THEN** catalog validation reports an error and no files are written

### Requirement: Third development batch
The catalog SHALL hold a third batch of hand-written development sentences: 2 per command
intent and 5 for `unknown`, written and scored before the change's other catalog or generator
edits, and reported separately from the earlier batches.

#### Scenario: Batch size
- **WHEN** the dataset is generated
- **THEN** the development set has 105 more sentences than before this change
