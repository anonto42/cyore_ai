# Spec Delta

## ADDED Requirements

### Requirement: Router model
The `intent` crate SHALL provide the router, the joint network (embedding, bidirectional GRU,
intent head, slot-tag head). `intent train-router` SHALL train it on the training split with the
seeded `Rng`, keep the epoch with the best development exact match, and save `model.bpk` and
`meta.json` into `data/models/router/`. The test split SHALL NOT be used for training or choosing.

#### Scenario: Train with defaults
- **WHEN** `make router-train` runs with the command dataset present
- **THEN** it prints per-epoch loss and development scores, saves the router, and says how to evaluate it

#### Scenario: Missing dataset
- **WHEN** `intent train-router` runs and the dataset files do not exist
- **THEN** it exits with a non-zero status and a message that includes `make commands-data`, without panicking

#### Scenario: Reproducible
- **WHEN** the router is trained twice with the same seed on the same data
- **THEN** both runs give the same per-epoch numbers

### Requirement: Router prediction
Given one request, the router SHALL return its most likely intent, the intent's probability as
confidence, the three most likely intents, the slot values copied verbatim from the request, and
the intent's template filled with them. It SHALL return no command, with the reason, when the
intent is `unknown`, the confidence is below the threshold, or a required slot was not found.

#### Scenario: Names are copied as typed
- **WHEN** the router reads "show me the files in Pictures" and tags `Pictures` as the folder
- **THEN** the command is `ls -la Pictures`

#### Scenario: Unsure
- **WHEN** the most likely intent's probability is below the threshold
- **THEN** there is no command and the reason lists the top guesses

### Requirement: Router int8 copy
`intent quantize-router` SHALL write `model-q8.bpk` (one int8 scale per row) next to the router,
report both sizes and the development intent and command accuracy of both, and the int8 accuracy
SHALL be within 1 percentage point of the f32 router's on the development set.

#### Scenario: Quantize
- **WHEN** `make router-quantize` runs after `make router-train`
- **THEN** `model-q8.bpk` exists and its printed development accuracies are within 1 point of the f32 ones

### Requirement: Routed evaluation
`intent eval-routed` SHALL score, on the development set, the routed pair: the router's command
when it made one, otherwise the GPT's prediction. It SHALL print intent and command accuracy for
the router alone, the GPT alone and the routed pair, and how many requests each brain answered.

#### Scenario: Compare
- **WHEN** `intent eval-routed --set dev` runs with both models trained
- **THEN** it prints three rows of scores and the share of requests the router answered
