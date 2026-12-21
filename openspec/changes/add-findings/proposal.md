# Findings with evidence (keep your receipts)

## Why

Cyore already runs a command, shows its output, and can `remember` that output as a free-text
note. But a note is not tied to the command that produced it: tomorrow you have the text, not the
proof. ARTEX's central idea is that every finding stays bound to the exact evidence that justifies
it. Adapted to Cyore's one-machine, human-in-the-loop model, that means: after a command runs,
record a short finding *and the command, its outcome and its captured output with it*, so later you
can see not just what you concluded but what you ran to conclude it.

This is memory, not learning and not autonomy — the same spirit as `remember`/`recall`: standard
library only, a small Markdown file per finding under `~/.config/cyore/findings/`, nothing
executed, nothing sent anywhere.

## What Changes

- `finding <description>` saves a finding: the description, bound to the last command that ran, its
  outcome, the folder it ran in, and its captured output (the evidence). With nothing run yet, or a
  description that is only a note, Cyore says so instead of saving an empty finding.
- `findings` lists saved findings, newest last: id, status, description and the command.
- `findings <n>` shows one finding in full: description, status, when, the command and outcome, and
  the captured output that proves it.
- `findings forget <n>` removes one.
- Each finding carries a status, `open` at first, so a later retest loop (a separate change) can
  move it to reproducible / fixed / cannot-confirm without changing this store.
- `--findings DIR` overrides the folder (default `findings/` beside the notebook); dry run keeps
  findings for the session but writes nothing, exactly like notes.
- `help findings` explains it; the tool joins the help list.

## Impact

- New `agent/src/findings.rs` (modeled on `notes.rs`); wired in `agent/src/agent.rs`,
  `agent/src/main.rs` (the `--findings` flag and default folder), `agent/src/help.rs` (a topic),
  `agent/src/lib.rs` (the module).
- No model, dataset or safety change; no new dependency.
