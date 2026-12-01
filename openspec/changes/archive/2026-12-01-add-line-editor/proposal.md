# Proposal

## Why

The input box read whole lines from the terminal, so the arrow keys printed `^[[A`, there was no
way back to an earlier request, and file names had to be typed in full.

## What Changes

- `editor.rs`: a small line editor. Keys are decoded from raw terminal bytes (`decode`) and
  applied to a buffer (`LineEditor`): ↑ ↓ history of this session's requests, ← → Home End,
  Backspace Delete, Ctrl-A/E/U/K/W, Ctrl-C clears the line, Ctrl-D on an empty line ends input.
  Tab completes the file or folder name before the cursor (`complete`): one match in full,
  several as far as they agree, otherwise the choices are shown in the status line.
- The terminal is switched to raw mode (`libc` termios, Unix only) only while a request is
  typed; dropping the guard restores it, before the y/n question and before any command runs.
- The input row scrolls sideways instead of wrapping, so the box stays one row tall.
- Used only when stdin and stdout are terminals on Unix; otherwise lines are read as before.

### Invariants
- Typing never runs anything: the edited line goes through the same tools, check and `y`.

## Capabilities

### Modified Capabilities
- `command-agent`: line editing.

## Impact
- New `agent/src/editor.rs`; `agent/src/agent.rs` (input box, history), `agent/src/main.rs`.
