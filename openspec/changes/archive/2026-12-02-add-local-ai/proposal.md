# Proposal

## Why

The owner asked to "talk like a normal AI agent". Cyore's own brains choose among 59 command
kinds; they cannot hold a conversation, reason, or handle requests outside their templates.
Comparable offline tools (pls, ask, ShellGen) use a local LLM through Ollama or llama.cpp, but
run its commands with little or no checking.

## What Changes

- `llm.rs`: an optional client for a local Ollama server (`127.0.0.1:11434`, standard library
  HTTP/1.1 over TCP, JSON via the existing `serde_json`). Only loopback hosts are allowed: the
  conversation never leaves the machine.
- When Cyore's own model has no command (unsure, out of scope, missing value), or the user types
  `ai <anything>`, the request goes to the local model with a system prompt (the folder, the
  allowed programs, "one command in a ```sh block, or a short answer") and the last 6 exchanges,
  so follow-ups ("now the same for src") work.
- A command in the reply becomes a normal proposal: `safety::check` (allowlist, blocklist,
  argument rules, no shell syntax) and `y`, exactly like any other. Text is shown as an answer.
- Without Ollama nothing changes; `ai …` says how to install it. Options: `--ai MODEL`,
  `--no-ai`; the default model is the first installed one (a "coder" model preferred).

### Non-goals
- No cloud AI, no API keys, no bundled LLM (the 3 MB binary stays 3 MB).

### Invariants
- Nothing runs without `y`; an AI-written command gets no exemption from any rule.

## Capabilities

### Modified Capabilities
- `command-agent`: local AI conversation.

## Impact
- New `agent/src/llm.rs`; `agent/src/{tools,agent,main,help}.rs`, safety.md, docs.
