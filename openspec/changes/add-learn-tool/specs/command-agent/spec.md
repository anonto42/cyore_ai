# Spec Delta

## ADDED Requirements

### Requirement: Learning a tool
`learn <tool>` SHALL refuse a tool that can never be learned, and otherwise record the tool as
being learned, say whether it is installed, propose the Wikipedia report about it (shown and
confirmed), and explain how to teach it forms.

#### Scenario: Learn ssh
- **WHEN** the user types `learn ssh` and answers `y`
- **THEN** the agent shows the report and says to teach forms such as `teach ssh version = ssh -V`

#### Scenario: Never learnable
- **WHEN** the user types `learn bash`
- **THEN** the agent refuses, saying a shell can never be learned, and records nothing

### Requirement: Teaching and using learned forms
`teach <phrase> = <command>` whose program is a tool being learned SHALL save a learned form after
the safety check. A request matching the phrase SHALL propose the command, shown and confirmed.

#### Scenario: Teach and use
- **WHEN** the user types `learn ssh`, then `teach ssh version = ssh -V`, then `ssh version`
- **THEN** the agent proposes `ssh -V`

### Requirement: Learned forms in the safety check
A program that is not on the allowlist SHALL pass the safety check only when the command is
exactly a learned form, with each `{name}` word equal to that request value. It SHALL be refused
when it is never learnable, and a remote shell form SHALL have at most one non-option word.

#### Scenario: Only the taught form
- **WHEN** `ssh -V` is a learned form and the command is `ssh -v`
- **THEN** the command is refused as not on the allowlist

#### Scenario: No remote command
- **WHEN** the user types `teach run uptime on {host} = ssh {host} uptime`
- **THEN** nothing is saved: a remote shell form may not run a command on another machine
