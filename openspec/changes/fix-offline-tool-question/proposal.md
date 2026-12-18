# Offering to learn a program after its site is declined

## Why

The owner tested (2026-12-18) "what is tmux", then learning tmux, then using it. With a `y` to
reading tmux's official site it worked end to end, but with an `n` (or no network) Cyore said
"Skipped." and stopped: it never offered to learn tmux from its manual, which is on this machine
and needs no network. `do you know tmux` and `learn tmux` already go on to the manual after an
`n` to the site, so the same question asked as "what is tmux" was the odd one out.

## What Changes

- "what is <installed program>" reads the program's official site (shown, needs y) and then, read
  or not, offers to learn it from its manual when it is installed, learnable and not yet learned.
  Reading the manual is still shown and needs its own `y`; an `n` there stops as before.
- `read_tool` no longer reports whether anything was read (no caller uses it now).

## Impact

- `agent/src/agent.rs` (the `ReadTool` step, `read_tool`).
- `agent/scenarios/learn.txt`: the "what is tmux" flow, declined site, then learning and using tmux.
