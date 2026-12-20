# Spec Delta

## ADDED Requirements

### Requirement: Program names without a marker
A built-in program name that is not an ordinary English word SHALL name the program to use
wherever it appears in a request; a command for another program SHALL then be replaced by the
named program's command, or by a sentence saying there is none. An answer in words SHALL be kept.

#### Scenario: md5sum
- **WHEN** the user asks "check the md5sum of notes.txt"
- **THEN** `md5sum notes.txt` is proposed

#### Scenario: A question about a program
- **WHEN** the user asks "where is nproc installed"
- **THEN** `which nproc` is proposed

### Requirement: Counted numbers are English
A line whose arguments contain a number followed by what it counts SHALL NOT be taken as a typed
command.

#### Scenario: ping
- **WHEN** the user types "ping example.com 3 times"
- **THEN** `ping example.com 3 times` is not proposed as typed
