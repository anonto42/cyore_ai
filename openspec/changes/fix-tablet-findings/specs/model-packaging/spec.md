# Spec Delta

## ADDED Requirements

### Requirement: Installer follows the user's shell
`install.sh` SHALL put the PATH line in the rc file of the shell that started it, falling back to
`$SHELL` only when that shell is not zsh, bash or fish, and SHALL print the command that adds the
folder to PATH right away in that shell's syntax.

#### Scenario: fish in a chroot whose $SHELL is sh
- **WHEN** the installer is piped to `sh` from fish while `$SHELL` is `/bin/sh`
- **THEN** `fish_add_path ~/.cyore/bin` is added to fish's `config.fish`, not to `~/.profile`
- **AND** the hint says `fish_add_path`, not `export PATH=…`
