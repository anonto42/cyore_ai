# A to-do list

## Why

The owner asked for more features after multiple-task handling. A personal to-do list fits the
agent's "several things to do" theme, is useful every day in a terminal, and needs no command:
Cyore keeps it itself, so it adds nothing that can run.

## What Changes

- `todo.rs`: `TodoList` (load/save `todo.txt` next to `skills.txt`, `[ ]`/`[x]` per line; not
  saved in a dry run), `parse` for the short commands (`todo`, `todo add|done|undo|remove|clear`,
  `todo <text>` adds) and plain words ("add X to my todo list", "mark 2 as done", "remove X
  from my todo list", "what's on my to-do list"), `TodoTool` early in the tool list (before
  the change-files tool, so "remove 2 from my todo list" is about the list).
- "who made you": help topic `maker` (not "origin"/"author": git words).
- Help (via the tool's line), README, CHANGELOG.

## Impact

No safety change: the list is data Cyore writes itself; nothing is proposed or run.
