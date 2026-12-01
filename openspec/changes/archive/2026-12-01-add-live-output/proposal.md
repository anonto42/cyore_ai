# Proposal

## Why

Output appeared only when a command finished, so `git clone`, `ping` or a slow `find` looked
frozen for seconds or minutes.

## What Changes

- `Runner::run_live` hands each output line (stdout and stderr, in the order written) to the
  agent while the process runs; the agent prints it in the `⎿` column at once. The captured
  result is unchanged (same caps: 200 lines, 64 KB per stream), so memory, status and tests see
  the same outcome. A line redrawn with `\r` (a progress bar) is shown in its final state.
- Not streamed: built-in programs (they return a whole answer) and Lightpanda pages (cleaned up
  as a whole by `webtext.rs`).

### Invariants
- Nothing about what runs changes: the check, the `y` and the timeout are the same.

## Capabilities

### Modified Capabilities
- `command-agent`: live output.

## Impact
- `agent/src/runner.rs` (channel from the reading threads), `agent/src/agent.rs`, `agent/src/ui.rs`.
