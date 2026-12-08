# Tasks

- [x] 1. `ui.rs`: terminal height (`ws_row` via TIOCGWINSZ, `$LINES`/24 fallback); unit tests
- [x] 2. `screen.rs` (new): `Screen` — in-memory conversation buffer (ANSI-aware wrap/width),
      scroll offset with follow-tail, partial-line handling, `frame(input, indicator)` render,
      resize reflow/clamp; unit tests for buffer, wrapping, scroll clamp, follow-tail, partial,
      clear, resize reflow
- [x] 3. `editor.rs`: decode PageUp/PageDown, Ctrl-Up/Ctrl-Down and SGR mouse-wheel into scroll
      keys (`ScrollUp`/`ScrollDown`/`PageUp`/`PageDown`), ignored by the line itself; tests for the
      new key decoding
- [x] 4. `frame.rs` (new) + `agent.rs`: in the full-screen frame route output through the `Screen`
      buffer and redraw (`FrameWriter`); the pinned input box with scrolling reuses the line editor
      (`Frame::read_line_framed`); confirmations are typed in the box (`FrameReader`); `update` and
      `/update` run `upgrade::run`; the background check's result shows as the indicator; the arrow-
      key menu, spinner and output folding are off in the frame (they assume the terminal's layout);
      the plain streamed path is unchanged
- [x] 5. `upgrade.rs`: `check_latest() -> Option<String>` (non-interactive: fetch the latest
      installer, read the stamped version, return it when newer than `VERSION`; silent on any
      failure) and the pure `newer_version` helper; tests
- [x] 6. `main.rs`: alternate-screen + mouse-reporting guard around the session (restored on return
      and on panic); spawn the background check thread; `run_framed` entry when at a terminal on Unix
- [x] 7. Docs (agent/README.md, README, CHANGELOG), `make check`,
      `openspec validate add-fullscreen-viewport --strict`
