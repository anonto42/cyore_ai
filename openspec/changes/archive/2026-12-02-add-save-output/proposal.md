# Proposal

## Why

After "give me a report about X", the natural next wish is to keep it: "and save it to x.txt".
Cyore had no way to write output to a file (no shell, so no `>`).

## What Changes

- `SaveTool` / `save_target`: "save it|that|the report to|in|as FILE", "save to FILE"; the file
  must look like one (a dot or a slash), quoted names may have spaces.
- `split_steps`: "… and save …" starts its own step.
- `Agent::save_output`: writes the last output (what `filter` uses) to the file, which Cyore
  writes itself; it is shown as "save N line(s) (B bytes) to FILE" and needs `y` (dry run: never
  written). Never an overwrite (`exists` check, then `create_new`); `/` and system folders
  refused (`safety::system_path_problem`); nothing to save before a command has output.
- Reports: notes above an article ("… redirect(s) here", "For other uses", "This article is
  about") are dropped per sentence, and pronunciation/audio brackets are removed.

### Invariants
- Writing a file is shown and confirmed like a command; nothing is ever overwritten.

## Capabilities

### Modified Capabilities
- `command-agent`: saving output.

## Impact
- `agent/src/{tools,agent,steps,safety,webtext,shortcuts,help}.rs`, docs.
