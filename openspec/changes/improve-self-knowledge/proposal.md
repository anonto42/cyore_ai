# Answer questions about Cyore itself

## Why

Asked about itself, Cyore recognised the question (`about_cyore`) but almost always printed the
whole overview: "which models do you use", "are you safe", "how were you trained", "what can't
you do" all got the same text. Some questions were not recognised at all: "what version are
you" proposed `ls -la`, "how much ram do you use" proposed `free -h` (the computer's memory, not
Cyore's), and "help learn" proposed `ip link`.

Causes: topics were found by exact keywords only ("models" did not find "model", "safe" did not
find "safety"); there were no topics for its version, its memory use, its limits or learning;
and the catalog had no phrasings for those questions.

## What Changes

- New help topics: `learn`, `version` (the running version, built in), `resources` (measured
  size and memory), `limits`. The `brains` topic says how both models were trained.
- `help::about_topic`: for a request the router read as `about_cyore`, more words point to a
  topic (`ABOUT_WORDS`: "ram", "safe", "trained", "can't", "version" …), plurals included.
  These words are never used for other questions, so "how much ram is free" and "what kernel
  version am I running" stay commands.
- `help <one word>` with no such topic says so and shows the overview, instead of reaching the
  model.
- Catalog: `about_cyore` phrasings for version, memory and size, models and training, safety,
  limits, learning; 5 development sentences written before them. The router is retrained.

### Non-goals

- No new command, tool or permission. Help is text only.
- The GPT is not retrained (it only gets what the router passes on).

### Invariants

- Questions about the user's computer keep their commands (tested).
- Development data guides; test and human sets are report only.

## Stage

Stage 3 (agent) and Stage 2 (dataset).

## Overlap

None with active changes; follows improve-router-slot-copying.

## Impact

- Specs: command-agent.
- Code: `agent/src/{help,tools}.rs`, `dataset/src/catalog.rs`; docs.
