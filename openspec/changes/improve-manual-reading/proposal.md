# Read more of each manual correctly

## Why

Re-running the everyday requests for 67 learned tools after v0.15.0 showed manuals read wrongly:
objdump learned 34 options without the file they read (`objdump --headers`), od none of its
formats (`-x`, `-c`: their descriptions start in lowercase, so the words were taken as values),
rev not its own form (`rev {file}`: "copies … to standard output" was read as copying files),
and "wrap notes.txt at 20 columns" or "dump a.txt as hex" found no command.

## What Changes

- An option's description may start in lowercase after the manual's wide gap, but only in a list
  of options (cut's `-M` row of its table of ranges is no option); "same as -t x2," is left out of
  what it does.
- The last bare word of a synopsis is a value even when the manual's brackets do not balance.
- "Copies … to standard output" only prints.
- Description phrases for forms with values too, with the values after them; none from a
  description that starts with a negation ("do not …", "Don´t …").
- Synonyms "column(s)"/"wide" → width, "hex" → hexadecimal, "dedupe"/"distinct" → unique; "dump"
  is a request verb.

## Impact

- `agent/src/manual.rs`, `agent/src/skills.rs`, scenarios in `agent/scenarios/learned.txt`.
- An 81-tool learning sweep before and after: more forms for 32 tools, none lost but cut's and
  numfmt's wrong `-M`; the everyday requests that get a command went from 63 to 69.
