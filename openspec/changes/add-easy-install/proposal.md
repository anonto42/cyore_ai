# Proposal

## Why

Installing Cyore today means finding the Releases page, picking the right archive, checking
`SHA256SUMS.txt` by hand, unpacking it and putting `cyore` on the PATH. Updating means doing it all
again. The owner wants installing and updating to be one command, like opencode
(`curl -fsSL https://opencode.ai/install | bash`, `opencode upgrade`), but without opencode's
gaps (no checksum check, reinstalling when already up to date).

Stage: Stage 4 (packaging).

## What Changes

- `install.sh` (Linux, macOS; POSIX sh) and `install.ps1` (Windows), shipped as assets of every
  GitHub Release, so the one-liners always fetch the latest:
  `curl -fsSL https://github.com/anonto42/cyore_ai/releases/latest/download/install.sh | sh`
  `irm https://github.com/anonto42/cyore_ai/releases/latest/download/install.ps1 | iex`
  They detect the platform, find the latest release (or `--version vX.Y.Z`), download the
  archive and `SHA256SUMS.txt` from GitHub Releases, **refuse to install on a checksum mismatch**,
  install `cyore` to `~/.cyore/bin` (no sudo; `--dir` / `CYORE_INSTALL_DIR`), replace an old
  binary atomically, add the folder to PATH once (a marked line in the shell's rc file, or the
  Windows user PATH; `--no-modify-path`), and say "already up to date" when the installed version
  is the one asked for (`--force` reinstalls). `--binary FILE` installs a local build;
  `--uninstall` removes the binary and the PATH line. `~/.config/cyore/` (shortcuts, learned
  tools, history) is never touched.
- `cyore --version` prints `cyore X.Y.Z`.
- `cyore upgrade`: finds the latest release; if newer, says what it will do (download that
  release's `install.sh` and run it for this binary's folder, which checks the checksum) and asks
  `y`; a build from source (`target/`) is told to `git pull && make release` instead.
- `make install`: `make release`, then `install.sh --binary target/dist/cyore`.
- Release workflow: refuses a tag that does not match the crate version (so `upgrade` compares
  like with like) and attaches both scripts to the release.
- `scripts/test-install.sh` (`make test-install`, run in CI): installs, re-installs, upgrades,
  rejects a corrupted archive, and uninstalls, against a fake local release (`CYORE_RELEASE_URL`,
  `file://`), in a temporary HOME. No network.

### Non-goals
- Package managers (brew, apt, AUR, nix profile): later, once releases are regular.
- Automatic update checks at startup: Cyore stays offline unless asked.
- Intel Macs (no release build), signing binaries.
- No new Rust dependency: `cyore upgrade` uses `curl` and the script, as opencode's script does.

### Invariants
- `cyore upgrade` runs nothing before the user answers `y`; requests to the agent still go through
  the safety check (upgrade is a command-line subcommand, not a request).
- Nothing is installed whose checksum does not match `SHA256SUMS.txt` of that release.
- Minimal footprint: no new crates.

## Capabilities

### Modified Capabilities
- `model-packaging`: install and update scripts, release assets, tag check.
- `command-agent`: `--version`, `upgrade`.

## Impact
- New `install.sh`, `install.ps1`, `scripts/test-install.sh`; `agent/src/main.rs`, new
  `agent/src/upgrade.rs`; `.github/workflows/release.yml`, `ci.yml`; Makefile; README, docs/USAGE.md,
  docs/RELEASES.md, CHANGELOG, safety rules.
