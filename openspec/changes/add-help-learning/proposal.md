# Learn a program from its --help

## Why

The owner asked how Cyore can make its own tools in Rust. Its tiny model cannot write Rust,
but the owner (or a coding assistant) can, and Cyore should then be able to use the tool by
itself. A Rust tool made with clap has no manual page, only `--help`, so learning from
manuals could not reach it. Many other programs ship without manuals too.

## What Changes

- `manual::learn_from_help`: reads `--help` text in clap's layout (`Usage:`, `Commands:`,
  `Options:`, descriptions after two spaces or on the next line) and GNU's. The usage line is
  read as a SYNOPSIS, options and subcommands by the same rules as a manual
  (add-option-learning): what is never offered and the values' names are shared.
- `Agent::learn_from_manual`: when there is no manual, or nothing learnable in it, it says so
  and offers to read `<program> --help` (shown, needs y: it runs the program). An n stops.
- `read_quietly` tells declined from failed, and takes the forms its one check may allow:
  `<program> --help` passes only as exactly that, only for a learnable program, only for that
  reading (it is never saved). Help printed on stderr is read too.

### Non-goals

- Cyore writing Rust itself (its model is about 2.4 M parameters); templates and saved plans
  are later, separate proposals.

## Measured

A clap tool built offline (`linecount`): "linecount words in notes.txt" → offer → no manual →
`linecount --help` (y) → 4 forms (y) → `linecount -w notes.txt` (y) → 3.

## Stage

Stage 3 (agent).

## Impact

- Specs: command-agent.
- Code: `agent/src/{manual,agent,help}.rs`; safety rule 13; agent/README.md.
