# Spec Delta

## ADDED Requirements

### Requirement: Copy and move without overwriting
`cp` and `mv` SHALL be allowed only with the options `-r -R -p -v -n` (`mv`: `-v -n`), with a source
and a destination, never on `/` or a system folder, and the checked command SHALL always contain
`-n` and `-v`.

#### Scenario: Existing destination kept
- **WHEN** `backup/a.txt` exists and the user runs `cp a.txt backup/` and answers `y`
- **THEN** the command shown is `cp -n -v a.txt backup/`, `backup/a.txt` is unchanged, and the agent says the destination was kept

#### Scenario: Force refused
- **WHEN** the user types `cp -f a.txt backup/`
- **THEN** the command is refused before any question

### Requirement: Cargo build commands only
`cargo` SHALL be allowed only with a subcommand from build, check, test, run, fmt, clippy, doc, tree,
new, init, bench, metadata, version.

#### Scenario: Install refused
- **WHEN** the user types `cargo install ripgrep`
- **THEN** the command is refused and names the allowed subcommands
