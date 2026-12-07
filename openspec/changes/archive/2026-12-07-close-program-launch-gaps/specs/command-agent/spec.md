# Spec Delta

## ADDED Requirements

### Requirement: env only prints the environment
The safety check SHALL refuse `env` with any argument, because it would start another program.

#### Scenario: env cannot start rm
- **WHEN** the command is `env rm -r junk`
- **THEN** it is refused before the user is asked

### Requirement: find only searches
The safety check SHALL refuse `find` with an action that deletes, writes or runs something
(`-delete`, `-exec`, `-execdir`, `-ok`, `-okdir`, `-fprint`, `-fprint0`, `-fprintf`, `-fls`).

#### Scenario: find -delete
- **WHEN** the command is `find . -name x -delete`
- **THEN** it is refused

### Requirement: git cannot run other programs
The safety check SHALL refuse git forms that run another program or write git settings, such as a
global `-c`, `--upload-pack`, `--output`, `bisect run`, `submodule foreach`, `rebase --exec` and a
`config` that writes; ordinary git commands SHALL still pass.

#### Scenario: Alias refused
- **WHEN** the command is `git -c alias.x=!ls x`
- **THEN** it is refused

#### Scenario: Ordinary git still runs
- **WHEN** the command is `git push -u origin main`
- **THEN** it passes the check and is shown for confirmation
