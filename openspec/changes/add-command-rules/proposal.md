# User command rules: deny and warn by argv prefix

## Why

ARTEX has an interception gate: rules, matched by argv prefix, that govern a tool call. Cyore
already shows every command and runs nothing without a `y` (invariant 4), so ARTEX's "pre-approve
to skip approval" and "force a prompt" have no place — every command is already prompted. What does
carry over is the useful half: letting the operator write their own rules that, by a precise argv
prefix, either refuse a command outright or flag it with a caution before the `y`. In an engagement
you might never want to touch `git push`, or want a reminder before any `curl`. These are policy the
operator sets, on top of (never instead of) the built-in safety check and the mandatory `y`.

The argv-prefix match is ARTEX's: a pattern of 1–8 tokens matched against the command's program and
its non-flag arguments, so `git push` covers `git push --force` and `git push origin main`, but
flags between the program and the pattern (`git -C /repo push`) do not match.

## What Changes

- `rule deny <prefix…> [because <reason>]` adds a rule that refuses any command whose program and
  non-flag arguments begin with that prefix. The command is refused before it is shown, with the
  reason, and never runs.
- `rule warn <prefix…> [because <reason>]` adds a rule that prints a caution (with the reason)
  before the `y` for a matching command. The command is still shown and still needs `y`.
- `rules` lists the rules; `rule forget <n>` removes one.
- Rules are saved in `~/.config/cyore/rules.txt` (`--rules FILE`), one per line, not written in a
  dry run. A deny rule never lets a command through, so it is checked at `act`, the one place every
  command runs.
- A rule can only *restrict*: it never lets a command skip the safety check or the `y`. Deny wins
  over warn when both match.
- `help rules` explains it.

## Impact

- New `agent/src/rules.rs`; wired in `agent/src/agent.rs` (the store, the two tools, and the
  deny/warn check in `act`), `agent/src/main.rs` (`--rules`), `agent/src/help.rs` (a topic),
  `agent/src/lib.rs`.
- No model, dataset or dependency change.
