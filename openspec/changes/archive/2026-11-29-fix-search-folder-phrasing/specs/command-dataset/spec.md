# Spec Delta

## ADDED Requirements

### Requirement: Folder-first search phrasing
The `search_text` intent's training phrasings SHALL include the verb-folder-target word order
("search {dir} for {text}"), so that a plain folder word in that position is tagged as the
folder.

#### Scenario: Plain folder word before "for"
- **WHEN** the retrained model predicts "search src for TODO"
- **THEN** the command is `grep -rn TODO src`

#### Scenario: Target-first order still works
- **WHEN** the retrained model predicts "search for TODO in src"
- **THEN** the command is `grep -rn TODO src`
