# Teach more, from an end-to-end audit of the agent

## Why

Before committing add-help-learning the owner asked to test the whole agent and fix what is
found, and to teach it as much as it can do. The audit ran about 60 sessions (commands,
knowledge, research, learning, shell mode, notes, shortcuts, refusals). Most were right; the
wrong ones were guesses: the router was unsure (or sure it was not a command) and the GPT
proposed something unrelated (`remove notes.txt` → `cat notes.txt`, `copy a to b` →
`exiftool b`, `asdf qwer zxcv` → `readelf -h zxcv`), or a value was dropped (`tail -n 20` for
"the last 5 lines").

## What Changes

- `RoutedInterpreter`: every word unknown to both brains → "I don't know the words …"; the
  router sure (≥ 0.8) that a request is unknown → the GPT's command or plan is not shown.
- `ChangeFilesTool` (copy, move, rename, delete, format: said plainly, cp/mv typed by the owner
  are still checked), `ShellSyntaxTool` (`|`, `>`, `&&`, `$(`: Cyore runs no shell).
- `remember that …` / a sentence with no answer yet is saved as the note.
- No learn offer after the owner declines to read about a tool.
- Folder search also reads "search for X in <folder>"; a file (`notes.txt`) is left to the
  model's new `search_file`.
- Dataset: `count` pool and `head -n {count=20}` / `tail -n {count=20}`; `search_file`
  (`grep -n {text} {file}`); plain names in the pattern pool; short search forms; unknown
  requests to copy, move, delete, format. Router retrained, best dev seed shipped. The GPT is
  not retrained (hours); the routed pair uses the router for the new forms.

## Impact

Only refusals and plain answers are added: nothing new can run.
