# Proposal

## Why

↑ and ↓ only reached requests typed in the current session; after `quit` they were gone.

## What Changes

- `history.rs`: requests are appended to `$XDG_CONFIG_HOME/cyore/history` (default
  `~/.config/cyore/history`), created with mode 0600 on Unix; the last 500 are loaded at start.
  `quit`/`exit`/`bye` are not saved. Saving errors are ignored (never stop Cyore).
- `Settings::history_file`; `main` sets the default path.

## Capabilities

### Modified Capabilities
- `command-agent`: saved history.

## Impact
- New `agent/src/history.rs`; `agent/src/agent.rs`, `agent/src/main.rs`, docs.
