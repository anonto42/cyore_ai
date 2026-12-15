# A router in front of specialist brains

## Why

Cyore has one brain, the tiny GPT (use-gpt-only), which does four jobs: write commands, answer in
words, plan, and explain output. Training it is expensive: 198 minutes for 12 epochs on a laptop
CPU (`data/models/gpt-rust/train.log`, context 1024), and a few hours in every release job. Any
change to the dataset means training the whole GPT again. It is also weakest where it matters
most: copying names from the request (73.8% dev command accuracy with the copy guide, against
92.3% for the old joint + transformer pair).

The joint model this project already built (embedding + character n-grams → BiGRU → an intent
head and a slot-tag head, then the intent's command template) trained in about 18 seconds and
copied slot values almost perfectly (97.6% slot tags). It is a good **router**: its intent head
says which kind of job a request is, and with its slot tags and the catalog's template it is
already the **command specialist**.

The owner decided (2026-12-15) to go back to several models with a routing layer in front, so each
job goes to the model that does it best and cheapest.

## What Changes

- `intent` gets the joint model back as the **router** (`intent/src/router/`): its model, n-gram
  features, vocabulary, training, saving, int8 copy and prediction, restored from git (removed in
  use-gpt-only) and adapted to the current 80-intent catalog. New commands:
  `intent train-router|eval-router|predict-router|quantize-router`, model in
  `data/models/router/`. The bag-of-words baseline and the seq2seq transformer stay removed.
- `intent eval-routed` scores the routed pair (router, then the GPT when the router passes) on the
  dev set, so the combination is measured, not guessed.
- `cyore` routes each request (`RoutedInterpreter`, agent/src/tools.rs):
  1. the router reads the request;
  2. a confident command intent whose slots are all found → the router's templated command
     (no GPT call: fast, and it copies names exactly);
  3. anything else (unsure, `unknown`, `about_cyore`, missing slots) → the GPT, which answers in
     words, plans, or writes a command, as today;
  4. with no GPT built in, the router's answer stands (it says why there is no command).
  Explaining output stays with the GPT. Multi-step requests are still split by the agent
  (`steps.rs`) and each step is routed.
- `--brain auto|router|gpt` (default `auto` = routed). `router` and `gpt` use one brain alone, for
  comparison. `--router DIR` loads the router from a directory (`--model DIR` stays the GPT's).
- Packaging: `agent/build.rs` embeds the int8 router (`model-q8.bpk`, `meta.json` from
  `data/models/router`, `$CYORE_ROUTER_DIR`) next to the GPT; each is optional. A binary with only
  the router is valid, so a cheap build no longer needs hours of GPT training.
- `make router-train|router-eval|router-quantize`; `make release` always trains the router
  (seconds) and keeps the GPT rules (`GPT=0` now also works when no GPT exists: the binary ships
  router-only). The release workflow trains the router once, next to the GPT, and every platform
  build embeds the same router.

### Non-goals

- No change to the safety layer, confirmation, built-in tools, shortcuts or learned tools: every
  command, from either brain, still passes `safety::check` and needs `y`.
- No new model architecture and no new dependency. The GPT itself is unchanged (a smaller,
  cheaper GPT is a later change).
- The seq2seq transformer is not brought back (its job is covered by the router's templates).

### Invariants

- Nothing runs without being shown and confirmed; the router's commands are template fills of
  catalog commands, checked like the GPT's.
- Correct gradients: the restored model keeps its tests (shapes, overfit a tiny set, save/load,
  int8 round trip, reproducible training).
- Reproducible training with the seeded in-repo `Rng`.
- Binary ≤ 30 MB, peak RAM < 100 MB (the router adds well under 1 MB).
- Development data guides changes; test and human sets are report only.

## Acceptance (honest reporting)

Dev intent and command accuracy are reported for the router alone, the GPT alone and the routed
pair, next to each other in `intent/README.md` and `.agents/shared/memory/project-status.md`.
Training time of the router is recorded. Misses are recorded as misses.

## Stage

Stage 2–4 (model, agent, packaging).

## Overlap

Builds on use-gpt-only (open, 14/20; its code is applied) and partly reverses its "one brain"
decision by the owner's choice. `add-conversation-context` (GPT turns) and `improve-name-copying`
(GPT copy guide) are untouched: they still apply when a request goes to the GPT.
`add-find-by-type` only adds catalog data, which the router trains on.

## Impact

- Specs: command-model, command-agent, model-packaging.
- Code: `intent/src/router/` (new, restored), `intent/src/{lib,main,gpt_cli}.rs`;
  `agent/build.rs`, `agent/src/{embedded,tools,main}.rs`; `Makefile`,
  `.github/workflows/release.yml`; docs.
