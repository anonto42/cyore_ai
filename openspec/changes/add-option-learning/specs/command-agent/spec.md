# Spec Delta

## ADDED Requirements

### Requirement: Options learned from a manual
When reading a program's manual to learn it, the agent SHALL offer each option that takes no
value of its own as a form, with the values the program's SYNOPSIS names, and SHALL NOT offer
options that take a value, options that delete, force, overwrite, edit in place or run code,
or any option of a program whose SYNOPSIS takes code to run. The forms SHALL be saved only
after the owner confirms the full list.

#### Scenario: jq's options
- **WHEN** jq's manual lists `--raw-output / -r:` and its SYNOPSIS is `jq [options...] filter [files...]`
- **THEN** `jq raw output {text} in {file}` → `jq -r {text} {file}` is offered

#### Scenario: A program that runs code
- **WHEN** sed's SYNOPSIS takes a script
- **THEN** only `sed version` and `sed help` are offered

### Requirement: Learned forms with values in other words
A request that names a learned program SHALL match a learned form with values when its other
words, in order, give exactly the form's values; the filled command SHALL be checked and shown
before it runs.

#### Scenario: In other words
- **WHEN** jq is learned and the user asks "jq raw output of .name in data.json"
- **THEN** `jq -r .name data.json` is proposed
