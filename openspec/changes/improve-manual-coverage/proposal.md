# Change: More manuals, and options found by their description

## Why
Some common tools taught almost nothing: Debian's `fdfind` has a manual that says `fd`, and ffmpeg
writes its options with one dash (`-codecs`). And a request in the manual's own words ("make a
table") found nothing when the option's name does not say them.

## What Changes
- A manual that calls the program by a shorter name (`fd` for `fdfind`) is read as that program's.
- `-word` options with no value whose description says "Show …" or "List …" are learned, each on
  its own, never with a file.
- When no phrase fits, the one learned option whose description says every word of the request,
  and whose name says nothing else, is proposed, with that description shown.
- "clean" and "clear" never propose a command that does not say so.

Tried and left out: letting Qwen choose among a tool's learned commands. Of 23 requests it chose
the right one once, and 3 wrong ones at the usual sureness.

## Impact
- Affected specs: command-agent
- Affected code: `agent/src/{manual,skills}.rs`, `agent/scenarios/everyday.txt`
