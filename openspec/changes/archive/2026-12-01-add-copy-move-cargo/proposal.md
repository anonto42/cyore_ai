# Proposal

## Why

In shell mode, the most common commands after `ls` and `git` (copying, moving, building a Rust
project) were refused: `cp`, `mv` and `cargo` were not on the allowlist.

## What Changes

- `cp` and `mv` are allowed with an argument rule (`check_copy_move`): only `-r -R -p -v -n`
  (`mv`: `-v -n`), at least a source and a destination, never `/` or a system folder
  (`SYSTEM_DIRS`). `check` always adds `-n` (never overwrite) and `-v` (list what was done); both
  are in the command shown before `y`. A silent run means the destination existed and was kept,
  which the agent says.
- `cargo` is allowed with `check_cargo`: only build, check, test, run, fmt, clippy, doc, tree,
  new, init, bench, metadata, version. install, publish, login, clean, update, add and remove are
  refused.
- Timeouts: cargo at least 600 s, cp/mv at least 300 s.
- Plain-English "copy this file" stays out of scope (the model's `unknown`); typing `cp` works.

### Invariants
- Nothing runs without `y`; no overwrite is possible through Cyore; `rm` stays blocked.

## Capabilities

### Modified Capabilities
- `command-agent`: copy, move and cargo.

## Impact
- `agent/src/safety.rs`, `agent/src/agent.rs` (timeouts, note), `agent/src/help.rs`, docs,
  `.agents/shared/rules/safety.md`.
