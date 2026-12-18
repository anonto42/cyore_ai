# Learning a program's values: numbers, web addresses and its own form

## Why

After improve-learned-tool-use, many learned tools still knew only `version` and `help`
(2026-12-18, 31-tool test): curl, seq, factor, shuf, base64 encode, dig … A form was offered
only for options that take no value, and only when the SYNOPSIS named every value with a name
Cyore knew (file, dir, pattern, text, host, process). So "download https://example.com with
curl", "count from 1 to 10 with seq" or "encode a.txt with base64" had no form.

## What Changes

- New value kinds, each with a shape the safety check enforces on every run: `{count}` (a
  number: digits only; NUM, NUMBER, N, COUNT, FIRST, LAST, INCREMENT …; several in one command
  are `{count}`, `{count2}`, `{count3}`) and `{url}` (one http(s) address).
- An option whose value is a number is offered (`shuf -n {count} {file}`), with the usual rules
  for risky names and descriptions. Options whose value is anything else stay out: it could be
  a file to write or a program to run.
- The program's own form, for each SYNOPSIS form whose values all have names (`base64 {file}`,
  `curl {url}`, `seq {count} {count2}`), phrased with its NAME line's words. Only when the NAME
  line says the program prints, shows, lists or searches and nothing that changes things
  (compress, write, delete, download …): xz's own form would compress and delete the file.
  It fits a request that names the tool and gives its values even with none of its phrase's
  words ("download https://example.com with curl"); any form whose words fit comes first.
- A program whose own action downloads or uploads (wget) gets no value forms. curl's options
  that save to a local file (`--remote-name` …), make or add to files (`--create-dirs`,
  `--append`), send the user's credentials (`--netrc`, `--location-trusted`, `--negotiate`,
  `--ntlm-wb`, `--socks5-gssapi`; a description mentioning a password or credentials) or turn
  off TLS checks (`--insecure`, `--ssl-allow-beast`) are risky (2026-12-18 sweep: curl 114
  phrases → 97).
- Matching takes numbers and URLs only from words shaped like them ("count from 1 to 10" is
  `seq 1 10`), and a form that would ignore a number or a file the request gives does not fit
  ("show the last 20 journal lines" is `journalctl -n 20`, not `journalctl -m`; "list the files
  in archive.tar" is not `tar --help`). "line" and "file" count as matched words for a form
  that takes the request's number.
- A program "only prints" when its NAME line says it prints, shows or lists, or else the first
  sentence of its DESCRIPTION does ("Print the prime factors …", factor; "Write a random
  permutation … to standard output", shuf). Such a program gets its own form, and its options
  alone even when its SYNOPSIS ends in an unnamed value (journalctl's `[MATCHES...]`).
- A SYNOPSIS line that starts with a required option is that mode's and gives no values to
  the other options (tar's `tar -c [-f ARCHIVE] [FILE...]` taught `tar -x {file}`). `ARG`
  alone is not code to run (a program that runs one says `COMMAND [ARG]...`).
- A value without a name (systemd's `-n, --lines=`) is a number when its description says so
  ("The argument is a positive integer"). An option whose name its description does not use
  (`--dmesg`: "Show only kernel messages") also gets its description as a phrase.
- A form matching only the request's verb ("show") while missing its own other words does not
  fit a request that says more ("show kernel messages" is not `journalctl --show-cursor`).
- SYNOPSIS reading: `FILE1 FILE2` are `{file} {file2}`; `objfile`/`inputfile` are files (not
  every "…file": zip's `zipfile`, patch's `originalfile`); `WIDTH` is a number; a repeatable
  `[FILE]...` also gives a two-file own form (paste); a line naming another program
  (`traceroute6 [options]`) ends the form; a description sentence writing to standard output
  ("The rev utility copies … to standard output") means the program only prints.
- journalctl's maintenance options (`--flush`, `--rotate`, `--sync`, `--relinquish-var`,
  `--setup-keys`) are risky. A bare `--` is not an option.

## Impact

- `agent/src/manual.rs` (value names, `synopsis_forms`, `plain_forms`, `option_value`),
  `agent/src/safety.rs` (`value_shape_problem`), `agent/src/skills.rs` (sample values, own
  form, shaped values).
- `dataset/`: slot pools `count2`, `count3`, `file2` and `url`, and slot names may end in
  digits (`is_slot_name`, shared by templates, phrasings and the human test set), so `make
  release` trains on learned forms that use them instead of skipping them with a warning. No
  catalog command uses these names: the generated dataset is byte-identical, and neither model
  needs retraining for this change.
