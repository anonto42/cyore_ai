# Spec Delta

## ADDED Requirements

### Requirement: User shortcuts
The agent SHALL let the user save `teach <phrase> = <command>`, remove `forget <phrase>`, and
list `shortcuts`. A step equal to a saved phrase (case-insensitive, trailing `?!.` ignored)
SHALL propose its command, which SHALL be checked, shown and run only after `y`. Shortcuts SHALL
persist in a file between runs, and nothing SHALL be saved in dry-run mode.

#### Scenario: Teach and use
- **WHEN** the user types `teach deploy site = git push origin main`, then `Deploy site!` and answers `y`
- **THEN** the shortcut is saved and the agent runs `git push origin main`

#### Scenario: Unsafe command refused at teach time
- **WHEN** the user types `teach clean = rm -rf build`
- **THEN** nothing is saved and the agent says `rm` is blocked

#### Scenario: Reserved phrase refused
- **WHEN** the user types `teach help = ls`
- **THEN** nothing is saved and the agent says the phrase is reserved

#### Scenario: Hand-edited file still checked
- **WHEN** the shortcuts file contains `wipe = rm -rf /` and the user types `wipe`
- **THEN** the command is refused before confirmation

#### Scenario: Forget
- **WHEN** the user types `forget deploy site`
- **THEN** the shortcut is removed from the file and `deploy site` goes to the model again
