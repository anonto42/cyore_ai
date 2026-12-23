# Training data for other models and tools

## Why

Cyore's dataset generator (`dataset/`) makes data in Cyore's own shapes: router examples
(`text`/`tokens`/`tags`/`intent`/`slots`/`command`) and GPT transcripts (`<|user|>…<|cyore|>…`).
The owner wants to reuse that work, and the same care, when making training data for other
models and services: fine-tuning a hosted or open LLM on Cyore's requests, or building a fresh
dataset on any topic. The owner also wants a repeatable way to teach Cyore a new tool
without rereading the catalog every time.

Today, getting data out means hand-written one-off scripts with no checks. A file with a broken line,
an empty answer, a leaked API key or the same prompt in both train and validation is only found
when a fine-tuning job fails, or never.

## What Changes

- New program `llm-data` in the `dataset` crate (`make llm-data ARGS=…`), with four subcommands:
  - `export`: convert Cyore's command dataset (`data/commands/`) or GPT corpus (`data/gpt/`)
    into a standard fine-tuning format: `messages` (OpenAI / ChatML / Hugging Face chat),
    `sharegpt`, `alpaca`, `prompt-completion` or `gemini`. Splits become `train`, `validation`
    and (for the command dataset) `test`.
  - `check`: validate any JSONL file in those formats (or `dpo`): one JSON object per line,
    the format's required fields, non-empty text, a correct turn order, no secrets (API keys,
    tokens, private keys), no exact duplicate rows, and no prompt shared between files (a
    train/validation leak). Likely personal data (emails, phone numbers) and repeated prompts
    are warnings; `--strict` makes warnings fail too.
  - `split`: split one JSONL file into `train.jsonl` and `validation.jsonl` with the seeded RNG,
    keeping every copy of a prompt on the same side.
  - `convert`: rewrite a JSONL file from one chat format into another.
- Two agent skills in `.agents/skills/` (tool-neutral; Claude Code picks them up through
  `.claude/skills/` links):
  - `teach-cyore-tool`: the steps for teaching Cyore a new tool or service (a `skills.txt`
    section for a quick local lesson, or a catalog intent for the shipped models), each ending
    in the existing validation and `make commands-data`.
  - `llm-dataset`: the steps for building a dataset on any topic for any LLM service: agree on
    format and size, write varied examples, then `llm-data split` and `llm-data check`.

## Non-goals

- No change to Cyore's own dataset, catalog, models or agent. `export` only reads them.
- No uploading or fine-tuning: the tools write and check files; sending them to a service
  stays the owner's step.
- No DPO export: Cyore has no rejected answers, and making some up would be invented data.
  `check` still validates DPO files written elsewhere.

## Invariants

- Reproducibility: `export` and `split` are deterministic (same input and seed, same files).
- Evaluation integrity: `export` never reads `dataset/human_test.txt` or `human.jsonl`. Exported
  splits keep their roles (Cyore's test split stays a test split).
- Minimal footprint: no new dependency (serde/serde_json are already the generator's); nothing
  enters the shipped `cyore` binary.

## Stage

Stage 2 tooling (the dataset crate). It builds on add-command-dataset and add-tiny-gpt (the
corpus format). No active change overlaps: the open agent-side work (fix-tablet-session) does
not touch `dataset/`.

## Impact

- New: `dataset/src/llm/` (formats, sources, checks, split), `dataset/src/bin/llm-data.rs`,
  `.agents/skills/{teach-cyore-tool,llm-dataset}/`, `.claude/skills/` links.
- Changed: `dataset/src/lib.rs` (module), `Makefile` (`llm-data` target), `dataset/README.md`,
  `.agents/shared/agent-startup.md`, `AGENTS.md`.
