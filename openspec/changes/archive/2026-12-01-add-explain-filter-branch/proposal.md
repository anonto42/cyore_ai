# Proposal

## Why

Three things a person at a shell expects: to know what a command will do before saying yes, to
narrow long output (`| grep`, which Cyore cannot do without a shell), and to see the git branch.

## What Changes

- `explain.rs`: a built-in description of every allowed program and its usual options. `?` at
  "Run this? (y/n, ? explains)" explains the proposed command and asks again; `explain <command>`
  and "what does <command> do" explain without running. A test checks every program is described.
- `FilterTool`: `filter <word>`, `| grep <word>`, `filter -v <word>` show the lines of the last
  command's output with or without the word (case-insensitive). The agent keeps that output in
  `Memory`. Nothing runs.
- `git_branch`: the status line shows `on <branch>` (or a short hash), read from `.git/HEAD`
  (worktree `.git` files followed) without starting git.
- `explain`, `filter`, `| grep` are reserved shortcut prefixes.

### Invariants
- Only `y`/`yes` runs; `?` never does.

## Capabilities

### Modified Capabilities
- `command-agent`: explain, filter, git branch.

## Impact
- New `agent/src/explain.rs`; `agent/src/{agent,tools,memory,shortcuts,help}.rs`, docs.
