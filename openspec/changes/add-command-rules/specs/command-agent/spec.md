# Spec Delta

## ADDED Requirements

### Requirement: Deny rules
`rule deny <prefix…>` SHALL add a rule that refuses any command whose program followed by its
non-flag arguments begins with that prefix. A matching command SHALL be refused before it is shown
and SHALL NOT run. A rule SHALL be 1 to 8 tokens and SHALL only restrict: it SHALL NOT let any
command skip the safety check or the confirmation.

#### Scenario: A denied prefix
- **WHEN** the user has added "rule deny git push" and then asks to run "git push origin main"
- **THEN** the command is refused with the rule's reason and does not run

#### Scenario: Flags between program and pattern
- **WHEN** the rule is "rule deny git push" and the command is "git -C /repo push"
- **THEN** it does not match the rule

### Requirement: Warn rules
`rule warn <prefix…>` SHALL add a rule that prints a caution before the confirmation for a matching
command. The command SHALL still be shown and SHALL still require a `y`. When a command matches both
a deny and a warn rule, the deny SHALL apply.

#### Scenario: A warned prefix
- **WHEN** the user has added "rule warn curl" and then asks to run "curl http://host"
- **THEN** a caution is shown and the command still asks for confirmation

### Requirement: Managing rules
`rules` SHALL list the rules, and `rule forget <n>` SHALL remove one. Rules SHALL be saved to the
rules file, and SHALL work for the session without being written in a dry run.

#### Scenario: Listing and removing
- **WHEN** the user adds a rule, lists with "rules", then types "rule forget 1"
- **THEN** the rule is listed, then removed
