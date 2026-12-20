# Learn a program's reading modes (tar -t)

## Why

tar learned only `--help` and `--version`: its SYNOPSIS gives one line per mode (`tar -t [-f
ARCHIVE] [OPTIONS] [MEMBER...]`), and those lines are left out on purpose, because a mode's values
belong to that mode only (tar once learned `tar -x {file}` from them). "list the files in
archive.tar with tar" found nothing. Trying it also showed "make a tar archive of src" could match
a listing form on "archive" alone.

## What Changes

- A mode's SYNOPSIS line becomes one command when the mode only reads: its option's description
  starts with a safe verb and names no risky action ("List the contents of an archive"). Its file is
  the line's option with a value (`-f ARCHIVE`); every other value must be optional. Writing modes
  (`-c`, `-x`) are still never learned.
- A request with a word that changes something (make, create, extract, delete …, as typed) fits
  only a learned form whose phrase says it (or a synonym).
- Synonym "inside"/"contents" → content.

## Impact

- `agent/src/manual.rs` (`mode_forms`, `option_summary`, `synopsis_texts`), `agent/src/skills.rs`,
  `agent/scenarios/learned.txt`. Sweep of 81 tools: only tar gains a form.
