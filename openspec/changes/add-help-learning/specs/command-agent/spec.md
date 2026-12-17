# Spec Delta

## ADDED Requirements

### Requirement: Programs learned from their --help
When a program being learned has no manual, or nothing learnable in it, the agent SHALL offer
to read `<program> --help` (shown, confirmed), find its subcommands and options by the same
rules as a manual, and save them only after the owner confirms the full list. `<program>
--help` SHALL pass the safety check only as exactly that command, for a learnable program,
for that one reading.

#### Scenario: A Rust tool made with clap
- **WHEN** `linecount` has no manual and its `--help` lists `-w, --words` and `Usage: linecount [OPTIONS] <FILE>`
- **THEN** after two y, `linecount words {file}` → `linecount -w {file}` is offered

#### Scenario: Declined
- **WHEN** the owner answers n to `linecount --help`
- **THEN** nothing more runs and nothing is saved
