# Reuse the trained GPT in releases

## Why

Every release trained the tiny GPT from scratch on GitHub's runner: up to 5 hours, so a release
took 5½ hours, and its GPT could come out worse than the one already trained and measured
locally (fine-tuned on 2026-12-18: dev command 73.1%, int8). The owner moved to the router
because GPT training is too expensive (add-router-brains); releases should not pay that cost
again each time.

## What Changes

- The GPT is trained once, on the owner's machine (`make release` fine-tunes it when its corpus
  changed, ~35 min), and `make gpt-publish` uploads its int8 files (`model-q8.bpk`, `meta.json`,
  `tokenizer.json`) to their own GitHub pre-release, tagged `gpt-<date>-<hash>` and never
  marked latest, so `releases/latest` stays the newest `cyore`.
- `release/gpt-model.txt` (committed) names that tag and the SHA-256 of each file.
- The release workflow trains only the router (seconds), downloads the GPT named in
  `release/gpt-model.txt`, and stops if a checksum differs. With no such file it builds a
  router-only `cyore` and says so. The model job's limit drops from 350 to 30 minutes.

## Impact

A release takes about 15 minutes instead of 5½ hours. The shipped GPT is the one measured
locally. After a dataset change the GPT must be fine-tuned and published again
(`make release`, then `make gpt-publish`) to learn the new requests; until then the router,
retrained in every release, answers them.
