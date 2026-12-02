# Proposal

## Why

The owner wants Cyore to feel like a conversational agent, but built entirely from its own code
and models: no outside providers, no local LLM (the add-local-ai client was removed for this
reason), for low resource use. Two everyday conversation needs can be met that way: follow-ups
("now the same for docs") and greetings ("hi there" was read as `git branch`).

## What Changes

- `FollowUpTool`: "now the same for X", "what about X", "again for X", … propose the last
  command with X in the slot that fits (a file name in `file`, otherwise `dir`, or the only
  slot); for a command without slots, its last argument (added if there is none). The new value
  is a slot, so the safety check applies to it as to the model's values. A test proves no
  dataset sentence is claimed.
- `GreetingTool`: greetings and thanks get Cyore's own short answer, never a command.
- The local-AI client (llm.rs, `ai …`, `--ai`, `--no-ai`) is removed.

## Capabilities

### Modified Capabilities
- `command-agent`: follow-ups and greetings; no local AI.

## Impact
- `agent/src/{tools,agent,shortcuts,help}.rs`, docs; `llm.rs` removed.
