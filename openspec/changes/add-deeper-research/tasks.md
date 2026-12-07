# Tasks

- [x] 1. `webtext`: "Read more" — extract the article's most-referenced internal Wikipedia topics
      (link text, deduped, subject and namespace pages excluded), add them as a section; drop
      navigation/reference sections ("See also", "References", "External links", …) from the section
      list; tests
- [x] 2. `notes`: `session` field on a note (rendered/parsed in the file); current-session state on
      `NoteStore` with `start_session`/`end_session`/`current_session`/`session_notes`/`sessions`;
      `remember` tags the note with the current session; tests
- [x] 3. `SessionTool` (`session`, `session start <name>`, `session end`) → shows/starts/ends the
      session; reserve `session`/`sessions` in `shortcuts.rs`; register the tool; tests
- [x] 4. `graph`: embed each note's session and colour nodes by session (one hue per session), show
      the session in the panel; tests
- [x] 5. Docs (README, agent/README.md, CHANGELOG), `make check`,
      `openspec validate add-deeper-research --strict`
