# Tasks

## 1. Router model (intent)
- [x] 1.1 Restore the joint model as `intent/src/router/` (model, n-grams, vocab, batch, train,
      store, predict) from git; drop the bag-of-words baseline; keep the shared `Prediction`
- [x] 1.2 `intent train-router|eval-router|predict-router|quantize-router` (model in
      `data/models/router/`)
- [x] 1.3 `intent eval-routed` (router, then GPT when the router passes) on dev
- [x] 1.4 Restored tests (decode rules, shapes, n-gram mean, save/load, int8, reproducible) green

## 2. Agent
- [x] 2.1 `RoutedInterpreter`: routing rule, explain via GPT, merged word list, context via GPT
- [x] 2.2 `RouterInterpreter` (router alone) for `--brain router` and router-only builds
- [x] 2.3 Embed the int8 router (`build.rs`, `embedded.rs`), each brain optional
- [x] 2.4 `--brain auto|router|gpt`, `--router DIR`; banner and `/status` name the brains
- [x] 2.5 Agent tests: routed command skips the GPT; unsure/unknown goes to the GPT; router-only
      build answers commands and explains why otherwise; nothing runs without `y`

## 3. Build and release
- [x] 3.1 Makefile: `router-train|router-eval|router-quantize`; `make release` trains the router;
      `GPT=0` works with no GPT
- [x] 3.2 Release workflow trains the router once (with the GPT); every build embeds it

## 4. Finish
- [x] 4.1 Train the router; record dev scores (router, GPT, routed) and training time
- [x] 4.2 Docs (README, AGENTS.md, intent/README.md, agent/README.md), CHANGELOG, project status
- [x] 4.3 `make check`; `openspec validate add-router-brains --strict`
