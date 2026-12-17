# Know the tools on this device, and learn them when needed

## Why

The owner asked that Cyore learn what it researches, and learn the commands of the tools on
its device, so that later a request about a tool just works. Before this change Cyore knew only
the tools it was trained on or taught: "show my tmux sessions" made the router propose
`last -n 20` (confidence 1.00), research was shown and forgotten, and a learned tool was
understood only in its exact phrases until the next `make release`.

Measured here: only about 7 of 1,806 installed manuals list subcommands Cyore can read (tmux,
git-lfs, nmcli, …); most programs have options. So "learn every command" cannot mean reading
1,800 manuals into forms. What every manual does give is a one-line purpose, all of them from
one command (`man -s 1,8 -k .`: 3,327 lines, 207 KB).

## What Changes

- `learn all the commands on this device` (and similar): `man -s 1,8 -k .` (allowed in exactly
  this form; shown, needs y) is read into `device.txt` (next to `skills.txt`): each installed
  program and what it is for (device.rs). Knowledge only: it allows nothing.
- `which tool can <need>` / `is there a program to <need>`: searches that list (IDF-weighted
  word match) and says for each tool whether Cyore can run it, has learned it, or can learn it.
  Claimed only once the list exists; before, the help topic answers as before.
- `OfferLearnTool` (before the model): a request naming an installed, learnable program that is
  not learned, not a catalog or router word, and not a question about it ("what is tmux") gets
  `Decision::Learn { then }`: read its manual (y), save the forms found (y), then answer the
  request (a proposal, y). Off in Windows mode.
- `SkillStore::closest`: a request naming a learned tool is matched to its best form by words
  (plurals, a few verb synonyms); a tie asks which. Only existing forms are proposed.
- Research (a Wikipedia search, a report, a web search) that ran is kept in the notebook under
  its topic; when the topic is an installed program not yet learned, Cyore offers to learn it.
- A tool is recorded as learned only when its forms are saved (a declined offer records nothing).
- A command learned from a manual also keeps its description as a phrase (`described`); a
  command scores with its best phrase in `closest`.
- "what is <program>" about an installed program Cyore does not run is a world question
  (research), not a model guess; `cyore` is in `NEVER_LEARN`.
- Catalog: "show the top processes" is `top_cpu` (it was `pgrep -a top`), dev sentence first.
- Measured: training on tmux's 52 learned commands leaves dev unchanged (91.2% command) and the
  router then reads rewordings ("split the tmux window" → `tmux split-window`, 0.98).

### Non-goals

- Silent learning. Every program run and every save needs the owner's y (invariant 4, safety
  rule 13).
- Commands of option-style programs (gzip, jq): the device list knows their purpose; their forms
  are still taught.
- Facts from research changing the models: research is kept and found again (`recall`), not
  trained on.

## Stage

Stage 3 (agent).

## Overlap

Builds on add-self-learning (manual reading) and add-learn-tool.

## Impact

- Specs: command-agent.
- Code: `agent/src/{device,skills,agent,tools,safety,websearch,help}.rs`; safety.md,
  agent/README.md.
