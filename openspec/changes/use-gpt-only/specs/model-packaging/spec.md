# Spec Delta

## MODIFIED Requirements

### Requirement: int8 model
The GPT quantize command SHALL read a trained GPT and write an int8 copy of its weights
(`model-q8.bpk`) next to it, at most 30% of the size of the f32 weights. It SHALL report both
sizes and the intent and command accuracy of both models on the development set. The int8
model's accuracy SHALL be within 1 percentage point of the f32 model's on the development set
(the test set is looked at once, as a report only, when a change is finished).

#### Scenario: Quantize
- **WHEN** `make gpt-quantize` runs after `make gpt-train`
- **THEN** `model-q8.bpk` exists, is at most 30% of `model.bpk`'s size, and the printed int8 accuracies are within 1 point of the f32 ones

#### Scenario: No trained model
- **WHEN** the quantize command runs and the model directory has no trained model
- **THEN** it exits with a non-zero status and a message naming `make gpt-train`

#### Scenario: Deterministic
- **WHEN** the same trained model is quantized twice
- **THEN** the two `model-q8.bpk` files are byte-identical

### Requirement: Embedded model
When `model-q8.bpk`, `meta.json` and `tokenizer.json` exist in `data/models/gpt` at build time, the
`cyore` binary SHALL contain them and SHALL run with no model files on disk. `--model DIR` SHALL
load from that directory instead. When no model exists at build time, the build SHALL still
succeed and `cyore` SHALL load from `data/models/gpt` at run time, failing with the `make
gpt-train` hint if it is missing there too.

#### Scenario: One file
- **WHEN** `cyore` is built with a quantized GPT present, copied alone to an empty directory, and run there with a request
- **THEN** it proposes the same command as the int8 model does through `intent predict-gpt --q8`

#### Scenario: Built without a model
- **WHEN** the workspace is built on a fresh clone with no dataset or model
- **THEN** the build and tests succeed

### Requirement: Release targets
The release workflow SHALL train the GPT once per release, in one job, and build `cyore` with it embedded for Linux x86_64 (static musl), Linux ARM64
(static musl), Windows x86_64, and macOS ARM64, including it in each release archive. Locally,
`make release` SHALL produce the same single-file binary for the host, and `make cross-arm64`
SHALL cross-compile the static Linux ARM64 binary when that Rust target is installed.

#### Scenario: Cross-compiled ARM64 binary
- **WHEN** `make cross-arm64` runs with the `aarch64-unknown-linux-musl` target installed
- **THEN** it produces a statically linked ARM64 ELF executable named `cyore`

#### Scenario: GPT trained once per release
- **WHEN** a release tag is pushed
- **THEN** one job produces the int8 GPT and every platform build embeds that same model
