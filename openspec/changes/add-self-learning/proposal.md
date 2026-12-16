# Learn a tool's commands from its own manual

## Why

The owner asked that "learn about the tmux commands" make Cyore learn tmux's commands by itself,
not wait for each one to be typed with `teach`. Before this change, that request became a web
search, and `learn tmux` showed a Wikipedia report and asked for every form by hand.

Every installed tool already documents its commands in its manual. Cyore can read the manual,
work out the commands and show them; the owner approves the whole list with one `y`.

## What Changes

- `man` is allowed, only as `man -P cat <program>` (`check_man`). A manual's output is kept
  whole (1 MiB cap instead of 64 KiB); everything else keeps its caps.
- `agent/src/manual.rs` (new, pure): finds subcommands in a manual rendered as text: entries at
  the entry indent with flags or an alias (tmux style), or a page per subcommand (`git-add(1)`).
  It returns each one's name, short name and first sentence. Subcommands whose name says they end,
  delete or change things or run other code (`RISKY`) are left out and listed. At most 80 forms.
- `learn <tool>` now gives `Decision::Learn`: the Wikipedia report (as before), then, if the tool
  is installed, its manual (shown, needs y). The commands found are listed, and one more `y`
  saves them all as learned forms. When nothing is found, the teaching hint follows, as before.
- New phrasings: "learn the tmux commands", "learn all tmux commands", "learn how to use tmux";
  "learn about the tmux commands" is rewritten (research.rs) to the first when tmux is installed.
  Asking for the commands skips Wikipedia.
- Forms from a manual: the command's words (`tmux list sessions`) and its short name (`tmux ls`)
  propose the command; a learned command typed as it is (`tmux list-sessions`) is its own phrase.
- Training: the forms for one command become one intent with all its phrases.

### Non-goals

- No values: a form from a manual is a fixed command. Forms with `{values}` are still taught.
- No terminal: full-screen subcommands (`tmux attach`) are learned but need a real terminal.
- No tools other than installed programs with a manual page; no reading of `--help` output.

### Invariants

- Nothing runs without being shown and confirmed: `man` and each learned command need `y`;
  saving the forms needs another `y` on the full list shown.
- Cyore never adds a tool or form without the owner (safety.md rule 13, reworded): the owner
  starts with `learn`, and approves the forms found.
- Every form from a manual passes the same checks as a taught form (`learned_form_problem`,
  `check_with`); never-learnable programs get nothing.

## Stage

Stage 3 (agent), Stage 2 (dataset: learned forms as training data).

## Overlap

Extends add-learn-tool. Shares `agent/src/help.rs` with improve-self-knowledge (the `learn`
topic).

## Impact

- Specs: command-agent, command-dataset.
- Code: `agent/src/{manual,skills,agent,tools,safety,runner,research,explain,help}.rs`,
  `dataset/src/validate.rs`; `.agents/shared/rules/safety.md`, `agent/README.md`.
