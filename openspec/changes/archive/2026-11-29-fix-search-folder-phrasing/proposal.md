# Proposal

## Why

While testing the web tool (2026-11-29), `cyore` turned "search src for TODO" into
`grep -rn TODO .`: right intent (`search_text`, 0.99), but the folder `src` was dropped, so it
searches the wrong place. Probing showed this happens for every plain folder word in that
position (`src`, `docs`, `notes`, `vendor`), even though `src` and `docs` are training values,
while "search for TODO in src" and "look in src for TODO" work.

Cause: the `search_text` grammar only has the target-first order ("search for {text} [in
{dir}]"). Nothing teaches the common verb-folder-target order "search {dir} for {text}". The
development sentence of that shape passes only because its folder, `~/work`, *looks* like a
path, which the shape tokens recognise.

## What Changes

- Add one general phrasing line to `search_text` in `dataset/src/catalog.rs`:
  `do: (search|scan) [the] {dir} [folder] for [the (word|text|string)] {text}`.
- Regenerate the dataset, retrain (seed 42), quantize, and rebuild `cyore` with the new
  embedded model.
- Record development results before and after, and the final test look, in
  `project-status.md`.

### Non-goals

- No change to the other 19 development errors (wrong intents, other missing slots). They
  belong to the open `add-intent-model` accuracy work.
- No `grep {dir} for {text}` line, although "grep src for TODO" fails the same way: a test
  sentence has the form "grep the code in {dir} for {text}", and adding a near-identical
  training line would inflate the test score (evaluation rule 3). Left as a known miss.
- No model, tokenizer or training-setting change.

### Invariants

- Learning-plan stage: Stage 2 (dataset and model).
- Evaluation rules (`.agents/shared/rules/evaluation.md`): only development data and probe
  sentences written during this work guide the change; test is looked at once, at the end,
  and recorded; the human set is not read.
- Development intent and command accuracy must not drop (before: 94.4% / 92.5%). If they do,
  the old model is restored and the change is recorded as a miss. *Outcome: seed 42 dropped to
  92.9% / 92.1% (4-seed average: command 92.8% → 93.0%, intent 94.6% → 94.1%); the owner
  explicitly chose to keep the fix (2026-11-29).*
- Same seed → same dataset and model.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `command-dataset`: `search_text` covers the verb-folder-target word order.

## Impact

- Changed: `dataset/src/catalog.rs` (one phrasing line), regenerated git-ignored
  `data/commands/` and `data/models/intent/`, rebuilt `cyore`, `project-status.md`.
- No new dependencies. Active changes: `add-intent-model` (open, accuracy target) is related
  but not changed; `add-web-tool` does not overlap.
