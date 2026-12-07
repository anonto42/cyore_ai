# Spec Delta

## ADDED Requirements

### Requirement: Reports suggest the next topics to research
A report SHALL end with a "Read more" list of the article's most-referenced internal Wikipedia
topics, each listed once and most-referenced first, so one report leads the user to the next. The
subject's own page and non-article namespace pages SHALL be excluded. The report's "In the article"
list SHALL omit navigation and reference sections.

#### Scenario: Read more lists the next topics
- **WHEN** an article links several times to other Wikipedia topics and the user asks for a report
- **THEN** the report ends with a "Read more" section naming those topics, most-referenced first,
  each once, without the article's own subject

#### Scenario: Navigation sections are not listed as content
- **WHEN** an article has "See also", "References" and "External links" headings
- **THEN** none of them appears in the report's "In the article" list

#### Scenario: Nothing to read more
- **WHEN** an article links to no other Wikipedia topic
- **THEN** the report has no "Read more" section (and is otherwise unchanged)

### Requirement: Research sessions
The agent SHALL keep at most one current research session. `session start <name>` begins one,
`session end` ends it, and `session` shows the current session with its findings, or lists every
session when none is active. A note remembered while a session is active SHALL be tagged with it and
keep the tag on disk. The research graph SHALL group notes by session.

#### Scenario: Notes are tagged with the active session
- **WHEN** the user runs `session start kernels`, then remembers two notes
- **THEN** both notes are tagged with `kernels`, and `session` lists them as that session's findings

#### Scenario: End a session
- **WHEN** a session is active and the user runs `session end`
- **THEN** no session is active, and a note remembered afterwards has no session

#### Scenario: List sessions when none is active
- **WHEN** notes exist under one or more sessions and no session is active and the user runs `session`
- **THEN** the agent lists each session with how many notes it holds

#### Scenario: Graph groups notes by session
- **WHEN** notes belong to different sessions and the user asks for the graph
- **THEN** the written HTML draws each session's notes in its own colour
