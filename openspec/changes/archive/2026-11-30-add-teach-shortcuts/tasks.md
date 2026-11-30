# Tasks

- [x] 1. `agent/src/shortcuts.rs`: store (load, save atomically, normalise), `TeachTool`, `ListShortcutsTool`, `ShortcutTool`, reserved words/prefixes; unit tests for every scenario
- [x] 2. Wire into `Agent::new` (order) and `Settings.shortcuts_file`; `--shortcuts FILE` and the default path in `main.rs`; dry run saves nothing
- [x] 3. Prefix-tool catalog test covers `teach`/`forget`/`shortcuts`
- [x] 4. Docs: `agent/README.md`, README, CHANGELOG; `make check`; `openspec validate add-teach-shortcuts --strict`
