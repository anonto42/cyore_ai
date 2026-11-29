# Tasks

## 1. Baseline

- [x] 1.1 Write development batch 3 (2 per command intent, 5 for `unknown`; everyday, varied vocabulary; test-pool slots) in `catalog.rs`, marked as batch 3
- [x] 1.2 Regenerate the dataset (no other change) and score the current model: whole dev and batch 3, seeds 1/2/3/42; record as the baseline

## 2. Synonyms

- [x] 2.1 `SYNONYMS` in `catalog.rs`; validation: no word in two groups; a test printing which intents use each member (review for cross-intent words)
- [x] 2.2 `vary`: swap synonyms with `P_SYNONYM`, never in `{slot}`; tests (swap with p = 1, slots untouched, determinism)

## 3. Grammar fixes and selection

- [x] 3.1 From batch-3 errors only, add general grammar lines to weak intents
- [x] 3.2 Train `P_SYNONYM` ∈ {0, 0.2, 0.4} × seeds {1, 2, 3, 42}; keep the best mean dev intent accuracy

## 4. Ship and report

- [x] 4.1 Retrain (seed 42), `make intent-quantize` (int8 within 1 point), rebuild `cyore`, spot-check `cyore --dry-run`
- [x] 4.2 One final test look; human totals if `dataset/human_test.txt` has sentences; record everything in `project-status.md` and `add-intent-model` tasks
- [x] 4.3 Docs: `dataset/README.md`, `intent/README.md`, README, AGENTS.md, CHANGELOG
- [x] 4.4 `make check`; `openspec validate improve-vocabulary-coverage --strict`
