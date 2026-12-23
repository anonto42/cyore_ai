# Spec Delta

## MODIFIED Requirements

### Requirement: Out-of-scope weight
The generator SHALL write twice `--per-intent` training examples for `unknown` from the catalog
and `--per-intent` for every other intent. It SHALL add up to half of `--per-intent` further `unknown`
examples from the checked-in outside refusal requests (`[train]` section), each once and never a
held-out sentence.

#### Scenario: Default counts
- **WHEN** the generator runs with `--per-intent 150`
- **THEN** every intent other than `unknown` has 150 training examples, and `unknown` has 300
  from the catalog plus up to 75 outside refusal requests

## ADDED Requirements

### Requirement: Outside refusal requests
The repository SHALL hold a selection of requests from mecha-org/linux-command-dataset whose
command deletes or changes users, permissions, disks, services, packages, schedules or power,
chosen by a documented rule that leaves out shell syntax, read-only forms and the commands
themselves. The file SHALL name the source, its revision and its license. Every tenth request
SHALL be kept out of training to measure refusals.

#### Scenario: A user deletion is a refusal
- **WHEN** a row asks "Delete ftp_user and its files" with command `userdel -r ftp_user`
- **THEN** the request is selected, and it trains `unknown`

#### Scenario: A listing is not a refusal
- **WHEN** a row asks "Print all partition tables" with command `fdisk -l`
- **THEN** the request is not selected
