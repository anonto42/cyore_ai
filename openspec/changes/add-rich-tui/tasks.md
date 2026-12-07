# Tasks

- [x] 1. Richer rendering (`ui.rs`): `highlight_command` (program/flags/values) used by `proposal`
      and `tool_call`; `markdown` for reports (word-wrapped, colour-safe); unit tests; plain text unchanged
- [x] 2. Slash completion: one command list drives `/help`, the live hint and Tab; `editor.rs`
      completes `/commands` and shows matches under the box; tests
- [x] 3. Live switches: `/brain joint|transformer` reloads the other built-in model, `/theme
      <name>` changes the accent; both show the current value with no argument; tests
- [x] 4. Ctrl-R reverse search (`editor.rs`); the activity spinner already existed (`activity.rs`); tests
- [x] 5. Docs (README, agent/README.md, CHANGELOG), `make check`, `openspec validate add-rich-tui --strict`
