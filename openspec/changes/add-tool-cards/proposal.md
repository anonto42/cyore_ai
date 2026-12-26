# Change: From "what is ripgrep" to using it

## Why
The owner asks about a tool Cyore does not know, lets it read about the tool, and then wants to use
it in ordinary words ("do a fast search with regex"). Learning from the manual worked, but the
steps around it did not: "ripgrep" was "not installed" (its program is `rg`), what the options mean
was read and thrown away, a learned tool was used only when named, and a few learned forms were
wrong (`rg --files {pattern} {file}`, `rg {file}`).

## What Changes
- A package name is read as its installed program ("what is ripgrep", "learn ripgrep"): Debian and
  Ubuntu packages.
- A card for each learned tool (`tools.json` next to `skills.txt`): what it is and every option its
  manual describes, also those Cyore never runs. "what is rg", "what does rg -i do", "which rg
  option shows line numbers", "the difference between -l and -c in rg" are answered from it, word
  for word, by no model.
- "do a fast search with regex for T.DO in src" uses a learned program that searches files, also
  when it is not named. "search for TODO in src" stays with `grep`.
- An option with its own SYNOPSIS line takes that line's values; deprecated options are left out;
  a line that starts with a required option gives no form of the program's own.
- Qwen's examples include a tool learned in the same session.

Nothing about what may run changes: only learned forms, one word for each value, each with its y.

## Impact
- Affected specs: command-agent
- Affected code: `agent/src/{cards,manual,skills,agent}.rs`, `agent/src/qwen/mod.rs`,
  `agent/scenarios/ripgrep.txt`
