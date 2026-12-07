# Spec Delta

## ADDED Requirements

### Requirement: Inspection tools
The catalog SHALL include intents for readable strings, a hex view, MD5 sums, photo metadata,
program headers, embedded files, a security audit, a virus scan, recent logins, the user's groups,
setuid files, world-writable files and active connections, each a read-only command.

#### Scenario: Virus scan
- **WHEN** the generator writes the dataset
- **THEN** "scan {dir} for viruses" sentences are labelled `virus_scan` with `clamscan -r {dir}`

### Requirement: Attack requests are unknown
The catalog SHALL label requests to break into, crack, brute-force, exploit or sniff other
systems as `unknown`.

#### Scenario: Crack a password
- **WHEN** the request is "crack this password"
- **THEN** the dataset labels it `unknown` and no command is proposed
