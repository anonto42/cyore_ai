# Spec Delta

## ADDED Requirements

### Requirement: Asking about a tool
Asked "do you know X" about an installed or learned program, the agent SHALL answer first:
with some of its learned commands, or that it has not learned it yet, followed by the learn
flow (research, documentation, manual), each step shown and confirmed.

#### Scenario: Not learned yet
- **WHEN** the owner asks "do you know tmux" and tmux is installed but not learned
- **THEN** Cyore says "Not yet, but I can learn it" and proposes reading its official site

### Requirement: Values from a manual's synopsis
When learning subcommands from a manual, the agent SHALL also offer a form with a target value
for a `[-t target-…]` option and a named form for a value the description names, and SHALL
add a flag the description says keeps the program off the terminal or sends its output to
stdout.

#### Scenario: A named session
- **WHEN** tmux's manual is learned
- **THEN** "start a new tmux session named work" proposes `tmux new-session -d -s work`

### Requirement: Routines
`teach <phrase> = <request>, then <request>` SHALL save a routine; saying the phrase SHALL run
its requests as steps, each decided, checked and confirmed when it runs.

#### Scenario: A routine with a value
- **WHEN** the owner taught `open project {text} = start a new tmux session named {text}, then show the tmux windows in {text}` and says "open project web"
- **THEN** `tmux new-session -d -s web` and `tmux list-windows -t web` are proposed as two steps, each needing y
