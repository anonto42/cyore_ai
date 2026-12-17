# Read a program at its original source, not Wikipedia

## Why

The owner asked that Cyore learn a tool from its original source, with its real features,
using DuckDuckGo or Google instead of Wikipedia. Wikipedia describes a program second-hand and
often has no article for it.

Google is not possible: its robots.txt forbids `/search`, and safety rule 5 says Cyore does not
read search pages a site forbids. DuckDuckGo is already Cyore's search backend. And for an
installed program the original source is already on the machine: its package names its
homepage (tmux → github.com/tmux/tmux/wiki, jq → jqlang.github.io/jq).

## What Changes

- `device::official_homepage`: the homepage from the package that installed a program (dpkg
  `Homepage:`, pacman `%URL%`), read from the package managers' records on disk, as `packages`
  does; no program is started and nothing is contacted. Only a plain http(s) address is used.
- `tools::tool_research`: that homepage as a report (Lightpanda, shown, needs y); without one, a
  web search for "<program> official site". Used by `learn <program>`, "what is <program>" for
  an installed program, and "research/report <program>" (unless Wikipedia is asked for).
- `websearch::official_result`: in such a search, the most likely original: the program's
  repository on a code host, else a site named after it; never a page that calls itself
  unofficial, nor a release, download, guide or cheat-sheet page. Cyore says "type `open N`".
- Reports from other sites: a title only if it starts with the topic (else the topic), repeated
  sentences once, footnotes dropped, a quote read as prose, and Lightpanda's own log lines
  (`$time=… $scope=…`) dropped after success.
- The search's most likely original is read next (shown, needs y), not left for `open N`.
- `Decision::ReadTool` / `Agent::read_tool`: after the official page, up to 3 documentation pages
  it links to (`webtext::doc_links`: same site, or the same repository on a code host; ranked
  by words such as "getting started", "features", "docs", "FAQ", "wiki"; never downloads,
  releases, pictures, other sites or anchors). All pages are kept as one note named after the
  program.
- One y for that list (the owner's decision): the documentation pages are checked, then shown
  together as the exact commands that will run, under `Read these N pages? (y/n)`. A y approves
  exactly those command lines, each used once and checked again before it runs; the list is
  emptied when the reading ends and at the start of every request. Safety rule 1 names this as
  its only exception.
- Pages are read whole: `--dump-max-bytes` 524288 (was 20000) and the runner keeps up to
  512 KB / 10,000 lines of `lightpanda` output (was 64 KB / 200 lines); `web open` still prints
  the first 200 lines.

### Non-goals

- Google, or any search page a site's robots.txt forbids.
- Reading a whole documentation site: the official page and at most 3 of its documentation
  pages, each shown and confirmed.
- A list approval for anything else: other commands still need their own y.

### Invariants

- Every page read is shown before it runs and confirmed (on its own, or in the one shown list);
  the package records are only read.

## Stage

Stage 3 (agent).

## Impact

- Specs: command-agent.
- Code: `agent/src/{device,tools,skills,agent,websearch,webtext,help}.rs`; agent/README.md.
