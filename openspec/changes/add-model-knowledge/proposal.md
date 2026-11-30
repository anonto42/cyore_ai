# Proposal

## Why

The owner asked Cyore three things it could not answer well:
- **Questions about itself.** "how many tools do you have" and "what can you do" became
  commands. "how many comands i have" became `nproc` at 0.96.
- **Easy phrasings.** With the default brain, "show me the files", "list files" and "show my
  files" got "not sure" or sort-by-time. The cause is in the grammar: the bare form ("list files",
  no "the") only appeared as the start of `list_by_time` sentences ("list files sorted by date").
- **Saying "I don't know".** Look-alikes of real commands ("how many friends do I have", "make
  a website", "copy this file") were guessed as commands. `unknown` had ~37 kinds of requests
  sharing 150 examples, so each kind was seen only a few times.

## What Changes

- New intent `about_cyore` (command label `cyore help`, never run): questions about Cyore's
  tools and abilities. The agent answers with its help, which now starts with counts ("I have 16
  tools and understand 50 kinds of requests") and lists the request kinds from the catalog.
  "who are you" moves from `unknown` to `about_cyore`, in the grammar and in the dev set.
- `list_files`: `the` is optional and `my` is allowed, and the bare form has its own grammar line
  so the generator samples it often enough.
- `unknown`: look-alike phrasings (how many friends…, write a function, launch chrome, make a
  website, copy/move/rename files, calculate…, can you cook…). The generator gives `unknown`
  twice `--per-intent` (`UNKNOWN_FACTOR = 2`).
- Both brains retrained (seed 42) and quantised. The test set was looked at once, at the end.

### Non-goals
- No model architecture changes. Typos stay out of vocabulary (`--ngram-buckets` stays off).
- The default brain stays `joint`. Switching to `transformer` is the owner's decision.

### Invariants
- evaluation.md: dev guided every change. Test sentences for `about_cyore` were written before
  the phrasings, and test results were read once, at the end, for reporting only.

## Capabilities

### Modified Capabilities
- `command-dataset`: `about_cyore` intent, `unknown` weight.
- `command-agent`: answers `about_cyore` with its help.

## Impact
- `dataset/src/catalog.rs`, `dataset/src/generate.rs`, `agent/src/tools.rs`, `agent/src/agent.rs`,
  `agent/src/safety.rs` (test), retrained models in `data/models/`, docs.
