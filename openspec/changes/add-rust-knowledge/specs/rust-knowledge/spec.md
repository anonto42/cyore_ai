# Spec Delta

## ADDED Requirements

### Requirement: Verified examples
Every example in `rust-kb/src/` SHALL be a module of the `rust-kb` crate that compiles with the
pinned toolchain, passes `cargo clippy -- -D warnings`, uses only the standard library and no
`unsafe`, and has at least one test of the code in its answer.

#### Scenario: Workspace check
- **WHEN** `make check` runs
- **THEN** every example is compiled, linted and tested, and any failure fails the check

### Requirement: Example format
Each example file SHALL begin with `//!` header lines: one `title:`, at least three `ask:` lines
(training questions), at least one `dev:` line (held-out question, different from every `ask:`),
and one `explain:` paragraph; the answer SHALL be the code between `// --- answer ---` and
`// --- end ---`, at most 1,400 bytes, so a question and its answer fit the GPT's context.

#### Scenario: Bad header
- **WHEN** an example has no `dev:` line or an answer over the limit
- **THEN** the dataset tests fail, naming the file and the problem

### Requirement: Explanations state costs
A data-structure or algorithm example SHALL state its time (and, where it matters, space)
complexity in its explanation.

#### Scenario: Complexity stated
- **WHEN** a `dsa/` example is parsed
- **THEN** its explanation contains a big-O cost
