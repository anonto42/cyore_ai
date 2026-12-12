# Tasks

## 1. One model
- [x] 1.1 Rust + conversations model as `data/models/gpt`, `turns: false`; previous kept as `gpt-previous`
- [x] 1.2 Context report explains why earlier turns are off

## 2. Copy guide
- [x] 2.1 `CopyGuide` and `generate_guided`; `Sampling::copy_boost` (tests)
- [x] 2.2 `--copy-boost` in `eval-gpt` and `predict-gpt`
- [x] 2.3 Strength chosen on dev (B = 6); scores recorded in intent/README.md

## 3. Conversation check
- [x] 3.1 Follow-ups and chains scored in `eval-gpt --set dev`, misses printed

## 4. Ship
- [ ] 4.1 `make check`; `make install`; dry runs
