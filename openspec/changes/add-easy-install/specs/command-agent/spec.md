# Spec Delta

## ADDED Requirements

### Requirement: Version and upgrade
`cyore --version` SHALL print `cyore` and the version. `cyore upgrade` SHALL compare the running
version with the latest release, say when it is already up to date, and otherwise say what it will
download and run, and run the release's install script for this binary's folder only after `y`.

#### Scenario: Up to date
- **WHEN** the running version is the latest release
- **THEN** `cyore upgrade` says it is already up to date and runs nothing

#### Scenario: Newer release
- **WHEN** a newer release exists and the user answers `n`
- **THEN** nothing is downloaded or run
