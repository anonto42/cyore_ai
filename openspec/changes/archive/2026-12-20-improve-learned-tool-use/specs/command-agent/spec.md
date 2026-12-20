# Spec Delta

## ADDED Requirements

### Requirement: A named learned tool is used or explained
A request that names a learned tool (its first word, or after "with", "using", "via" or "use")
SHALL be answered by that tool's learned forms whenever another part of the agent would answer
it with a different program; when no form fits, the agent SHALL say so and name the nearest
forms.

#### Scenario: No other program
- **WHEN** gzip is learned and the user asks "compress notes.txt with gzip"
- **THEN** no program other than gzip is proposed, and the agent says which gzip commands it learned

#### Scenario: Learned form over the folder tree
- **WHEN** tree is learned and the user asks "show only directories with tree"
- **THEN** `tree -d .` is proposed

### Requirement: Learned forms in other words
Matching a request to a learned form SHALL compare words by their stem, SHALL let a word of
another form lower that form's fit instead of ruling out every form, and SHALL NOT take a
request verb ("show", "list", "find", "search" …) as a value.

#### Scenario: Word endings
- **WHEN** sort is learned and the user asks "sort notes.txt numerically"
- **THEN** `sort -n notes.txt` is proposed

#### Scenario: Words of two forms
- **WHEN** rg is learned and the user asks "search for todo in notes.txt with rg ignoring case"
- **THEN** `rg -i todo notes.txt` is proposed

### Requirement: Safer and cleaner forms from a manual
Learning from a manual SHALL NOT offer options named compress, decompress or uncompress, SHALL
read an entry as a subcommand only when real flags and no prose follow its name, SHALL NOT start
an option's phrase with "this option", and SHALL give a program whose SYNOPSIS takes `FILES`
two file places.

#### Scenario: xz
- **WHEN** the user learns xz
- **THEN** `xz -z` and `xz -d` are not among the learned forms, and `xz -l {file}` is

#### Scenario: diff
- **WHEN** the user learns diff
- **THEN** `diff side by side {file} {file2}` = `diff -y {file} {file2}` is learned

### Requirement: Commands from a COMMANDS section
Learning from a manual SHALL read a bare name in a section headed COMMANDS as a command when
nothing but optional values follows it, and SHALL NOT learn one that needs a value.

#### Scenario: loginctl
- **WHEN** the user learns loginctl
- **THEN** `loginctl list-sessions` is learned, and `loginctl terminate-session` is not

### Requirement: Questions that ask a learned tool
A question that names a learned tool as the source of its answer SHALL be matched against that
tool's learned forms; a question about the tool itself SHALL NOT.

#### Scenario: According to hostnamectl
- **WHEN** hostnamectl is learned and the user asks "what is my hostname according to hostnamectl"
- **THEN** `hostnamectl hostname` is proposed

### Requirement: Subcommands that run other things
Learning from a manual SHALL leave out a subcommand whose summary starts with run, execute,
launch or install, or names a risky action.

#### Scenario: tmux display-popup
- **WHEN** the user learns tmux
- **THEN** `display-popup` ("Display a popup running shell-command") is not learned

### Requirement: Relearning drops what is now left out
Learning a tool again SHALL list the saved forms of it that run a subcommand or option the new
reading leaves out, and SHALL forget them only after the user's y.

#### Scenario: tmux display-popup saved before
- **WHEN** `tmux display-popup` is saved and the user learns tmux again and answers y
- **THEN** that form is forgotten, and with n it is kept

### Requirement: A named built-in program is the one that runs
When a request names an allowlisted program after "with", "using", "via", "use", "ask" or
"according to", and the brain's answer runs another program or is words, the agent SHALL
propose the router's best command among those running the named program, or say it has none;
it SHALL NOT propose another program.

#### Scenario: wc
- **WHEN** the user asks "count the words in notes.txt with wc"
- **THEN** a `wc` command is proposed, never `grep`

### Requirement: Files are paths
When a request contains words that look like paths, a learned form's file places SHALL be filled
only from them.

#### Scenario: paste
- **WHEN** paste is learned and the user asks "join the lines of a.txt with paste"
- **THEN** `paste join a.txt` is never proposed

