# Spec Delta

## ADDED Requirements

### Requirement: Commands from other manual pages
When a program's manual points to other manual pages for its commands, learning it SHALL offer,
as one list approved with one y, to read the manual index for those pages and the group pages it
lists, and SHALL offer from them only commands whose description starts with a reading verb,
with no risky word and nothing about secrets.

#### Scenario: docker
- **WHEN** the user learns docker and approves reading its pages
- **THEN** "list docker containers" proposes `docker container ls`, and `docker run` is not learned

#### Scenario: gh
- **WHEN** the user learns gh and approves reading its pages
- **THEN** "list my pull requests with gh" proposes `gh pr list`, and `gh auth token` is not learned
