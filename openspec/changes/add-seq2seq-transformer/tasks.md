# Tasks

## 1. Data

- [x] 1.1 Targets from templates (`Template::fill` with `{name}` placeholders; `<none>` for unknown); output vocabulary; tests

## 2. Model

- [x] 2.1 `Seq2Seq` module: input embedding + positional encoding → encoder; slot head; output embedding + positional encoding → decoder with causal mask; output head; tests (shapes, positional values, causal mask numerically)
- [x] 2.2 Training loop: teacher forcing, padded targets ignored in the loss, slot loss, word dropout, dev-based epoch selection
- [x] 2.3 Greedy decoding, placeholder filling, confidence, `Prediction` output; tests (stops at `<eos>`, missing value, unknown)
- [x] 2.4 Save/load (`model.bpk` + `meta.json`); round-trip test; tiny-dataset overfit test

## 3. CLI

- [x] 3.1 `intent train-seq2seq`, `eval-seq2seq`, `predict-seq2seq`

## 4. Experiments

- [x] 4.1 Seeds 1/2/3/42 on development data; choose hyperparameters on development only
- [x] 4.2 One final test look; int8 if feasible

## 5. Docs and checks

- [x] 5.1 `intent/README.md` section (math, slots, results)
- [x] 5.2 `make check`; `openspec validate add-seq2seq-transformer --strict`
