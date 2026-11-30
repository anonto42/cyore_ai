# Tasks

## 1. N-grams

- [x] 1.1 `intent/src/ngrams.rs`: `fnv1a` (tests: known values), `ngrams(word, buckets)` (tests: `procs` pieces, lowercase, chars not bytes, K cap, only `<word>`-shaped tokens, determinism)

## 2. Model

- [x] 2.1 `ModelConfig.ngram_buckets` (`#[serde(default)]`), optional n-gram table (`pieces`), masked-mean pooling; tests: shapes, pooled value equals a hand computation, padding ignored, off = old behaviour
- [x] 2.2 `Encoded`/`Batch` carry n-gram ids; word dropout keeps the pieces; tests
- [x] 2.3 `Predictor` builds n-grams the same way; old `meta.json` loads (test)
- [x] 2.4 `store.rs`: quantize `pieces` per row; int8 round trip test
- [x] 2.5 Tiny training run with n-grams lowers the loss (test); `--ngram-buckets` option for `intent train`

## 3. Selection and shipping

- [x] 3.1 Train B ∈ {0, 2048, 4096} × seeds {1, 2, 3, 42} (plus the hidden-slot-pieces variant for 2048/4096); owner chose off
- [x] 3.2 Default 0 (off); default training reproduces the shipped model's predictions exactly, so no retrain, requantize or `cyore` rebuild is needed
- [x] 3.3 No test look (shipped model unchanged); results recorded in `project-status.md`

## 4. Docs and checks

- [x] 4.1 `intent/README.md` (math, results), AGENTS.md, CHANGELOG (README unchanged: nothing user-visible changed)
- [x] 4.2 `make check`; `openspec validate add-char-ngrams --strict`
