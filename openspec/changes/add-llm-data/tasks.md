# Tasks

- [x] 1.1 `dataset/src/llm/format.rs`: `Conversation`, `Format` (names, aliases, detection), readers and writers, with round-trip tests
- [x] 1.2 `dataset/src/llm/source.rs`: command example and GPT transcript → `Conversation` (reply styles, steps, output, unknown), with tests
- [x] 1.3 `dataset/src/llm/check.rs`: line, schema, secret, personal-data, duplicate and leak checks, with tests (dates, IPs, `ps` output do not match)
- [x] 1.4 `dataset/src/llm/split.rs`: seeded, prompt-grouped split, with tests
- [x] 1.5 `dataset/src/bin/llm-data.rs`: `export | check | split | convert` CLI, atomic writes, argument tests
- [x] 1.6 `make llm-data`; export both sources in every format and `check` them all on the real data
- [x] 2.1 `.agents/skills/teach-cyore-tool/SKILL.md` and `.agents/skills/llm-dataset/SKILL.md`, linked from `.claude/skills/`
- [x] 2.2 Docs: `dataset/README.md`, `.agents/shared/agent-startup.md`, `AGENTS.md`
- [x] 2.3 `make check` green; `openspec validate add-llm-data --strict`
