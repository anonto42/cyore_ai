# Retest a finding against its evidence

## Why

A finding (add-findings) is bound to the command that proved it. Over time the thing it found may
be fixed — or may still be there. ARTEX has a dedicated retester agent that re-runs a finding and
records Still reproducible / Fixed / Cannot confirm. Cyore's model is tiny and cannot judge a fix,
so the honest adaptation keeps the human in the loop: `retest <n>` re-runs the finding's exact
command (shown and confirmed like every command), then compares the new output to the saved
evidence. Cyore only claims what it can see — that the output is the same (reproducible) or that it
changed (cannot confirm) — and the user decides when something is truly fixed.

## What Changes

- `retest <n>` re-runs finding n's saved command through the normal checked-and-confirmed path.
  After it runs, Cyore compares the new output to the saved evidence:
  - the command was declined or did not run → status unchanged, "not retested".
  - new output equals the saved evidence → status `reproducible`.
  - new output differs → status `cannot confirm`, with a note that if it is fixed the user can say
    so.
- `findings resolve <n>` sets a finding to `fixed`; `findings reopen <n>` sets it back to `open`.
  Cyore never sets `fixed` on its own — only the user does.
- The retest keeps the original finding and its evidence; only the status changes.
- `help findings` covers retest and the status words.

## Impact

- `agent/src/findings.rs` (status setters in `FindingsTool`; a verdict helper), `agent/src/agent.rs`
  (the `retest` verb: it must run a command and then update the status, so it is handled in the
  agent, which now holds the findings store), `agent/src/help.rs` (the topic).
- No model, dataset or dependency change. Builds on add-findings.
