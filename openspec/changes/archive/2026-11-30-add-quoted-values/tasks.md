# Tasks

- [x] 1. `agent/src/quoting.rs`: extract (quote rules, stand-ins by shape, unclosed quote) and restore; tests
- [x] 2. `safety.rs`: `ARG_SPACE` handling in `check` and quoted `Display`; tests (one argument, display, blocked patterns still caught)
- [x] 3. `ModelTool` uses extract/restore; refuses unused values; agent tests with the fake model
- [x] 4. Real check with the model (`cyore --dry-run`), docs (`agent/README.md` limits, README), CHANGELOG; `make check`; validate
