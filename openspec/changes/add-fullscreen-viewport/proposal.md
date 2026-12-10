# Full-screen viewport and update indicator

## Why

The agent prints output as ordinary terminal lines: the conversation grows down the real terminal
and scrolls in its native scrollback, with only the rounded input box redrawn in place at the
bottom. The owner wants a self-contained screen instead — a fixed frame whose conversation scrolls
inside it, the input box pinned at the bottom — and, on that input box, a sign that a newer release
is on GitHub, with a command to update.

## What Changes

- **Full-screen viewport (interactive TTY only).** On an interactive terminal, `cyore` runs on the
  alternate screen laid out like a terminal coding agent, with no outer border: a welcome header (a
  small `>_` logo beside the name, version, brain and folder) and the scrollable conversation at
  the top; pinned at the bottom, the `❯` input line between two rules and the status line
  (`? for shortcuts`, folder, git branch) under it. (A first cut drew a bordered `╭─ cyore ─╮`
  box; the owner asked for the borderless agent look before release.) The conversation is kept in an in-memory
  line buffer and a window of it is drawn; it never scrolls the real terminal. PageUp/PageDown,
  Ctrl-Up/Ctrl-Down and the mouse wheel scroll the content; new output snaps back to the bottom. The
  frame tracks terminal resizes. On exit (and on error/panic) the alternate screen, cursor and mouse
  modes are restored, so the terminal is left exactly as it was found.
- **Update indicator + command.** At startup a background thread asks GitHub once for the latest
  release (non-blocking, silent when offline, no personal data sent). If it is newer, the row
  above the input line shows `vX.Y.Z ⬆ /update` at the right. `/update` (and the typed word `update`) runs the existing
  confirmed upgrade flow (`upgrade.rs`); it is shown and needs `y` like every other action.
- **Nothing changes for non-interactive use.** When input or output is not a terminal (pipes,
  scripts, tests, Windows without a TTY), output stays plain streamed lines exactly as today, and no
  network call is made. The full-screen path is gated on the same condition as the raw-mode line
  editor (`settings.line_editor`).

### Non-goals

- No TUI framework or new crate; the screen is hand-written ANSI over `std` + the `libc` already
  used for terminal size and raw mode (Stage 3). Footprint stays tiny.
- No change to the model, the safety choke point, or the confirm-before-run rule.
- The update check never downloads or runs anything on its own; only `/update`/`update` does, after
  `y`.

## Impact

- Affected specs: `command-agent` (ADDED: full-screen viewport; update indicator and command).
- Affected code: new `agent/src/screen.rs` (alternate buffer, scrollback, frame render, scroll);
  `agent/src/ui.rs` (terminal height; frame/indicator helpers); `agent/src/editor.rs` (render into
  the pinned input region; scroll keys and mouse-wheel decoding); `agent/src/agent.rs`
  (`run_interactive` drives the screen; `update`/`/update`; background check wiring);
  `agent/src/upgrade.rs` (a non-interactive `check_latest()` for the indicator); `agent/src/main.rs`
  (start/stop the screen; spawn the check). Docs: `agent/README.md`, README, CHANGELOG.
- No new dependency. Existing tests (non-TTY) are unaffected; new unit tests cover the screen buffer,
  scrolling, frame layout, resize, and the update-indicator formatting.
