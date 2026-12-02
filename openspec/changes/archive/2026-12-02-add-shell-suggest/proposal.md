# Proposal

## Why

Comparable tools (ShellGen Ctrl+G, ShellGPT Ctrl+L, Warp `#`) work inside the user's own shell:
type a description at the prompt, press a key, get the command on the line. Cyore only worked in
its own screen.

## What Changes

- `cyore --suggest <request>`: the same tools and safety check, but the checked command is
  printed as a shell line (arguments single-quoted when needed) and nothing runs. A refusal or
  "not sure" prints the reason and exits 1. Built-ins are refused (they exist only inside cyore).
- `cyore --shell-init zsh|bash`: prints a key binding for Ctrl+G that replaces the typed line
  with the suggestion, or shows the reason.
- `Agent::suggest`, `shell_quote`; safety.md rule for suggest mode.

### Invariants
- Cyore runs nothing in suggest mode; the user runs the shown line with Enter.

## Capabilities

### Modified Capabilities
- `command-agent`: shell suggestion.

## Impact
- `agent/src/{agent,main,help}.rs`, `.agents/shared/rules/safety.md`, docs.
