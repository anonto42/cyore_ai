# Proposal

## Why

The Stage 2 model scores 63.6% intent / 61.1% command accuracy on the test set, short of the
70% intent target the owner kept. Development accuracy is 92.9% / 92.1%, so the model handles
phrasings like those it has seen and misses wordings it has not. Every round so far points the
same way: vocabulary coverage matters more than architecture (the bag-of-words baseline is
within two points of the BiGRU on test).

The development set can no longer guide this honestly: two rounds of grammar widening were
driven by its errors, so it flatters the model. A fresh batch is needed before any change, as
improve-phrasing-coverage did.

## What Changes

1. **Third development batch, written first.** 2 new hand-written sentences per command intent
   and 5 for `unknown` (105), in everyday style and deliberately varied in vocabulary (synonyms,
   terse forms, questions). Scored with the current model before any other change: that is the
   baseline. Same rules as before: never in training or test, slot values from the test pools.
2. **Synonym variants at sampling time.** A hand-written table of general English synonym
   groups (`SYNONYMS` in `catalog.rs`), applied by `vary` like the existing variants: each word
   that belongs to a group is replaced by another member with probability `P_SYNONYM`.
   Examples: folder / directory / dir; biggest / largest; newest / latest; computer / machine
   / pc / system; running / active; free / available; big / large / huge. Groups are chosen as
   general English, not from any held-out error, and only where every member means the same
   thing in every intent that uses it.
3. **General grammar fixes** for intents that the third batch shows are weak, written in
   general terms (new verbs or structures), never copying a held-out sentence.
4. **Choose `P_SYNONYM`** (0, 0.2, 0.4) by development accuracy on the whole development set,
   reporting batch 3 separately.
5. **Retrain, quantize, rebuild `cyore`**, then look at the test set once and record the result,
   met or not, in `add-intent-model`'s records and `project-status.md`. If the owner has written
   `dataset/human_test.txt` by then, report `make intent-eval-human` totals too.

### Non-goals

- No changes based on test or human errors; the human test set is never read
  (`.agents/shared/rules/evaluation.md`).
- No architecture change, no ensemble of the BiGRU and bag-of-words models (a possible later
  change), no pretrained embeddings (size and dependency budget).
- No new intents and no change to the agent's safety behaviour.
- Not a substitute for sentences written by someone else: only those can show whether Cyore
  works for real people.

### Invariants

- Learning-plan stage: Stage 2 (follow-up to the open `add-intent-model`).
- Test is looked at once, at the end (fifth look overall), and recorded.
- Development batch 3 is written and scored before any catalog or generator change.
- Same seed → same dataset and model; `make check` stays green without data.
- int8 stays within 1 point of f32 (model-packaging).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `command-dataset`: synonym variants at sampling time; a third development batch.

## Impact

- Changed: `dataset/src/catalog.rs` (dev sentences, `SYNONYMS`, grammar lines),
  `dataset/src/generate.rs` (`vary`), docs (`dataset/README.md`, `intent/README.md`, README,
  AGENTS.md, CHANGELOG, `project-status.md`).
- Regenerated data and model; the embedded model in `cyore` changes.
- No new dependencies. Active change `add-intent-model` gets the result recorded.
