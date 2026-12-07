# Proposal

## Why

Cyore's shell already looks like Claude Code / Codex: an agent transcript, a rounded input box
and permission menu, a line editor with history and Tab completion, slash commands, a footer with
the folder and branch. The owner wants it to *feel* as feature-rich as those tools. Four gaps stand
out, and all four can be closed offline, with the standard library, without growing the footprint.

Stage: Stage 3 (the agent).

## What Changes

Delivered and committed in four tested increments, in this order:

1. **Richer rendering** (`ui.rs`). Colour the proposed command by part — program, flags/options,
   and values read differently — so a command is scannable at a glance. Render research reports
   with light Markdown: `#`/`##` headings bold, `- ` bullets, `**bold**` and `` `code` `` inline.
   Both are pure functions with unit tests; plain text is unchanged when colour is off or output
   is piped.
2. **Slash-command completion** (`editor.rs`, `agent.rs`). When the line starts with `/`, the
   matching commands appear under the box as you type (like codex/claude), and Tab completes the
   command (the longest shared start, or the full name when one matches). A single source of truth
   for the command list drives completion, the live hint, and the `/help` text.
3. **Live switches** `/brain` and `/theme` (`agent.rs`). `/brain joint|transformer` reloads the
   other built-in model without restarting; `/theme <name>` changes the accent colour. `/brain`
   and `/theme` with no argument show the current value and the choices.
4. **Reverse history search and an activity indicator** (`editor.rs`, `agent.rs`, `activity.rs`).
   Ctrl-R searches earlier requests as you type (newest match shown, Ctrl-R again steps back,
   Enter accepts, Esc cancels). While a slow command runs (a scan, a web fetch), a small spinner
   with elapsed seconds shows Cyore is working, cleared when output arrives.

### Non-goals
- No new dependency, no change to the model or the safety layer.
- No multi-line editor, no mouse, no alternate screen buffer: the transcript stays plain,
  pipe-safe and testable.
- The interactive pieces stay Unix-only, like the existing line editor; piped input is unchanged.

### Invariants
- The same text renders with no ANSI when colour is off or output is piped; every rule stays
  unit-testable.
- `/brain` only ever loads one of Cyore's own built-in models; it never reaches the network and
  changes nothing about the safety check.
- Standard library only; the single-binary footprint is unchanged.

## Capabilities

### Modified Capabilities
- `command-agent`: the terminal UI — command highlighting, Markdown reports, slash-command
  completion, `/brain` and `/theme`, Ctrl-R search, and the activity indicator.

## Impact
- `agent/src/ui.rs` (highlighting, Markdown), `agent/src/editor.rs` (slash completion, Ctrl-R),
  `agent/src/agent.rs` (command list, `/brain`, `/theme`, wiring, spinner), `agent/src/activity.rs`
  (spinner). README, agent/README.md, CHANGELOG.
