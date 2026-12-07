# Proposal

## Why

The notebook (`remember`/`recall`) already keeps what Cyore finds, but you read it one note at a
time. The owner wants to *see* their research as a graph — topics as nodes, linked by what they
have in common — "like reactflow.dev, to see the researches more easily".

Cyore is a tiny offline terminal binary, so it cannot host a React/ReactFlow web app without a web
server and bundled JavaScript, which would break the single-small-binary goal. The resource-friendly
answer is to **generate** the view: `graph` writes one self-contained HTML file (nodes, edges and
the note text embedded, with a few hundred bytes of hand-written vanilla JS for drag, zoom and
click) that you open in any browser, online or off. The binary stays tiny; the richness lives in
the generated file, which needs nothing installed and no network.

Stage: Stage 3 (the agent).

## What Changes

- **Note links** (`notes.rs`): `NoteStore::related` ranks other notes by how much their text
  overlaps a note's (reusing the keyword scoring already there), so notes that share a subject are
  connected. `recall <topic>` lists a note's related topics under it.
- **`graph [file]`**: write a self-contained, offline, interactive HTML of the notebook — one node
  per note (title, date, source), an edge between notes that are related above a threshold, drag to
  move, scroll to zoom, drag the background to pan, and click a node to read its text in a side
  panel. Default file `cyore-research.html` in the current folder; a name that already exists gets a
  number, so nothing is overwritten. Nothing is written in `--dry-run`. With no notes it says so.
- `graph` is reserved so a shortcut cannot shadow it (`shortcuts.rs`), and it is listed in help.

### Non-goals
- No web server, no React, no bundler, no CDN, no network: the HTML is one file with inline CSS and
  JS, so it works offline.
- No editing in the browser: the graph is a read-only view of the notebook (you still edit with
  `remember`/`forget` in Cyore).
- Research sessions, multi-source reports and report-quality work are a separate change
  (`add-deeper-research`).

### Invariants
- Standard library only; no new crate; the binary footprint is unchanged.
- The HTML embeds only the user's own notes; it loads nothing over the network when opened.
- Note text is embedded as data (HTML-escaped and JSON-encoded), never executed as a command;
  nothing is written in `--dry-run`, and an existing file is never overwritten.

## Capabilities

### Modified Capabilities
- `command-agent`: note links and the `graph` HTML export.

## Impact
- `agent/src/notes.rs` (`related`, recall suggestions), new `agent/src/graph.rs` (HTML), `lib.rs`,
  `agent/src/agent.rs` (the `graph` tool), `agent/src/shortcuts.rs` (reserved word). README,
  agent/README.md, CHANGELOG.
