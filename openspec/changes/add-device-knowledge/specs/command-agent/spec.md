# Spec Delta

## ADDED Requirements

### Requirement: Knowing the installed tools
`learn all the commands on this device` SHALL run `man -s 1,8 -k .` only after it is shown and
confirmed, and SHALL keep each installed program with its one-line purpose. `which tool can
<need>` SHALL then list the installed programs that best fit the need and what Cyore can do with
each. The list SHALL allow no program to run.

#### Scenario: Which tool
- **WHEN** the device list holds `gzip - compress or expand files` and the user asks "which tool
  can compress files"
- **THEN** gzip is listed, with "not learned yet: learn gzip"

### Requirement: Offering to learn a named tool
A request that names an installed, learnable program Cyore has not learned, and is not a
question about it, SHALL get an offer to learn the program from its manual (shown, confirmed);
once forms are saved, the request SHALL be answered with a proposal that needs its own `y`.

#### Scenario: Show my tmux sessions
- **WHEN** tmux is installed and not learned, and the user types "show my tmux sessions" and
  answers `y` three times
- **THEN** the tmux manual is read, its forms are saved, and `tmux list-sessions` runs

#### Scenario: A question stays research
- **WHEN** the user asks "what is tmux"
- **THEN** no offer is made before the research

### Requirement: Learned tools in other words
A request that names a learned tool SHALL propose the learned form whose words fit it best, and
SHALL ask which one when several fit equally.

#### Scenario: Own words
- **WHEN** `tmux new window` → `tmux new-window` is learned and the user types "start a new tmux
  window"
- **THEN** `tmux new-window` is proposed

### Requirement: Research is kept
Research that ran SHALL be kept in the notebook under its topic, and when the topic is an
installed program not yet learned, the agent SHALL offer to learn it from its manual.

#### Scenario: Research jq
- **WHEN** the user researches jq and answers `y`
- **THEN** the report is kept as the note "jq", and reading the jq manual is proposed
