# Proposal

## Why

Questions about the world were guessed as commands: "who was Napoleon" → `uptime` (0.95),
"tell me about black holes" → `lscpu` (1.00), or "not sure" for "who is Alan Turing".

## What Changes

- `knowledge_topic`: "who is/was …", "what is/are …", "tell me about …", "define …", "explain …",
  minus questions about the user or this machine (my, your, this, here, …).
- `world_question`: such a question whose subject starts with a word the model has never seen is
  a Wikipedia search, before the model guesses. A test runs every dataset phrasing (two value
  sets) and dev sentence: none is claimed.
- When the model has no command for a knowledge question, the Wikipedia search is proposed too.
- Still shown, still confirmed with y.

## Capabilities

### Modified Capabilities
- `command-agent`: world questions.

## Impact
- `agent/src/tools.rs`, `agent/src/help.rs`, docs.
