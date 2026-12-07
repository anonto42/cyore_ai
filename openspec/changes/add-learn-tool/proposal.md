# Proposal

## Why

The owner wants to grow Cyore with tools it does not know yet: "learn ssh", teach it how ssh is
used, and have it work with ssh from then on, and have the model trained on it in the next
release. Today a program that is not on the allowlist can never run, and the only way to add one
is to edit `catalog.rs` and `safety.rs` by hand.

Cyore's model cannot write commands, and it must not widen its own allowlist. So the owner
teaches the forms; Cyore checks them, uses them at once, and saves them for training.

Stage: Stage 3 (agent) with a Stage 2 dataset hook.

## What Changes

- `learn <tool>`: checks the tool can be learned, records that Cyore is learning it, says whether
  it is installed, proposes the Wikipedia report about it (shown, needs `y`), then says how to
  teach it. `learned` lists learned tools and their forms; `unlearn <tool>` removes one.
- `teach <phrase> = <command>` whose program is a tool being learned saves a **learned form** (in
  `skills.txt` next to `shortcuts.txt`, `--skills FILE`). A request matching the phrase proposes
  the command (exact phrase or `{name}` values, as for shortcuts), shown, needs `y`.
- Safety (`check_with`): a program that is not on the allowlist passes only when the command is
  exactly one of the learned forms (same words; a `{name}` word equals that request value, one
  word). Never learnable: blocked programs, shells, interpreters, privilege and program
  launchers, package managers and schedulers (`NEVER_LEARN`). A remote shell (ssh, telnet, …)
  form may have at most one non-option word (the destination), so it never runs a command on
  another machine, where Cyore cannot check it. Every rule applies on every use, so a
  hand-edited `skills.txt` gets nothing more.
- Dataset: `dataset --skills FILE` (the Makefile passes the owner's `skills.txt` when it exists)
  adds each learned form as an intent `learned_<tool>_<n>` (training sentences only, from the
  taught phrases with the usual wrappers). Its `{name}` must be a pool name (file, dir, host, …);
  other forms still work in the agent but are skipped for training, with a warning.
- The skills file format and parser live in `dataset::learned`, shared by both crates.

### Non-goals
- Cyore does not invent forms, read man pages or run `<tool> --help`: the owner teaches each form.
- No retraining inside the agent: training stays `make release`.
- Learned forms are not in the dev/test sets (they are the owner's own sentences).

### Invariants
- Nothing runs without `y`. A learned program runs only in a taught form, after every other
  safety rule (blocklist, shell syntax, option injection).
- Same seed and same skills file give the same dataset.

## Capabilities

### Modified Capabilities
- `command-agent`: learn/teach/use learned tools; learned forms in the safety check.
- `command-dataset`: learned forms as training intents.

## Impact
- New `agent/src/skills.rs`, `dataset/src/learned.rs`; `agent/src/safety.rs`, `shortcuts.rs`,
  `agent.rs`, `main.rs`, `tools.rs`, `dataset/src/main.rs`, Makefile, docs, safety rules doc.
