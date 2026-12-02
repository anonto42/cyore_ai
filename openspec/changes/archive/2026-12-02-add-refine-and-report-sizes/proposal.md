# Proposal

## Why

Conversation in Cyore's own terms: after `ls -l agent`, people say "sort it by size" or "show
more", not the whole request again. And a report should come in the length asked for. A live
report on Mount Everest also showed that map captions before the article were summarised.

## What Changes

- `RefineTool`: "sort it|them by size|time|name", "show more|fewer [lines|results]", "show N
  lines", "only the big ones", "with hidden files", "reverse it", "do it recursively" change the
  last command (`ls` flags, `-n` of head/tail/git log, `-c` of ping, `find -size +100M` from ls
  or find). Only phrases that clearly refer to the last result; guard test over dataset sentences.
- `report_size` + `ReportSize`: short (3 sentences, 4 facts), normal (5, 8), detailed (9, 14).
- `make_report` reads prose only from the first paragraph that names the subject in bold.

## Capabilities

### Modified Capabilities
- `command-agent`: option follow-ups, report sizes.

## Impact
- `agent/src/{tools,agent,webtext,help}.rs`, docs.
