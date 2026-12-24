# Command output explained by rules, not by the GPT

## Why

Of 80 explanations the installed GPT would show on dev, 2 were the true one, and after the
stricter check (add-log-reading) 5 of the 7 left were still wrong. An explanation must be right
to be useful, and these outputs have fixed formats.

## What Changes

- `agent/src/readings.rs`: rules for `df`, `du`, `lsblk`, `free`, `ps`, `uptime`, `uname`,
  `nproc`, `ip addr`, `ss`, `ls -l`, `wc`, `git status`, `whoami` and `id`.
- "what does this mean?" uses them (and `logs.rs`). For other commands Cyore says which it can
  explain. The GPT no longer explains output.

## Invariants

- Nothing runs without `y`; every name and number is taken from the output.

## Stage

Stage 3 (agent). Follows add-log-reading.
