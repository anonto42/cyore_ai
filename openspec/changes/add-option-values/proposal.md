# Change: Values inside options, from a small reviewed list

Status: built 2026-12-26.

## Why
"Show the first column of people.csv with cut" and "get the mail servers of example.com with dig"
need an option with its own value (`cut -d , -f 1 people.csv`, `dig -t MX example.com`). Such
options are never offered from a manual, for a good reason: the value may be a file to write or a
program to run (`sort -o`, `curl -o`, `tar --to-command`), and a manual does not reliably say which.

## What Changes
- A list in the code of option forms checked by hand, offered with a tool's other commands when it
  is learned, only if its manual describes those options. First: cut (column of a comma or tab
  file), dig (record type), lsof (network), journalctl (errors only, one service),
  sort (by column).
- Two new kinds of value, each with a fixed shape the safety check enforces: `{record}` (one of A,
  AAAA, MX, TXT, NS, CNAME, SOA) and `{unit}` (letters, digits, `.`, `-`, `_`, `@`).
- Everyday words for them: "first column" is 1, "mail servers" is MX.
- `teach` accepts a lone `,` as an argument (`cut -d , -f {count} {file}`), instead of reading it
  as "and then".
- `teach` checks a command with a sample of the right kind: every taught `{count}` or `{url}` was
  refused ("the count \"sample\" is not a number").

## What Does Not Change
Options with values are still never guessed from a manual. Only learned forms run, one word for
each value, never starting with `-`, never through a shell, each with its own y. No check is
loosened; two are added.

## Considered
- Guessing from the manual which values are safe: refused, one wrong guess can overwrite a file.
- lsof by port (`-i :8080`): a joined value, left out; `ss` shows ports already.
- Joined values (`-f1`, `-d,`): need a looser check, and separate words do the same.

## Impact
- Affected specs: command-agent
- Affected code: `agent/src/{manual,skills,safety,shortcuts}.rs`, `.agents/shared/rules/safety.md`
  rule 13
