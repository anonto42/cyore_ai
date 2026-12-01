# Tasks

- [x] 1. `tools.rs`: `Decision::ChangeDir`, `CdTool`, `CommandTool` + English word lists; unit tests; catalog test (claimed ⇒ same program)
- [x] 2. `agent.rs`: working folder + `cd -`, `cd` failure stops the rest, prompt (folder, `took`, `❯`, colour), git network timeout; tests
- [x] 3. `runner.rs`: `Runner::run` takes the working folder; `ProcessRunner` uses `current_dir`; test
- [x] 4. `main.rs`: request words end option parsing; start folder and colour setting
- [x] 5. `ui.rs`: agent-style screen (banner, input box, `●`/`⎿`/`✓`/`✗`), terminal width via `libc`; tests
- [x] 6. Docs: `agent/README.md`, `safety.md`, CHANGELOG, `docs/USAGE.md`; `make check`; `openspec validate add-shell-mode --strict`
