# Proposal

## Why

Cyore only understood English sentences. Typing a real command failed or went wrong: `ls` got
"not sure" (0.09), and `git push origin main` became `git remote -v` with confidence 1.00,
because the model rewrites everything into one of its 50 templates. There was also no `cd`, and
the prompt never showed where you are. The owner wants Cyore to feel like their shell:
the prompt shows the folder, `cd` moves around, and typed commands work, while every rule
from `safety.md` still holds.

## What Changes

- **Typed commands.** A step whose first word is an allowlisted program (in lowercase) and that
  reads like a command, not English, is proposed exactly as typed, without the model:
  `ls -la`, `git log --oneline -5`, `git clone <url>`. Quoted values stay one argument. A step
  starting with a blocked program (`rm …`, `sudo …`) is claimed too, so it is refused by the
  safety check instead of being guessed at by the model. So is a program path (`./x`), which the
  model once turned into `mkdir -p ./x`, and `cyore` itself ("you are already in Cyore"). Each command is still checked, shown,
  and run only after `y`.
- **`cd <folder>`.** It changes the folder Cyore runs commands in (`cd`, `cd ~`, `cd ..`,
  `cd -`, `cd "My Files"`). It runs no program, so it needs no `y`. A folder that does not
  exist is reported, and the rest of the request is skipped.
- **Agent-style screen** (owner's choice: inline, like Claude Code / Codex, not full-screen).
  A welcome box; an input box (rule, `> `, rule) with a status line (`cyore`, folder, `took Ns`);
  `● command  (why)`, output under `⎿`, `✓ done` / `✗ failed`. Colour unless `NO_COLOR` is set.
  When input is piped there is no box or colour.
- **Git network commands.** `git clone|fetch|pull|push` are allowed (as before: `git` has no
  argument rule), and this is now written down in `safety.md`. They get at least 300 s instead of
  10 s, so a clone is not killed halfway.
- **One-shot arguments.** After the first request word, every argument belongs to the request,
  so `cyore git log --oneline` and `cyore ls -h` work.

### Non-goals
- No new programs on the allowlist. `cp`, `mv`, `cargo`, … are still refused.
- No pipes, redirection or globbing (still "no shell"). No live output while a command runs.

### Invariants
- Stage 3. Nothing runs without `y`. `safety::check` stays the single choke point. `cd` runs no
  program.

## Capabilities

### New Capabilities
None.

### Modified Capabilities
- `command-agent`: typed commands, `cd`, shell-style prompt, git network timeout.

## Impact
- `agent/src/tools.rs` (`CdTool`, `CommandTool`, `Decision::ChangeDir`), `agent/src/agent.rs`
  (working folder, prompt, timing, timeouts), `agent/src/runner.rs` (runs in the working folder),
  `agent/src/main.rs` (argument parsing, colour, banner), new `agent/src/ui.rs` (styling, input
  box), docs and `safety.md`. One small dependency on Unix: `libc` (already in the lockfile) to
  read the terminal width.
