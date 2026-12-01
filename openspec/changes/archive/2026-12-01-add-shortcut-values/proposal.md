# Proposal

## Why

Shortcuts were fixed phrases: `teach backup notes = cp notes.txt backup/` worked for one file
only. A shortcut for "back up this file" needs a value.

## What Changes

- `{name}` placeholders in a shortcut's phrase and command. Each stands for one word of the
  request (or a quoted value with spaces) and is filled into the command; the values are slots,
  so the safety check refuses one starting with `-`.
- Teach-time rules: placeholders are whole words, appear once in the phrase, the phrase has at
  least one fixed word, the command uses only the phrase's placeholders; the command must pass
  `safety::check` with a sample value. Use-time: the filled command is checked again, as always.
- Matching: an exact phrase first; then phrases with placeholders that fit word for word, the
  one with most fixed words winning.

## Capabilities

### Modified Capabilities
- `command-agent`: shortcut values.

## Impact
- `agent/src/shortcuts.rs`, `agent/src/help.rs`, docs.
