# Tasks

## 1. Model
- [x] 1.1 `batch::Augment` with word dropout and slot word swap; swap only slot values, only in
      training, only to known word ids; seeded
- [x] 1.2 `TrainConfig::slot_swap`, `--slot-swap P`
- [x] 1.3 Tests: swap only on slot values, within the vocabulary, never in evaluation, same seed
      same swaps

## 2. Choose and record
- [x] 2.1 Dev scores for slot_swap 0 / 0.1 / 0.2 / 0.3 over seeds 1, 2, 3, 42; pick the default
- [x] 2.2 Retrain and quantize the shipped router; routed dev scores
- [x] 2.3 intent/README.md, CHANGELOG, project status

## 3. Finish
- [x] 3.1 `make check`; `openspec validate improve-router-slot-copying --strict`
