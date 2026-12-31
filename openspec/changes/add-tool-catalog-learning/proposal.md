# Auto-learn CLI tools from vetted local tool-command datasets

## Why

When the user asks `learn nmap` on a machine where `nmap` is not installed (no local manual page),
Cyore reads the tool's README and stops with a hint to run `teach <phrase> = <command>` one form
at a time. Asking `teach nmap all the comands` then prints the shortcut syntax error because
`TeachTool` requires `=`.

Cyore already has three permissively-licensed CLI command datasets downloaded in `data/external/`:
- `darkknight25/KALI_LINUX_TOOLKIT_DATASET` (MIT)
- `RISys-Lab/KaliBench` (CC-BY-4.0)
- `Sakib323/kali-command` (MIT)

Together they cover ~1,000+ tools, including `nmap` (31 concrete commands in `kali-toolkit` and
72 templated/concrete commands in `sakib-kali-command`). Cyore can import these into a compact,
checked-in tool catalog (`dataset/external/tool-catalog.txt`) and offer a tool's known forms
whenever its local manual/`--help` is missing or empty—still behind a single explicit `y`.

## What Changes

- **Importer (`dataset/src/bin/tool-catalog-import.rs`, `make tool-catalog-import`):** reads
  the three local files in `data/external/` (no network access), filters out multi-line commands,
  shell metacharacters, bogus tool names, `NEVER_LEARN`/blocked programs, and duplicate forms;
  normalizes safe `<placeholder>` tokens (`<target-IP>` → `{host}`, `<file>` → `{file}`, etc.)
  only when the phrase also carries the matching slot placeholder; caps entries per tool (40); and
  writes `dataset/external/tool-catalog.txt` in the existing `dataset::learned` format.
- **License/attribution notices:** `dataset/external/LICENSE-kali-toolkit`,
  `dataset/external/LICENSE-kali-command`, and `dataset/external/ATTRIBUTION-kalibench`.
- **Built-in catalog lookup (`agent/src/tool_catalog.rs`):** embeds
  `dataset/external/tool-catalog.txt` via `include_str!` and parses it lazily on demand with
  `dataset::learned::parse` (zero new dependencies, zero startup cost).
- **Auto-learn fallback (`agent/src/agent.rs`):** in `learn`, when no local manual is available
  or `learn_from_manual` yields 0 forms, checks `tool_catalog::forms(tool)`. If found, lists
  them and saves all of them into `skills.txt` after a single explicit `y`.
- **Natural `teach` / `learn` routing (`agent/src/skills.rs`, `agent/src/shortcuts.rs`):**
  recognizes requests without `=` such as `teach nmap all the commands`, `teach nmap all the
  comands`, `teach nmap commands`, `teach me nmap`, `learn nmap all the commands`, and routes
  them to `LearnTool` instead of printing the shortcut usage error.
- **Router training:** learned tools saved in `skills.txt` are already picked up by
  `make commands-data` → `make router-train` → `make router-quantize`.

### Non-goals

- Downloading new multi-GB corpora or fine-tuning Qwen3.5-0.8B locally (not feasible on this
  CPU/GT 710 machine).
- Dumping all 1,000+ catalog tools directly into the tiny BiGRU router at once (would blow up
  intent count and degrade accuracy). Tools enter the router when the user learns them.
- Weakening human-in-the-loop confirmation (`y`).

### Invariants

- Nothing is saved or executed without showing the exact list/command and receiving `y`.
- Programs in `NEVER_LEARN` and `BLOCKED_PROGRAMS` are excluded from the catalog and still
  refused by `not_learnable`.
- Zero new Cargo dependencies; `dataset::learned::parse` is reused directly.
- Every source dataset stays inside its license (MIT / CC-BY-4.0) with notices in
  `dataset/external/`.

## Stage

Stage 2 (dataset importer + learned-tool training data) and Stage 3 (agent auto-learning UX).

## Overlap

Extends `add-learn-tool` and `add-self-learning`. Reuses `dataset/src/learned.rs` and
`agent/src/skills.rs`.
