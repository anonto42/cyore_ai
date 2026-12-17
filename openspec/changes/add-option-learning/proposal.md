# Learn a program's options from its manual

## Why

The owner wants Cyore to be a self-learner: name a program (or just ask for something with
it), and Cyore learns to use it. Learning from the manual (add-self-learning) only finds
subcommands (`tmux list-sessions`), and most programs have options instead (`jq -r`,
`tree -d`): they could only be taught by hand, form by form.

## What Changes

- `manual.rs`: option entries (`-i, --ignore-case`; `--raw-output / -r:`; `-a --ascii`) are
  read from the whole manual. An option that takes no value of its own becomes a form, with
  the values the SYNOPSIS names, by the dataset's names (`FILE` → `{file}`, `PATTERNS` →
  `{pattern}`, `filter` → `{text}`, `directory` → `{dir}`, `host`, `pid`):
  `jq raw output {text} in {file}` → `jq -r {text} {file}`. `--version`/`--help` (or a short
  option that says it prints the version) need no values and are always offered.
- Never offered: options that take a value (it could name a file to write or a program to
  run); options whose name or description deletes, forces, overwrites, edits in place or runs
  code (`RISKY_OPTION`, `RISKY_SUMMARY`); any option of a program whose SYNOPSIS takes code to
  run (a command, script or program: sed, awk, nice, tmux); options of a program whose values
  Cyore has no name for (curl's URLs, gzip's names): those get only `version`/`help`.
- `skills.rs`: a form with values is safety-checked with sample values when it is found; in
  other words (`closest`), the request's words that are not the tool, the phrase's own words or
  small words are the values, in order ("jq raw output .name in data.json"), and a word of
  another of the tool's phrases means the request asks for that one; typing the learned command
  with its values (`jq -c . data.json`) also matches.
- The phrase of a value form names its places; description phrases are kept for subcommands.

### Invariants

- The forms are saved only after the owner's y on the full list; each runs only after its own
  y; values are checked like any slot (one word, never an option).

## Measured

On this machine, of 2,190 learnable programs with manuals: 46 learnable through subcommands
(as before), 415 now through options, 629 only `version`/`help`, 1,100 not at all (old
converters, programs with values Cyore has no name for). End to end: "jq raw output .name in
data.json" → offer → manual (y) → 21 jq forms (y) → `jq -r .name data.json` (y) → `cyore`.

## Stage

Stage 3 (agent).

## Impact

- Specs: command-agent.
- Code: `agent/src/{manual,skills,agent,shortcuts}.rs`; safety rule 13; agent/README.md.
