# Tasks: add-tool-catalog-learning

- [ ] 1. Add license/attribution notices in `dataset/external/` for `kali-toolkit`, `kali-command`, and `kalibench`.
- [ ] 2. Add `dataset/src/bin/tool-catalog-import.rs` and `make tool-catalog-import`, with unit tests for placeholder mapping, shell-syntax rejection, and deduplication.
- [ ] 3. Generate `dataset/external/tool-catalog.txt` from `data/external/` and inspect sample tools (`nmap`, `sqlmap`, `nikto`, `hydra`, `gobuster`).
- [ ] 4. Add `agent/src/tool_catalog.rs` with unit tests.
- [ ] 5. Add `teach_all_target` (including `comands` typo) and `learn_from_catalog` fallback in `agent/src/skills.rs`, `agent/src/shortcuts.rs`, and `agent/src/agent.rs`, with unit tests.
- [ ] 6. Verify router training with learned `nmap` forms and compare dev accuracy before/after.
- [ ] 7. Run `make check` and `openspec validate add-tool-catalog-learning --strict`.
