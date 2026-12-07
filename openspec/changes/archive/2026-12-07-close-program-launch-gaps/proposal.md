# Proposal

## Why

Three allowlisted programs could start other programs or delete files with options that no
Cyore template writes, and `safety::check` accepted them (found while adding new tools):
`env rm -r x` (around the blocklist), `find . -delete` / `-exec`, and git's `-c alias.x=!cmd`,
`--upload-pack=cmd`, `--output=file`. Each still needed the user's `y`, but the safety layer must
refuse them on its own.

## What Changes

- `env`: only bare (prints the environment).
- `find`: any test, but no `-delete -exec -execdir -ok -okdir -fprint -fprint0 -fprintf -fls`.
- `git`: every subcommand, except the forms that run programs or write settings: global `-c`,
  `--config*`, `--exec-path`, `--upload-pack`, `--receive-pack`, `--exec`, `--extcmd`,
  `--output`, `--open-files-in-pager`, `--template`; `filter-branch`, `difftool`, `mergetool`;
  `bisect run`, `submodule foreach`, `rebase -x/--exec`, `clone|ls-remote|archive -u/-c`,
  `grep -O`; `config` only reads.

## Capabilities

### Modified Capabilities
- `command-agent`: argument rules for env, find and git.

## Impact
- `agent/src/safety.rs` (+ tests), `.agents/shared/rules/safety.md`, CHANGELOG.
