# Tasks

- [x] 1. `agent/src/notes.rs`: `NoteStore` (load, save atomic, prune to `MAX_NOTES`, search), with tests
- [x] 2. `RememberTool` (`remember <title>` saves the last output; refuses when empty / dry-run) and `RecallTool` (`recall <query>` ranks notes; `recall` lists them), with tests
- [x] 3. Wire into `agent.rs` (Settings `notes_dir`, tool order) and `main.rs` (`--notes`, default folder); reserve `remember`/`recall` in `shortcuts.rs`
- [x] 4. Report hint ("`remember <topic>` to keep this") after a research report
- [x] 5. Docs (README, USAGE, CHANGELOG, safety rules), `make check`, `openspec validate add-agent-memory --strict`
