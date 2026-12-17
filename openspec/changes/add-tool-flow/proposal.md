# From "do you know tmux" to automating it

## Why

The owner asked for a flow to work easily: ask Cyore about tmux; if it doesn't know it,
research it; then run tmux commands; then automate tmux tasks. Testing it from a fresh
configuration (a private tmux server) found:
- "do you know tmux" went straight to the manual, without an answer; a declined reading then
  suggested `tmux --version` and `tmux --info`, which do not exist.
- Learned subcommands had no values: "create a new session with name session-name" ran plain
  `tmux new-session`, which fails without a terminal ("not a terminal"); there was no way to
  name a session or target one.
- Own words picked the wrong form ("create a new tmux window in work" → `tmux new-window`:
  "create" and "new" counted twice) or asked which one (value forms never won a tie).
- `tmux capture-pane` printed nothing (it writes to a buffer unless -p is given).
- Several tmux tasks in one sentence were not split (the learned-tool matcher claimed the
  sentence and found several forms); there was no way to save a multi-step task.

## What Changes

- `LearnTool`: "do you know / can you use / have you learned X" for an installed or learned
  X: yes with its commands, or "not yet" and the learn flow; the answer is shown first.
- `manual::learn_from`: per subcommand, the whole synopsis; a `[-t target-*]` gives a form with
  `{text}`; a `[-X name]` the summary names ("with name session-name") gives "… named
  {text}"; "attached to the current terminal unless -d is given" adds `-d`; "If -p is given,
  the output goes to stdout" adds `-p`. `MAX_FORMS` 80 → 120.
- `SkillStore::closest`: phrase words counted once; ties go to the form using more values;
  synonym exist → has. `SkillTool::sure` (one form fits).
- `Agent::tasks_in` also splits when the claiming tool is not sure of the whole;
  `steps::with_values` ("the size of src, docs and target").
- Routines (`teach <phrase> = a, then b`, kept as `do: …` in shortcuts.txt), run as steps;
  `teach` requests are never split. `do my todo list` runs the items Cyore can do as steps and
  marks them done.
- Honest teaching hint; help/README/CHANGELOG.

## Impact

No safety change: every step of a routine, a to-do run or a value list is shown, checked and
confirmed on its own; learned forms still run only as learned; `send-keys` stays unlearned.
