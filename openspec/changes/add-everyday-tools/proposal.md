# Change: Everyday tools in everyday words

## Why
29 common tools (curl, tar, jq, tmux, docker, gh, rg, tree, sort, uniq, diff, lsof, dig …) were
learned from their manuals and used as a person would: "what is X", what an option does, and
ordinary requests. 77 of 106 were right. The misses had shared causes: words of the request were
dropped silently ("get the mail servers of X with dig" ran a plain lookup), `diff` finding a
difference was "failed", a name was ignored ("a session called work").

## What Changes
- A learned command that does nothing with some of the request's words says so before the y.
- "called X" must be used; "stop", "kill", "disconnect" … never propose a command that only lists.
- `diff`, `cmp`, `grep` and `rg` ending with 1 is an answer ("they differ", "nothing found").
- Better reading: jq's own form and `.` as its filter, "remove duplicates" → `sort -u`, "by 5" →
  seq's step, "the sha1 of" → sha1sum, "files containing X" → `rg -l`, tree's `-L level`, option
  names on two lines (zip, objdump), a number option also by its description (`shuf -n`).

What may run is still only the learned forms, each with its y. New among them: jq's own form (its
manual does not say that it only prints, but jq cannot write a file or run a program).

## Impact
- Affected specs: command-agent
- Affected code: `agent/src/{skills,manual,agent}.rs`, `agent/scenarios/everyday.txt`
