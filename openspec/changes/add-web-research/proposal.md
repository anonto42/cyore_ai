# Proposal

## Why

The owner wants to ask Cyore to research things in plain English ("research about Facebook",
"how can I use Facebook to get good captions") and, after retraining, have the **model itself**
recognise such requests, not only the agent's hand-written word rules.

Today only a few fixed forms reach the web: `research X` and `give me a report about X`
(`report_topic`), `search X on the web` (`natural_web_query`) and "who/what is X" questions
(`knowledge_topic`). Everything else ("find out about Instagram", "how do I use TikTok for
marketing", "I want to learn about Bitcoin") goes to the model, which has no intent for it and
guesses a local command or says "not sure". `research about facebook` also searches for
"about facebook", because the rule keeps the "about".

Stage: Stage 2 (dataset and model) with a small Stage 3 agent hook, like `about_cyore`.

## What Changes

- New dataset intent `web_research` with a one-word `{topic}` slot (new `topic` pool: websites,
  apps and subjects, train and test values disjoint). Its command is the label
  `cyore research {topic}`, which is never run (like `cyore help`).
- Phrasings for research requests and how-to questions: research/do research on/find out about/
  dig into/learn about X, give me info on X, tips for X, how does X work, how do/can I use X
  [to get better captions|followers|…]. Dev and test sentences written first.
- Agent: a `web_research` prediction becomes the existing Wikipedia report for the topic
  (Lightpanda, shown, needs `y`). For a how-to question the reason says plainly that Cyore can
  only read about the topic and cannot write tips or captions.
- `report_topic`: `research about|on|into X` searches for X.
- Regenerated `data/commands/` (82 intents). Retraining both brains is left to the owner
  (`make` targets in tasks.md); the agent code works with old and new models.

### Non-goals
- Using scraped web pages as training data. The model learns *requests → commands* from labelled
  sentences; page text has no labels and would not teach it to answer questions or write captions.
- Any new website or search engine: the web source stays Wikipedia, and the `lightpanda` safety
  rule is unchanged.
- Generating answers, tips or captions: the model has no text generator.
- Multi-word topics as one slot value (pools are one token); the agent's rules keep handling
  quoted or multi-word `research "black holes"`.

### Invariants
- Nothing runs without `y`: the research label is turned into the same confirmed Lightpanda fetch.
- evaluation.md: dev/test sentences written before phrasings; test looked at only to report.

## Capabilities

### Modified Capabilities
- `command-dataset`: `web_research` intent and `topic` pool.
- `command-agent`: answers `web_research` with a Wikipedia report; `research about X`.

## Impact
- `dataset/src/catalog.rs`, `agent/src/tools.rs`, `agent/src/safety.rs` (test), `agent/src/help.rs`,
  docs (counts), regenerated `data/commands/`.
