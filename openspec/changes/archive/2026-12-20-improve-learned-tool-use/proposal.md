# Using learned tools in plain words

## Why

The owner had Cyore learn 31 installed programs from their manuals (2026-12-18) and asked 71
plain-English requests that named them. Only 12 proposals were right, 8 of them `X version` or
`X help`. Four causes:

1. A request that names a learned tool but fits none of its forms goes to the router/GPT (or a
   built-in like the folder tree), which proposes another program: "compress notes.txt with
   gzip" → `ping -c 4 notes.txt`, "make notes.txt uppercase with tr" → `touch tr notes.txt`,
   "show only directories with tree" → the folder-structure listing instead of `tree -d`.
2. The matcher is too strict: a word of another form rejects every form ("count repeated lines
   … with uniq" fits neither `uniq -c` nor `uniq -d`), word endings differ ("numerically" ≠
   "numeric", "ignoring" ≠ "ignore"), and a verb is taken as a value ("show data.json with jq
   in compact output" → `jq -c show data.json`).
3. Risky option forms were learned: `xz compress {file}` = `xz -z`, which replaces the file.
4. Junk forms were learned: prose read as subcommands (`lsof output`, `patch setting`, `bc var`),
   prose phrases (`dig this option indicates` = `dig -4`), and diff's forms take one file.

## What Changes

- A request that names a learned tool (its first word, or after "with", "using", "via" or
  "use") and is answered by the model, the folder tree or the folder search with anything but
  that tool is answered by the learned forms instead: the fitting form, "which one", or that
  none of the N learned forms fits, with the nearest ones and how to teach it. Questions about
  the tool ("what is …", `learn`, `teach`, `explain` …) are unchanged.
- The matcher compares words by their stem ("numerically" = "numeric", "ignoring" = "ignore",
  "directories" = "directory"), lets a word of another form count against that form's score
  instead of rejecting every form, never takes request verbs ("show", "list", "find" …) as
  values, and fills a missing `{dir}` with `.`.
- Options named compress/decompress/uncompress are never offered (they replace files).
- A manual entry is a subcommand only if real flags follow it (`-x`, `[-x …]`, not a lone `-`
  or `--`) and no prose does. A short option's phrase drops "this option …" and filler verbs;
  hyphenated words are kept ("file-system").
- A SYNOPSIS that takes `FILES` (plural, required, no `...`, as diff) gives two places:
  `diff side by side {file} {file2}` = `diff -y {file} {file2}`.
- Inside a section headed COMMANDS (systemd's `hostnamectl`, `timedatectl`, `loginctl`), a bare
  name with at most optional values is a command (`status`, `list-sessions`,
  `session-status [ID...]`); one that needs a value is not learned. "terminate", "flush",
  "activate" and "unlock" join the risky subcommand words.
- The refusal to change files gives way, for a request naming a learned tool, to what its
  learned forms say ("format 1048576 as human readable with numfmt" is not formatting a disk),
  never to a proposal. A tool named after a verb and a small word counts ("make a tar archive").
- A word that is the name of a dpkg package installing a learned program is read as that
  program ("search for hello with ripgrep" → `rg`).
- A question that asks a learned tool for its answer ("what is my hostname according to
  hostnamectl", "which sessions does loginctl list") is a request to it; "what is hostnamectl"
  stays a question about the tool.
- A subcommand whose summary says it runs, executes, launches or installs something, or names a
  risky action, is left out even when its name is harmless (tmux `display-popup` runs a shell
  command; tmux learns 87 commands, not 91, with `rotate-window` (it rearranges panes)).
- Learning a tool again lists the saved forms that this reading leaves out (a subcommand or
  option now judged risky, by any of its names) and forgets them after a y; n keeps them, for
  a form the owner taught by hand (skills.txt does not say who added a form).
- "machine" and "computer" read as "system".
- A file place takes only words that look like paths when the request has any ("join the lines
  of a.txt with paste" is never `paste join a.txt`), and a typed command's file must look like
  a path or exist ("sort notes.txt numerically" is not `sort {file} {file2}` typed).
- The offer to learn an installed program stands back when the request names a learned tool,
  and prefers the program after "with"/"using" ("… with iconv" is not an offer to learn
  ImageMagick's convert).
- A request that names a built-in program ("… with wc", "according to nproc") gets that
  program's command: the router's best intent among those running it (`predict_for`), or a
  sentence saying it has none, never another program (before: `grep -c wc notes.txt`,
  `ps aux --sort=-%mem` for "with free", `readelf -h a.txt` for md5sum, words for nproc).
- A word said exactly as a phrase says it counts twice, one matched through a synonym once
  ("list my pull requests" fits "List pull requests …" over "View a pull request").

## Impact

- `agent/src/agent.rs` (the guard in `decide`), `agent/src/skills.rs` (`named_tool`, `no_fit`,
  stems, values), `agent/src/manual.rs` (entries, risky options, phrases, two files).
- `agent/scenarios/learned.txt`: plain-English use of several learned tools.
- Forms already saved in a user's skills file are kept; `unlearn <tool>` then `learn <tool>`
  learns them again by the new rules.
