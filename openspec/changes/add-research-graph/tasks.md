# Tasks

- [x] 1. `NoteStore::related` (rank other notes by shared meaningful words, above a threshold,
      stopwords dropped); recall lists a note's related topics; tests
- [x] 2. `agent/src/graph.rs`: build a self-contained, offline, interactive HTML of the notebook
      (nodes, edges, drag/zoom/pan, click-to-read); JSON-encode note text, `</script>`-safe; tests
- [x] 3. `GraphTool` (`graph [file]`) → `Decision::WriteFile`; agent writes it (numbered if it
      exists, never overwrite, nothing in --dry-run); reserve `graph` in `shortcuts.rs`; tests
- [x] 4. Docs (README, agent/README.md, CHANGELOG), `make check`, `openspec validate add-research-graph --strict`
