# Proposal

## Why

"grep src for TODO" became `grep -rn TODO .`: both brains dropped the folder in this shape, even
after the grammar and twice the data covered it.

## What Changes

- `FolderSearchTool` (before the model): exactly "<grep|search|scan|look in|…> [the] <folder>
  [folder] for [the word] <word>" becomes `grep -rn <word> <folder>`. Words that cannot be a
  folder ("files", "my", "web", …) leave the step to the model; so do longer sentences.
- Its test runs every dataset phrasing and dev sentence: each one it matches must give exactly the
  dataset's own command.
- Values are slots, so the safety check refuses one that starts with `-`.

## Capabilities

### Modified Capabilities
- `command-agent`: folder search rule.

## Impact
- `agent/src/tools.rs`, `agent/src/agent.rs`, CHANGELOG.
