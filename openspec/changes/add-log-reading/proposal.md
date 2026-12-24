# Logs explained by rules, and stricter GPT explanations

## Why

A GPT trained on 3,500 explained logs (2026-12-24) passed the number check on 43 of 70 held-out
logs, but reading those replies showed wrong names and wrong conclusions: disk `sdb` for `sdc`,
"none" for a login that worked. The same reading of the installed GPT: of 80 explanations it
would show on dev, 2 equal the true one ("You are logged in as md" for priya). The check only
compares numbers.

## What Changes

- `agent/src/logs.rs`: after a log was shown, "what does this mean?" and "anything suspicious
  here?" are answered by rules that count and copy from the lines. It says what it looked for
  when it finds nothing, never that all is well.
- `outputs::grounded`: a GPT explanation is shown only when it is finished and every word in it is
  in the output or is one of the fixed words such explanations use.
- `intent eval-gpt --replies FILE` writes each explanation next to the true one.

## Invariants

- Nothing runs without `y`; reading a log proposes nothing.

## Stage

Stage 3 (agent).
