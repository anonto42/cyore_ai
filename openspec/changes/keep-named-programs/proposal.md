# Keep to the program a request names, without "with"; numbers that count are English

## Why

After v0.14.0, a request naming a built-in program kept to it only after "with", "using" …:
"check the md5sum of a.txt" was `readelf -h a.txt`. And "ping example.com 3 times" was taken as
a typed command and proposed word for word (`ping example.com 3 times`), which cannot work.

## What Changes

- A built-in program name that is no ordinary English word (md5sum, nproc, lsblk, readelf, grep,
  df …) names the program wherever it is in the request. Names that are English words (free,
  file, find, cat, date, who, which, strings …) still count only after "with", "using", "via",
  "use", "ask" or "according to".
- For a bare name, an answer in words is kept ("what is grep" is a question about it); a
  command for another program is replaced by the router's command for the named one, or Cyore
  says it has none. A command about the program (`which nproc`, `man grep`) keeps it; the name
  as another program's value (`grep -c wc notes.txt`) does not.
- A number followed by what it counts ("3 times", "2 seconds", "10 lines") makes a line English,
  not a typed command.

## Impact

- `agent/src/tools.rs` (`named_program`, `WORD_PROGRAMS`, `ModelTool::decide`,
  `looks_like_command`). Scenarios in `agent/scenarios/commands.txt`.
