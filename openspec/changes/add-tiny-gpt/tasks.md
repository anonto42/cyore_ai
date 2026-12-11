# Tasks

## 1. Tokenizer
- [x] 1.1 `intent/src/bpe.rs`: byte-level BPE (pre-split, pair counting, deterministic merges,
      specials kept whole), `encode`/`decode`, `tokenizer.json` save/load
- [x] 1.2 Tests: round trip on paths/numbers/UTF-8/output; specials are single tokens; two
      trainings give identical merges

## 2. Corpus (`dataset`)
- [x] 2.1 `dataset/src/corpus.rs`: transcript writer; commands from the train split; validation that
      every `<|cmd|>` passes the allowlist/blocklist before any file is written
- [x] 2.2 `dataset/src/cards.rs`: explanation cards for each allowlisted program (2–4 sentences,
      several question phrasings) + an "outside my domain" set; validated against the allowlist
- [x] 2.3 `dataset/src/outputs.rs`: seeded output generators for df, free, ps, ls, du, uptime,
      ip addr, ss, git status, uname, with explanations filled from the same values; held-out
      value ranges for dev; test that every number in an explanation is in its output
- [x] 2.4 Plans: goal → 2–4 catalog intents, train/dev phrasing split
- [x] 2.5 `make gpt-data` → `data/gpt/{train,dev}.txt`; reproducibility test (byte-identical)

## 3. Model
- [x] 3.1 `intent/src/gpt.rs`: `GptConfig` (`tiny`/`small`/`base`), embeddings, pre-norm
      `TransformerEncoder` + causal mask, tied head, masked next-token loss
- [x] 3.2 Tests: no future leak; finite-difference gradient check on `tiny`; loss ignores masked
      positions; parameter count of `small` ≤ 3M
- [x] 3.3 Generation: greedy + seeded temperature/top-k, stop at `<|end|>` / 128 tokens, output
      cut to fit context, command confidence from the `<|cmd|>` token probabilities

## 4. Training and CLI
- [x] 4.1 `intent/src/gpt_train.rs`: batching by length, AdamW, warmup + cosine LR, seeded `Rng`,
      best-dev-loss epoch, per-epoch checkpoint and resume
- [x] 4.2 Measure throughput on this CPU with `small` (tokens/s), record it, and size the corpus or
      epochs to fit ≤ 2 h
- [x] 4.3 `intent train-gpt | eval-gpt | predict-gpt | chat-gpt | quantize-gpt`; missing-corpus
      error names `make gpt-data`; save/load round-trip tests (f32 and int8)

## 5. First milestone: commands
- [ ] 5.1 Train `small` (seed 42); report dev command accuracy with the shared metrics code
      beside the transformer and joint model; fix data gaps from dev errors only

## 6. Agent
- [x] 6.1 `agent/build.rs` + `embedded.rs`: embed `data/models/gpt/model-q8.bpk` + tokenizer +
      meta (placeholder when absent)
- [x] 6.2 `GptInterpreter: Interpreter`; `--brain gpt`, `/brain gpt`; fallback becomes a chain
      (refusals kept); "not built in" message
- [x] 6.3 `Decision::Say` for text replies; only `<|cmd|>` text becomes a proposal (tests: a
      blocked GPT command is refused; output text cannot inject a command)
- [x] 6.4 `/explain` and "what does this mean?" over the last output; "nothing to explain"
- [x] 6.5 Plans: show the whole plan, then check and confirm each step, and stop on refusal,
      block or failure
- [x] 6.6 Help topics, `/status` (brain + model size), `help brain`

## 7. Explain, plan, chat quality
- [ ] 7.1 Dev perplexity and explanation faithfulness in `eval-gpt`; improve the corpus from dev
      errors only
- [ ] 7.2 Try `base` on dev; keep it only if the gain is worth the size, and record the decision

## 8. Packaging and record
- [ ] 8.1 `make release` trains/quantizes the GPT when needed; measure the `dist` binary size and
      peak RAM (one-shot dry run with each brain); must be ≤ 30 MB and < 100 MB
- [ ] 8.2 One test look at the end (owner present); record dev and test results in
      `intent/README.md` and `project-status.md`
- [ ] 8.3 Docs: README (Stage 2 row, Two Brains → Three Brains), `intent/README.md`,
      `agent/README.md`, `CHANGELOG.md`
- [ ] 8.4 `make check`; `openspec validate add-tiny-gpt --strict`
