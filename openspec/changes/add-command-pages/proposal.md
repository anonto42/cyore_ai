# Learning commands from a program's other manual pages

## Why

docker's and gh's commands are not in their main manual: docker says "man docker-run" and has
a page per command (`docker-ps(1)`, `docker-image-ls(1)`), gh's manual lists group pages
(`gh-pr(1)`) that list the commands (`gh-pr-list(1)`). Learning them gave only `docker --help`
and `gh pr`, so "list docker containers" and "list my pull requests with gh" had no form.

## What Changes

- When a manual lists `<tool>-<name>(1)` entries or says `man <tool>-…`, Cyore offers to read
  the manual index for `^<tool>-` (`man -s 1 -k ^docker-`, a new form the safety check allows)
  and the group pages (`man -P cat gh-pr`), shown as one list with one y.
- Page names become commands, a hyphen being a space only after a group page
  (`docker-container-ls` → `docker container ls`, `gh-repo-set-default` → `gh repo
  set-default`).
- Only commands whose description starts with a reading verb (List, Show, View, Display,
  Inspect, Search, Return, Fetch, Get, Print) and none of whose words is risky are offered;
  commands about tokens, secrets, passwords, credentials or keys never are (gh's `auth token`
  would print a secret into Cyore's output and history), in the main manual too (gh's `secret`,
  `ssh-key`). A description with two verbs ("Display and rotate the root CA", "View or set the
  default repository") needs both to read.
- `read_quietly` honours a list approved with one y, as `act` does; pages read that way print
  one line in all ("Read 33, found 182 commands in them") instead of one each.
- The manual index is read only when the manual names pages to look up (docker); group pages
  list their own commands (gh, whose pages are not in the index).
- A group form (`gh pr`, which only prints help) gives way to the commands learned under it.

## Impact

- `agent/src/manual.rs` (`command_pages`, `index_pages`, `group_pages`, `learn_from_pages`),
  `agent/src/agent.rs` (`command_pages`, `read_quietly`), `agent/src/safety.rs` (`man -s 1 -k`).
- Programs whose manual points to no such pages are learned as before, with no new question.
