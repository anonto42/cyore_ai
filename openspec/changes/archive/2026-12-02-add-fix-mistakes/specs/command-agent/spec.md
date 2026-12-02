# Spec Delta

## ADDED Requirements

### Requirement: Fix mistakes
A typed program name one edit from exactly one allowed program SHALL be read as that program when
its letters are swapped or its arguments look like a command's, and the reason SHALL say so. After
a command failed, `fix` SHALL propose it again with a missing file or folder name replaced by the
single close name that exists.

#### Scenario: Swapped letters
- **WHEN** the user types `gti status`
- **THEN** the agent proposes `git status` with "read gti as git"

#### Scenario: Wrong file name
- **WHEN** `cat Cargo.tml` failed and the folder has `Cargo.toml`, and the user types `fix`
- **THEN** the agent proposes `cat Cargo.toml`
