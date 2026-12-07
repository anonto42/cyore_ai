# Proposal

## Why

Today a `research X` / `web X` report, and every command's output, is shown once and then thrown
away. If the owner looks something up, closes Cyore, and wants it again tomorrow, they have to
fetch it all over again. The owner asked for a way to keep what Cyore finds and recall it later —
"like `.agents/` does", but for Cyore itself at runtime.

The resource-friendly answer is **memory, not learning**. The brain is trained offline, quantised
to int8 and frozen in the binary; it cannot and should not update itself at runtime (that would
need training machinery and break reproducibility). A vector-database RAG stack (an embedding
model plus an index plus a generative model) is exactly the heavyweight thing this project avoids.

Instead: a tiny **notebook**. Cyore saves what it finds to small local text files and searches
them with a plain keyword ranking in standard Rust — kilobytes on disk, no new crate, no extra RAM,
no generation. It only ever *shows* the saved notes; nothing is summarised or invented.

Stage: Stage 3 (the agent).

## What Changes

- A notebook store (`agent/src/notes.rs`): one small Markdown file per note under
  `~/.config/cyore/notes/` (header: title, date, source; body: the text). Atomic writes, like
  shortcuts and learned tools; never written in `--dry-run`; bounded (keep the newest `MAX_NOTES`,
  prune the oldest) so it cannot grow without limit on a small PC.
- `remember <title>`: saves the **last output** (a research report, a listing, any command's
  output) as a note under `<title>`. Re-remembering a title updates that note. Refuses when there
  is nothing to save, and in `--dry-run`.
- `recall <query>`: ranks the saved notes by keyword overlap (term frequency over whitespace
  tokens, standard library only) and shows the top matches with a snippet and their source.
  `recall` with no query lists every note (title and date). It runs nothing and proposes nothing.
- A one-line hint after a research report ("`remember <topic>` to keep this") so the feature is
  discoverable.
- `remember` / `recall` are reserved so a shortcut cannot shadow them (`shortcuts.rs`).
- `--notes DIR` on `cyore` to choose the folder (default
  `$XDG_CONFIG_HOME/cyore/notes` or `~/.config/cyore/notes`), mainly for tests.

### Non-goals
- No runtime learning: the model is not retrained or changed by what is remembered. Feeding saved
  notes back into the dataset for an offline `make release` retrain is a separate, later change.
- No generation over notes: `recall` shows the real saved text, it does not summarise it (the tiny
  brain writes command templates, not prose).
- No vector database, no embedding model, no new crate.
- No network: `recall` searches only local notes; `remember` saves what was already fetched.

### Invariants
- Notes are data: they are never executed, and a note's text is never read as a command.
- Nothing is saved in `--dry-run`; writes are atomic (temp file then rename).
- The notebook is bounded (`MAX_NOTES`); the oldest notes are pruned first.
- `~/.config/cyore/` is the only place touched; `recall`/`remember` run and propose nothing.
- Minimal footprint: standard library only, no new dependency.

## Capabilities

### Modified Capabilities
- `command-agent`: the notebook — `remember` and `recall`.

## Impact
- New `agent/src/notes.rs`; `agent/src/lib.rs`, `agent/src/agent.rs` (Settings, tool wiring),
  `agent/src/main.rs` (`--notes`, default folder), `agent/src/shortcuts.rs` (reserved words),
  `agent/src/tools.rs` (report hint). README, docs/USAGE.md, CHANGELOG, safety rules.
