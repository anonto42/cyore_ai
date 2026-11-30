# Spec Delta

## ADDED Requirements

### Requirement: Typed commands
The agent SHALL propose a step exactly as typed, without asking the model, when its first word
is an allowlisted or blocked program in lowercase and the step reads as a command rather than
English (no trailing `?` or `!`, no English function words after the program). A quoted value
SHALL stay one argument. The command SHALL be checked, shown, and run only after `y`, like every
other command.

#### Scenario: Typed command runs as typed
- **WHEN** the user types `git log --oneline -5` and answers `y`
- **THEN** the agent runs `git log --oneline -5` unchanged

#### Scenario: Blocked program refused
- **WHEN** the user types `rm -rf build`
- **THEN** the agent says `rm` is blocked and asks nothing

#### Scenario: English stays with the model
- **WHEN** the user types `who is logged in`
- **THEN** the step goes to the model, not to the typed-command tool

### Requirement: Change folder
`cd <folder>` SHALL change the folder in which later commands run, accepting `cd` (home), `~`,
relative paths, `..`, `-` (previous folder) and a quoted name with spaces. It SHALL run no
program and SHALL NOT ask for confirmation. A missing folder SHALL be reported and SHALL stop
the remaining steps of the request.

#### Scenario: cd then list
- **WHEN** the user types `cd src then ls` and answers `y`
- **THEN** `ls` runs in the `src` folder

#### Scenario: Missing folder
- **WHEN** the user types `cd nowhere then ls`
- **THEN** the agent says the folder does not exist and `ls` is not proposed

### Requirement: Agent-style screen
In interactive mode with a terminal, the agent SHALL show a welcome box, then read each request
in an input box (a rule, `> `, a rule) with a status line showing `cyore`, the current folder (the
home folder as `~`), and `took <time>` after commands that ran 2 s or longer. After Enter, the box
SHALL be replaced by `> <request>`. Without a terminal there SHALL be no banner, box, colour or
cursor movement.

#### Scenario: Status line shows the folder
- **WHEN** the user's home is `/home/u` and Cyore's folder is `/home/u/Code`
- **THEN** the status line under the input box shows `cyore · ~/Code`

#### Scenario: Request echoed after Enter
- **WHEN** the user types `help` in the input box
- **THEN** the box is wiped and the transcript shows `> help` followed by Cyore's answer

### Requirement: Agent-style transcript
Proposals SHALL be shown as `● <command>  (<why>)`, a command's output under `⎿`, and how it
ended as `✓ done` or `✗ failed: …`. Colour SHALL be used only at a terminal and never when
`NO_COLOR` is set.

#### Scenario: A command and its output
- **WHEN** the user types `git log --oneline -3` and answers `y`
- **THEN** the transcript shows `● git log --oneline -3  (typed command)`, the log under `⎿`, and `✓ done`

#### Scenario: A program path is never guessed at
- **WHEN** the user types `./target/dist/cyore` or `/usr/bin/ls`
- **THEN** the step is not sent to the model: Cyore says it is already running, or the safety check refuses the path

### Requirement: Git network commands
`git clone`, `git fetch`, `git pull` and `git push` SHALL be allowed and confirmed like any
other command, and SHALL get a timeout of at least 300 seconds.

#### Scenario: Clone is not cut short
- **WHEN** the user runs `git clone <url>` with the default `--timeout 10`
- **THEN** the command gets 300 seconds
