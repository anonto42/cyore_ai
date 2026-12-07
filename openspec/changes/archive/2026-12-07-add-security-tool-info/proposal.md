# Proposal

## Why

The owner wants Cyore to be able to explain how common offensive tools work, not run them. Cyore
already declines these tools; this adds offline, built-in descriptions so "what is sqlmap" or "how
does hydra work" gets a short, factual answer.

## What Changes

- A `SECURITY_TOOLS` table (name, aliases, one-paragraph description) for the 18 tools, and
  `security_tool_info` that answers a definitional question or a bare tool name.
- A `SecurityToolInfoTool`, placed before HelpTool and the model, so it answers rather than the
  scan help topic (whose keyword list includes `nmap`) or the model.
- A `help security-tools` topic. No tool becomes runnable; action requests stay `unknown`.

## Capabilities

### Modified Capabilities
- `command-agent`: describe offensive tools without running them.

## Impact
- `agent/src/help.rs`, `agent/src/tools.rs`, `agent/src/agent.rs`, docs.
