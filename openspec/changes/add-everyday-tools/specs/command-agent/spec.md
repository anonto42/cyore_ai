## ADDED Requirements

### Requirement: Words a learned command does not use
The agent SHALL name the words of a request that a proposed learned command does nothing with,
before asking for confirmation, and SHALL NOT propose a learned command that ignores a name given
with "called" or "named".

#### Scenario: Mail servers
- **WHEN** dig is learned and the user asks "get the mail servers of example.com with dig"
- **THEN** `dig example.com` is shown with "it does nothing for: mail, server"

### Requirement: An answer is not a failure
The agent SHALL report exit status 1 of `diff` and `cmp` as "they differ", and of `grep` and `rg`
without output as "nothing found".

#### Scenario: Different files
- **WHEN** the user confirms `diff a.txt b.txt` and the files differ
- **THEN** the agent says they differ, not that it failed
