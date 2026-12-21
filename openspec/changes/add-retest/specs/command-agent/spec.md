# Spec Delta

## ADDED Requirements

### Requirement: Retest a finding
`retest <n>` SHALL re-run finding n's saved command through the usual checked, shown and confirmed
path, then compare the new output to the saved evidence. When the command was declined or did not
run, the status SHALL be unchanged. When the new output equals the saved evidence, the status SHALL
become `reproducible`. When it differs, the status SHALL become `cannot confirm`. The finding and
its original evidence SHALL be kept; only the status changes.

#### Scenario: Still reproducible
- **WHEN** a finding's command is retested and prints the same output as its saved evidence
- **THEN** the finding's status becomes `reproducible`

#### Scenario: Output changed
- **WHEN** a finding's command is retested and prints different output
- **THEN** the finding's status becomes `cannot confirm`

#### Scenario: Not run
- **WHEN** the user declines the retest command
- **THEN** the finding's status is unchanged

### Requirement: The user decides a fix
`findings resolve <n>` SHALL set finding n's status to `fixed`, and `findings reopen <n>` SHALL set
it to `open`. Cyore SHALL NOT set a finding to `fixed` on its own.

#### Scenario: Resolving
- **WHEN** the user types "findings resolve 1"
- **THEN** finding 1's status becomes `fixed`
