# Spec Delta

## ADDED Requirements

### Requirement: One-line install
Every release SHALL include `install.sh` and `install.ps1`. Run without options, the script SHALL
install the latest release's `cyore` for the platform into `~/.cyore/bin` after checking the
archive against the release's `SHA256SUMS.txt`, and add that folder to the PATH once.

#### Scenario: Fresh install
- **WHEN** a user on Linux x86_64 runs `curl -fsSL …/releases/latest/download/install.sh | sh`
- **THEN** `~/.cyore/bin/cyore` is the latest release's binary and the shell rc file has one `# cyore` PATH line

#### Scenario: Corrupted download
- **WHEN** the downloaded archive does not match its line in `SHA256SUMS.txt`
- **THEN** nothing is installed and the script exits with an error

#### Scenario: Already up to date
- **WHEN** the installed `cyore --version` equals the version to install
- **THEN** the script says it is already up to date and changes nothing

### Requirement: Uninstall
`install.sh --uninstall` SHALL remove the installed binary and the PATH line it added, and keep
`~/.config/cyore/`.

#### Scenario: Uninstall keeps settings
- **WHEN** the user runs `install.sh --uninstall`
- **THEN** `~/.cyore/bin/cyore` and the `# cyore` PATH line are gone and `~/.config/cyore/` is unchanged

### Requirement: Release tag matches the version
The release workflow SHALL fail when the tag is not `v` followed by the crate version.

#### Scenario: Mismatched tag
- **WHEN** tag `v0.10.0` is pushed while the crates are version 0.9.0
- **THEN** the release fails before building
