# Spec Delta

## ADDED Requirements

### Requirement: File and git overview requests
The catalog SHALL include intents for folder sizes, files over 100 MB, files changed in the last
day, empty files, the last commit, a file's git history, git tags, contributors and stashes, each
mapped to a read-only command of an allowlisted program.

#### Scenario: Biggest folders
- **WHEN** the generator writes the dataset
- **THEN** "which folders are biggest" style sentences are labelled `folder_sizes` with command `du -h -d 1 .`
