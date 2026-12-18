# Tasks

- [x] `make gpt-publish`: upload the int8 GPT to a `gpt-<date>-<hash>` pre-release (not latest)
      and write `release/gpt-model.txt` with the tag and SHA-256 sums.
- [x] Release workflow: train the router only, download and verify the published GPT, build
      router-only when none is named; model job limited to 30 minutes.
- [x] Docs: `docs/RELEASES.md`, Makefile help, CHANGELOG.
- [x] Publish the fine-tuned GPT (`gpt-20261218-2c206a5d`) and release v0.13.0 with it.
- [x] Fix the Windows build (the full-screen frame is Unix-only), which stopped v0.12.0.
- [x] CI `other-systems`: clippy and the workspace tests on Windows and macOS on every push, so
      a break on those systems shows before a release; their dead-code warnings fixed.
