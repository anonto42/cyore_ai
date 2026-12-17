# Scenario tests

## Why

The owner asked for 20–30 test cases for every feature and edge case, to test and improve the
features, and to check that memory management works. Unit tests use a fake model; nothing
tested the real binary with its trained models across features.

## What Changes

- `agent/tests/scenarios.rs` (ignored by default) and `make scenarios`: the real `cyore` on
  `agent/scenarios/*.txt`, each case in a fresh configuration, a work folder and a private tmux
  server, in parallel; checks `runs`, `proposes`, `ran`, `says`, `not`, `nothing runs`,
  `steps N`; `?` marks a known gap.
- 286 cases over 12 features. The first run passed 268; the failures were 6 wrong
  expectations and 12 bugs, all fixed:
  - Typed commands: a blocked program with only options/paths/"now" after it, and an
    installed program that is not allowed with command syntax after it, are typed commands
    (refused by the safety check), not requests for the model to guess.
  - Routines named among other tasks run their steps; a shortcut or routine word counts as a
    task of its own.
  - To-do: no duplicate open items, no empty items, at most 200.
  - Learned tools: no closest-phrase match for a request with an option; a typed form not
    learned is refused plainly; the word after "named"/"called" is the value.
- Memory measured: RSS 10.8–16.2 MB, flat over a 4,800-line session.

## Impact

Safety is tightened only: more typed commands reach the safety check, which refuses them.
