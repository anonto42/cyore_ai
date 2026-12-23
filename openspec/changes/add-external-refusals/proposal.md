# Refusal examples from an outside dataset

## Why

The owner wants Cyore to learn from public datasets. The first one,
mecha-org/linux-command-dataset (Apache-2.0, 8,669 request → command rows), mostly does not fit
Cyore as written. Only 19% of its commands use a program Cyore may run without shell syntax, and
only 2.7% match a command Cyore knows, some of them mislabelled ("Show last 5 lines" →
`tail -n 5 file.txt` makes up a file name). Training on its commands would teach Cyore commands
its own safety check refuses.

Its requests are useful anyway. About 2,000 of them ask for exactly what Cyore must hand back:
deleting files, changing users, groups and permissions, formatting and mounting disks, killing
processes, starting services, installing packages, shutting down. Today `unknown` learns those
from a few short catalog lines. Real-sounding requests in many wordings ("Lock internal_user's
credentials", "Purge configs", "Format flash drive to ntfs on /dev/sdg6") are what the router
meets in use.

## What Changes

- `dataset/src/external.rs`: a selection rule (one simple command; after `sudo`, the program is
  one that deletes or changes users, permissions, disks, services, packages, schedules or power;
  not a read-only form like `fdisk -l` or `systemctl status`; braces dropped; each request once).
  Every tenth selected request goes to a `[check]` section that is never trained on.
- `make refusals-import` (`dataset/src/bin/refusals-import.rs`) writes the selection to
  `dataset/external/refusals.txt`, checked in, with the source, revision and license in its
  header. The downloaded JSON stays in git-ignored `data/external/`.
- The generator adds half of `--per-intent` of the `[train]` requests as extra `unknown` examples,
  on top of `unknown`'s own share, in a seeded order, skipping any held-out sentence.
- The router is retrained, and its dev scores are compared with the previous ones as a mean over
  seeds 1, 2 and 42. The `[check]` requests measure how many unseen refusals it gets right.

## Non-goals

- No command from the outside dataset is trained on, and the allowlist does not change.
- The GPT is not retrained here (its corpus picks the new `unknown` examples up through
  `make gpt-data` at its next training).
- No change to the development or test sets: they stay hand-written.

## Invariants

- Reproducibility: the selection is checked in and compiled in, so every machine and CI trains
  on the same requests; the import is deterministic.
- Evaluation integrity: held-out sentences are never trained on; `[check]` is measured, not
  trained; test numbers are only reported.
- Safety: none of the refused programs is on the allowlist (a test checks).

## Stage

Stage 2 (dataset and router). Builds on add-llm-data (the same session's tooling); no overlap
with active agent changes.
