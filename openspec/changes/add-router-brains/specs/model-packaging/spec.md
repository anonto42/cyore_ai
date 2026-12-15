# Spec Delta

## ADDED Requirements

### Requirement: Embedded router
When `model-q8.bpk` and `meta.json` exist in `data/models/router` (or `$CYORE_ROUTER_DIR`) at build
time, the `cyore` binary SHALL contain them, next to the GPT when one is present. Either brain MAY
be missing: the build SHALL succeed with none, one or both, and `cyore` SHALL use what it has.

#### Scenario: Router only
- **WHEN** `cyore` is built with a quantized router and no GPT
- **THEN** it runs from one file and proposes the router's commands

#### Scenario: Built without models
- **WHEN** the workspace is built on a fresh clone with no dataset or model
- **THEN** the build and tests succeed

### Requirement: Router in the release
`make release` SHALL train and quantize the router before building `cyore`, and SHALL build a
router-only binary when `GPT=0` is given and no GPT exists. The release workflow SHALL train the
router once, in the job that trains the GPT, and every platform build SHALL embed that router.

#### Scenario: Cheap release build
- **WHEN** `make release GPT=0` runs on a checkout with no GPT
- **THEN** it finishes without GPT training and `target/dist/cyore` contains the router
