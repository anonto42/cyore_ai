# Spec Delta

## ADDED Requirements

### Requirement: Remembering an answer
The agent SHALL save the last command's or report's output as a note when the user asks to
`remember <title>`. A note SHALL hold the title, the date, the source if known, and the text, in a
plain file under the notebook folder. Saving a title that already exists SHALL replace that note.
The agent SHALL refuse when there is nothing to save, and SHALL save nothing in `--dry-run`. A note
SHALL never be executed and its text SHALL never be read as a command.

#### Scenario: Save the last output
- **WHEN** a command or report has produced output and the user asks `remember rust`
- **THEN** the agent writes a note titled `rust` with that output and says it was saved

#### Scenario: Nothing to save
- **WHEN** no command or report has produced output yet and the user asks `remember rust`
- **THEN** the agent saves nothing and says there is nothing to remember

#### Scenario: Dry run saves nothing
- **WHEN** the agent runs with `--dry-run` and the user asks `remember rust`
- **THEN** no note file is written

### Requirement: Recalling notes
The agent SHALL answer `recall <query>` by ranking the saved notes by how well their text matches
the query and showing the best matches with a snippet and their source, using only the standard
library and only the local notes. `recall` with no query SHALL list every saved note. Recall SHALL
run no program and propose no command.

#### Scenario: Find a saved note
- **WHEN** a note about `rust` has been saved and the user asks `recall rust`
- **THEN** the agent shows that note's title, source and a matching snippet, and runs nothing

#### Scenario: List notes
- **WHEN** notes exist and the user asks `recall` with no query
- **THEN** the agent lists each note's title and date

#### Scenario: Nothing saved yet
- **WHEN** no notes exist and the user asks `recall rust`
- **THEN** the agent says there are no notes yet and runs nothing
