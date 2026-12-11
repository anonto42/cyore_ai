# Remove the `xor` crate

## Why

`xor` was the first Stage 1 exercise: a 2-layer sigmoid network with hand-written backpropagation
that learns the XOR truth table. Its lessons were carried into `mnist` (rewritten there at a larger
scale) and everything after it. Nothing depends on it: `cyore`, the models and the dataset never use
it. Yet every GitHub release still ships an `xor` binary next to `cyore`, `make build`/`make run`
and the Docker image default to it, and `cargo test --workspace` builds it. The owner decided to
delete it completely (2026-12-11).

## What Changes

- **BREAKING (for the repository, not for `cyore` users):** the `xor/` crate is deleted and removed
  from the workspace (`Cargo.toml`, `Cargo.lock`).
- Releases no longer ship an `xor` binary (`.github/workflows/release.yml`).
- `make <target>` and the Dockerfile default to `CRATE=mnist` instead of `xor` (the remaining
  Stage 1 crate; its binary is named after the crate, as the targets assume).
- The `xor-network` capability spec is removed.
- Docs and agent rules stop describing `xor` as a current crate (README, AGENTS.md, CONTRIBUTING,
  docs/, templates, `.agents/shared/`). Where history matters (`mnist` was written after it), the
  text says `xor` was the first exercise and was removed. Archived OpenSpec changes are left as the
  history they are.

### Non-goals

- No change to `mnist` or to any Stage 2–4 crate, model, dataset or the `cyore` binary.
- The "from scratch in Stage 1" rule stays, now applying to `mnist` alone.
- The name "xorshift" (the RNG every crate uses) is unrelated and stays.

### Invariants

- `cargo test --workspace` and `make check` stay green.
- The `cyore` binary is byte-for-byte unaffected in behaviour (it never contained `xor` code).

## Stage

Stage 1 (housekeeping of a finished milestone).

## Overlap

No overlap with active changes; `add-tiny-gpt` touches neither `xor` nor the files changed here
except README/AGENTS.md/CHANGELOG text in different sections.

## Impact

- Removed spec: `xor-network`.
- Removed code: `xor/`.
- Edited: `Cargo.toml`, `Cargo.lock`, `Makefile`, `Dockerfile`, `.github/workflows/release.yml`,
  `.github/ISSUE_TEMPLATE/bug_report.md`, `.github/PULL_REQUEST_TEMPLATE.md`, `README.md`,
  `AGENTS.md`, `CONTRIBUTING.md`, `CHANGELOG.md`, `docs/{ARCHITECTURE,USAGE,TESTING,RELEASES,MODEL_SURVEY}.md`,
  `mnist/README.md`, `.agents/shared/{agent-startup.md,rules/git.md,memory/project-status.md}`.
