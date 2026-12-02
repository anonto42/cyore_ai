# Spec Delta

## ADDED Requirements

### Requirement: Option follow-ups
A follow-up that refers to the last result, such as "sort it by size" or "show more", SHALL propose
the last command with its options changed accordingly.

#### Scenario: Sort the listing
- **WHEN** the last command was `ls -l agent` and the user types `sort it by size`
- **THEN** the agent proposes `ls -lhS agent`

### Requirement: Report length
A request for a short report SHALL give a summary of 3 sentences, a detailed report 9, and a
report otherwise 5.

#### Scenario: Short report
- **WHEN** the user asks for `a short report about Mount Everest`
- **THEN** the summary has 3 sentences, starting with the article's opening sentence
