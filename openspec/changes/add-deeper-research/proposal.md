# Deeper research — read-more trails and research sessions

## Why

The notebook (add-agent-memory) and the graph (add-research-graph) let Cyore keep and connect
what it finds. Two gaps remain for research to feel "whole":

1. A report is a dead end. It summarises one Wikipedia article and stops; nothing points the user
   at what to look at next, so following a subject across several pages is all manual. The report
   also lists navigation sections ("See also", "References", "External links") among the real ones,
   which is noise.
2. There is no way to group a line of research. Notes about one question and notes about an
   unrelated one sit in the same flat list, and the graph cannot tell them apart.

Cyore is a tiny offline binary with a frozen model and a strict human-in-the-loop (every fetch is
shown and needs `y`), so it cannot and should not crawl pages on its own. The honest way to make
research "deeper and multi-source" within that model is to turn each report into the **start of a
trail**: suggest the next topics to research, and let the user follow them (`research <topic>`),
grouping the findings under a named **session** so the graph draws them as one connected cluster.

## What Changes

- **Reports suggest the next topics to research ("Read more").** `make_report` collects the
  article's most-referenced internal Wikipedia topics and lists the top few, so one report leads to
  the next. Navigation/reference sections are dropped from the "In the article" list.
- **Research sessions.** `session start <name>` begins a session, `session end` ends it, and
  `session` shows the current one (with its findings) or lists all sessions when none is active.
  Notes remembered while a session is active are tagged with it, and the graph groups notes by
  session (one colour per session).
- No change to the model, the safety choke point, the one-fetch-at-a-time HITL flow, or the binary's
  dependencies. Everything added is standard-library string work and local note files.

## Impact

- Affected specs: `command-agent` (ADDED: read-more trails; research sessions).
- Affected code: `agent/src/webtext.rs` (read-more extraction, section filter), `agent/src/notes.rs`
  (`session` on a note, current-session state, `SessionTool`), `agent/src/graph.rs` (colour by
  session), `agent/src/agent.rs` (register `SessionTool`), `agent/src/shortcuts.rs` (reserve
  `session`/`sessions`).
