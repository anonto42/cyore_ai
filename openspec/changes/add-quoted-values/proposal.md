# Proposal

## Why

Slot values are single words, so `list "My Files"` or `show "notes 2026.txt"` cannot be
expressed: the request is split on spaces, the model sees two words, and the safety check splits
the command on spaces too. Real folders and files often have spaces.

## What Changes

- **Quoted values** in a request (`"…"` or `'…'`, opening at the start of a word and closing at
  the end of one, so the apostrophe in "what's" is not a quote) are replaced, before the model
  sees the request, by a one-word stand-in with the same shape: path-like values (`/` or leading
  `~`) by a path, values with a file extension by a file name, others by a word. The model tags
  the stand-in as usual; the agent then puts the real value back into the slots and the command.
- **One argument with spaces**: inside the command string a space within a value is written as
  an internal marker (U+E000, never typed by users), which `safety::check` turns back into a
  space *after* splitting, so the value stays one argument. The shown command quotes such an
  argument: `ls -la "My Files"`.
- **No silent drop**: if the model's command does not use every quoted value, nothing is proposed
  and Cyore says which value it could not place (otherwise it might act on the wrong folder).
- An unclosed quote gets a clear message.

### Non-goals
- No shell-style escapes (`\"`), no quotes inside quotes, no quoted values for built-in tools
  (`teach`, `scan`, `web`); a quoted value cannot contain `;` or the word `then` as a separate
  word (the step splitter runs first), and shell syntax inside it is still refused.

### Invariants
- Stage 3. Nothing runs without `y`; the safety check still sees every argument, including the
  option-injection check on the real value.

## Capabilities
### New Capabilities
None.
### Modified Capabilities
- `command-agent`: quoted values with spaces.

## Impact
- New `agent/src/quoting.rs`; changed `safety.rs` (marker, display), `tools.rs` (`ModelTool`),
  docs. No dependencies.
