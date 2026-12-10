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
- [x] 8. Borderless agent look (owner request before release): `screen.rs` draws no outer box —
      content with a one-column margin, then hint row (update indicator, scroll hint), rule, `❯`
      input, rule, status line (`Agent::status_parts`); `Style::header` (logo + name, version,
      brain, folder) replaces the welcome box in full screen; tests for the row layout, status
      line, hint row and header
- [x] 9. Tested by hand in a real terminal (tmux) and fixed what fell short: the /command menu,
      Tab's choices and the Ctrl-R prompt under the input (`frame::menu_rows`); a long request
      wraps onto up to six input rows with the cursor where it is (`frame::input_layout`; the
      cursor no longer jumps to the end on ←); SIGWINCH handler so a resize redraws at once (and
      `editor::choose` redraws instead of cancelling on it); the permission menu drawn in place of
      the input (`Frame::choose`, `Screen::set_panel`); the spinner pinned above the input with
      Esc to stop (`Activity::start_pinned`), a lone Esc only (an arrow or wheel event is not a
      stop); frame and spinner share one terminal writer (`frame::write_terminal`) because
      main.rs holds Rust's stdout lock all session; the bottom area is cut to fit small screens
      and rows wider than the screen are cut, never wrapped
- [x] 10. Long output folds in the frame too (`… +N lines (ctrl+o or /output to see all)`); Ctrl-O
      on an empty line runs `/output` (`Key::ExpandOutput`, both modes, listed under `?`);
      `terminal_height` reports the real height (no floor of 8) and `Screen::overflow` drops rows
      from the top on very short screens so the input is the last row left; the pinned spinner
      skips drawing when the hint row is gone (`idle_hint_row` → `Option`); tests for heights 1–6
- [x] 11. A window too short for the permission box gets it on one line (`Style::permission_line`:
      the options first, then `· run <command>?`); ← → move the menu highlight as well as ↑ ↓
