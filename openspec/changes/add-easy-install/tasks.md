# Tasks

- [x] 1. `install.sh` (detect, latest/pinned, download, checksum, atomic install, PATH, up-to-date, --binary, --uninstall); shellcheck
- [x] 2. `install.ps1` (same for Windows)
- [x] 3. `scripts/test-install.sh` against a fake local release; `make test-install`; CI job
- [x] 4. `cyore --version`, `cyore upgrade` (`agent/src/upgrade.rs`), tests
- [x] 5. Release workflow: tag check, attach scripts; `make install`
- [x] 6. Docs (README, USAGE, RELEASES, CHANGELOG, safety rules), `make check`, `openspec validate add-easy-install --strict`
