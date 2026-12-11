# One brain: the tiny GPT replaces the joint model and the transformer

## Why

Cyore has three brains (add-tiny-gpt): the seq2seq transformer (default), the joint BiGRU model
(fallback) and the tiny GPT. Only the GPT can do all four jobs (write commands, answer in words,
plan several steps, explain output). The owner decided (2026-12-11) to keep **one model that
does everything**, so the code, the release pipeline and the documentation have one brain to
explain, train and maintain.

The first GPT (seed 42, `small`) did not copy names from the request: 46.2% dev command accuracy
against 92.3% for the transformer + joint pair. The cause was the data (185 different names in
10,045 examples; the dev set uses unseen names), fixed in add-tiny-gpt task 7.1 (made-up names,
`dataset/src/gpt/names.rs`). This change switches to the best GPT that work produces.

## What Changes

- **BREAKING** `cyore` embeds and uses only the GPT. `--brain` and `/brain` go away (`--brain gpt`
  is still accepted, so old scripts keep working; `--brain joint|transformer` explains that Cyore
  has one brain now). The fallback chain (`FallbackInterpreter`) and the `Brain` enum are removed.
- **BREAKING** `intent` loses the joint model (embedding → BiGRU, n-gram features, bag-of-words
  baseline, word vocabulary, `train|eval|predict|quantize`) and the seq2seq transformer
  (`*-seq2seq`). Shared parts stay: the dataset reader, the metrics report, `Prediction`, the
  seeded `Rng`. Their results stay in `intent/README.md` as history.
- The GPT's meta gains the word list of its training requests, so typo correction keeps working.
- `eval-gpt --set human` scores the human test set with the same report-only rules as before
  (aggregate numbers only, staleness warning, overlap count); `make intent-eval-human` uses it.
- `make release` builds the corpus, trains and quantizes the GPT (as needed), then builds
  `cyore`. The release workflow trains the GPT once per release in its own job (a few hours on a
  4-core runner, inside the 6-hour job limit) and the four platform builds embed it. (A cache
  would not help: GitHub does not share caches between tags.)
- Docs: README (stages, brains), AGENTS.md, `intent/README.md`, `agent/README.md`, help topics,
  docs/, CHANGELOG.

### Non-goals

- No change to the safety layer, confirmation, built-in tools, shortcuts or learned tools.
- The command dataset stays: it is the source of the GPT corpus and of the dev/test/human sets.

### Invariants

- The GPT never runs anything: only text inside its command markers can become a command, and it
  passes `safety::check` and needs `y` like every proposal.
- Binary ≤ 30 MB, peak RAM < 100 MB, start-up under one second (model-packaging).
- Reproducible training (seeded), gradients proven by the GPT gradient check.

## Acceptance (honest reporting)

The GPT's dev intent and command accuracy are reported next to the pair's (95.2% / 92.3% on dev,
67.5% / 67.5% test). The switch proceeds by the owner's decision even if the GPT is lower; any
drop is recorded as a miss with its numbers in `intent/README.md` and
`.agents/shared/memory/project-status.md`, never hidden. The 70% test intent target is unchanged.

## Stage

Stage 2–4 (model, agent, packaging).

## Overlap

Builds on add-tiny-gpt (must be applied first). No other active change touches these files.

## Impact

- Specs: command-model, command-agent, model-packaging, human-evaluation.
- Code: `intent/src/{model,train,batch,ngrams,vocab,store,seq2seq,tests}.rs` removed,
  `predict.rs` reduced to the shared types, `main.rs`; `agent/src/{tools,embedded,main,agent,help,typo}.rs`,
  `agent/build.rs`; `Makefile`, `.github/workflows/release.yml`.
