# Spec Delta

## ADDED Requirements

### Requirement: Reading modes
A program's SYNOPSIS line for one mode SHALL be learned as a command only when that mode's option
is described with a safe, reading verb; modes that write SHALL NOT be learned.

#### Scenario: Listing an archive
- **WHEN** tar is learned and the user asks "list the files in archive.tar with tar"
- **THEN** `tar -t -f archive.tar` is proposed

#### Scenario: Making an archive
- **WHEN** tar is learned and the user asks "make a tar archive of src"
- **THEN** no command is proposed
