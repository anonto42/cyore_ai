# Spec Delta

## ADDED Requirements

### Requirement: Related notes
The agent SHALL rank the saved notes by how much their text overlaps a given note's, so notes that
share a subject are connected, and `recall <topic>` SHALL list a found note's most related topics.

#### Scenario: Recall lists related topics
- **WHEN** notes about `rust`, `cargo` and `cooking` exist and the user asks `recall rust`
- **THEN** the agent shows the `rust` note and lists `cargo` (which shares its subject) as related,
  and not `cooking`

### Requirement: Research graph export
The agent SHALL write the notebook as one self-contained HTML file when the user asks `graph`: one
node per note, an edge between related notes, and the note text embedded so clicking a node shows
it. The file SHALL need no web server and load nothing over the network. An existing file SHALL
never be overwritten (a number is added), nothing SHALL be written in `--dry-run`, and note text
SHALL be embedded as data, never executed.

#### Scenario: Write the graph
- **WHEN** notes exist and the user asks `graph`
- **THEN** the agent writes a self-contained HTML file and says which file, and the file opens in a
  browser with no network

#### Scenario: Nothing to graph
- **WHEN** no notes exist and the user asks `graph`
- **THEN** the agent writes nothing and says the notebook is empty

#### Scenario: Never overwrite
- **WHEN** the target file already exists
- **THEN** the agent writes to a new, numbered name instead of overwriting it
