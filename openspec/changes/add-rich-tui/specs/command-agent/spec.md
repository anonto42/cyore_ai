# Spec Delta

## ADDED Requirements

### Requirement: Command and report rendering
At a terminal with colour, the agent SHALL colour a proposed command by part so the program, its
options and its values are distinguishable, and SHALL render a research report with light Markdown
(headings, bullets, inline emphasis and code). With colour off or output piped, the text SHALL be
unchanged (no escape codes), so it stays readable and testable.

#### Scenario: Highlighted command
- **WHEN** the agent proposes `ls -la src` at a colour terminal
- **THEN** the program, the option and the value are shown in different styles, and the plain text
  (colour off) is exactly `● ls -la src  (…)`

#### Scenario: Piped output has no colour
- **WHEN** output is piped
- **THEN** no ANSI escape codes appear in the proposal or the report

### Requirement: Slash-command completion
At a terminal, when the input begins with `/`, the agent SHALL show the matching slash commands
under the input box as the user types, and Tab SHALL complete the command (to the longest shared
start, or fully when exactly one matches). The command list SHALL be a single source of truth
shared by completion and `/help`.

#### Scenario: Completing a command
- **WHEN** the user has typed `/st` and presses Tab
- **THEN** the line becomes `/status`

#### Scenario: Several matches listed
- **WHEN** the user has typed `/h`
- **THEN** the matching commands (for example `/help`, `/history`) are shown under the box

### Requirement: Live brain and theme
The agent SHALL change its brain and its colour theme without restarting. `/brain
joint|transformer` SHALL load that built-in model and use it for the next requests; `/theme <name>`
SHALL change the accent colour. Each with no argument SHALL show the current value and the choices.
`/brain` SHALL load only a model built into the binary and SHALL change nothing about the safety
check.

#### Scenario: Switch brain
- **WHEN** the user runs `/brain joint` while the transformer is active
- **THEN** the agent confirms the joint model is now in use and later requests use it

#### Scenario: Show the current theme
- **WHEN** the user runs `/theme` with no argument
- **THEN** the agent shows the current theme and the available themes

### Requirement: Reverse search and activity indicator
At a terminal, Ctrl-R SHALL search earlier requests: as the user types, the most recent match is
shown; Ctrl-R again steps to an older match; Enter accepts it into the input; Esc cancels back to
what was typed. While a command runs longer than a short threshold, the agent SHALL show an
activity indicator (a spinner and the elapsed seconds), removed when output or the result appears.

#### Scenario: Find an earlier request
- **WHEN** the user presses Ctrl-R and types part of an earlier request
- **THEN** the most recent matching request is shown, and Enter puts it on the input line

#### Scenario: Working indicator
- **WHEN** a command runs longer than the threshold without output
- **THEN** a spinner with elapsed seconds is shown and then cleared when the command responds
