# Choosing slash commands with the arrow keys, and clicking back to the newest output

## Why

The owner reported (2026-12-11): typing `/` shows the commands under the input box, but the
arrow keys cannot choose one (↑/↓ recalled history instead); and while scrolled back, the
"PgDn for newer" notice cannot be clicked to go back to the bottom.

## What Changes

- While the slash menu is open, ↑/↓ move a highlight through it (wrapping round), Enter runs the
  highlighted command and Tab fills it in (to add words after it). Typing narrows the list and
  the highlight starts again at the top. Without the menu, ↑/↓ recall history as before.
- A left click is decoded from the mouse reports the full-screen frame already turns on (for the
  wheel). A click on the notice row while scrolled back jumps to the newest output; it now reads
  "↓ newer: PgDn/click". Clicks elsewhere do nothing.
- Selecting text: the owner also could not select replies to copy them, because mouse reporting
  (on for the wheel) gives drags to Cyore instead of the terminal. Cyore now selects itself:
  drag over the conversation to highlight, let go to copy through the terminal (OSC 52, the
  escape tmux and Neovim use; no clipboard program runs). `/copy` copies the last output.
  Shift+drag still gives the terminal's own selection in most terminals.
- Thinking and streaming: the owner saw no sign of the model working and the answer arrived in
  one piece. Now "✻ Thinking… (2s · esc to stop)" shows while the model works, its words appear
  as it writes them (live.rs, `generate_with`), and Esc stops it. Replies also keep their line
  breaks and indentation, which code answers need.
- The `?` key list names all of these.

## Impact

- `agent/src/editor.rs` (menu keys, click decoding), `agent/src/frame.rs` (highlighted menu,
  click handling), `agent/src/screen.rs` (notice row position, jump), `agent/src/agent.rs` (keys, `/copy`), new
  `agent/src/clipboard.rs` (base64, OSC 52), `agent/src/main.rs` (?1002h: drag reports).
