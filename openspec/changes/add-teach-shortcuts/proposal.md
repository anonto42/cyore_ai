# Proposal

## Why

The model knows 50 fixed commands and misreads about a third of unfamiliar phrasings. Users
have their own frequent commands ("deploy site" → `git push origin main`). Teaching Cyore a
phrase gives an exact, reliable mapping today, without retraining, and keeps every safety rule.

## What Changes

- `teach <phrase> = <command>` saves a shortcut; `forget <phrase>` removes it; `shortcuts`
  lists them. Typing a saved phrase (whole step, any case, trailing `?!.` ignored) proposes its
  command, which is checked, shown and confirmed like any other.
- A command is only saved if it passes `safety::check` at teach time (allowlist, blocklist, no
  shell syntax); it is checked again every time it is used, so editing the file by hand cannot
  get past the safety layer.
- Phrases that would shadow built-ins (`help`, `quit`, `again`, …) or tool prefixes (`web`,
  `scan ports`, `teach`, …) are refused.
- Stored in `$XDG_CONFIG_HOME/cyore/shortcuts.txt` (default `~/.config/cyore/shortcuts.txt`),
  one `phrase = command` per line; `--shortcuts FILE` overrides; in `--dry-run` nothing is saved.

### Non-goals
- No new programs on the allowlist; a shortcut cannot run what Cyore could not run anyway.
- No arguments/placeholders in shortcuts (a later change could add `{x}`).

### Invariants
- Stage 3. Nothing runs without `y`; `safety::check` stays the single choke point.

## Capabilities

### New Capabilities
None.

### Modified Capabilities
- `command-agent`: user shortcuts.

## Impact
- New `agent/src/shortcuts.rs`; changed `tools` wiring in `agent.rs`, `main.rs` (option, path),
  docs. No dependencies.
