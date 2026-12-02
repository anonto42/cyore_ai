# Proposal

## Why

Comparable tools fix mistakes (thefuck, Warp). In Cyore a mistyped program (`gti status`) went to
the model, which guessed something unrelated, and a failed command on a wrong file name had to be
retyped by hand.

## What Changes

- `corrected_program`: a typed first word that is not an allowed program but one edit from exactly
  one is read as that program, and the reason says so. Only when the letters are swapped, or (3+
  letters, same first letter) when the arguments look like a command's: an option, a path or a
  known git/cargo subcommand. The dataset guard test proves no dataset sentence is affected.
- `FixTool` (`fix`, `fix it`): after a failed run, the first argument that does not exist in the
  folder the command ran in is replaced by the one name there that is one edit away or differs
  only in case; proposed, checked and confirmed as usual. Otherwise the error line is shown.
- `Memory` keeps the last run's folder; `fix` words are reserved for shortcuts.

## Capabilities

### Modified Capabilities
- `command-agent`: mistake fixing.

## Impact
- `agent/src/{tools,memory,agent,shortcuts,help}.rs`, docs.
