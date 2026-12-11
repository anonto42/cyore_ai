# Research and everyday requests that work as typed

## Why

The owner tried research and everyday requests (2026-12-11) and most went wrong:

- `research about this 'https://sohidul.site/'` searched DuckDuckGo for the address instead of
  reading the page, and the "result" was `zt — https://duck.co/user/zt`: when DuckDuckGo's
  Instant Answer API has no answer, the generic JSON walk picked up the developer credits in its
  `meta` block.
- `web serch about the IELTS` searched for "serch about the IELTS" (the typo and filler sent as the
  query, so DuckDuckGo had no answer) and showed the same junk.
- `research the tmux tool that you have to use the tmux all the commands` searched the whole
  sentence; `learn about the tmux that you can operate the tmux` ran `uname -a`.
- `make a note about the tmux after web serch` was "not supported".
- `understand my current system folder structure like tree` proposed `lynis audit system`.
- `how many tools currently downloaded on my system or the packages` showed Cyore's own help,
  because "how many … tools" matches the help topic.

The tiny model cannot carry these on its own; they are common enough to be handled by rules in
front of it, like follow-ups and reports already are.

## What Changes

1. **Web search answers.** A DuckDuckGo Instant Answer response is read only as one (abstract,
   answer, definition, official site, results, related topics), never by the generic walk. When
   it has no answer, the default backend reads DuckDuckGo's plain results page (same confirmed
   search, no extra prompt) for real web results; links that point back at DuckDuckGo itself are
   dropped. A search with no results says so.
2. **Clean queries and topics.** A search or research topic drops its scaffolding: misspelled
   search verbs (`serch`, `reserch`, …), `about`/`on`/`regarding`, `this`, a trailing `tool`/
   `program`/`command`, politeness, and a clause addressed to Cyore (`… that you can operate it`).
3. **Pages.** A request with a web address and a reading or research word (`research`, `read`,
   `summarize`, `what is on`, `open`, `check`, or the address alone) reads that page with the web
   tool and makes a report of it (shown, needs `y`), instead of searching for the address.
4. **Search results.** After a search, `open 2`, `read the first result`, `open the 3rd link`
   read that result's page as a report.
5. **Notes.** `make a note about X after a web search`, `research X and make a note`, `search X
   and remember it` become two steps: the research, then `remember X`. `make a note about X` (or
   `note X`) alone saves the last answer as `remember X` does, and researches X first when there is
   no answer yet.
6. **Learning about something.** `learn about X` / `learn more about X` is research on X;
   `learn about X so you can use/operate it` is `learn X` (the learned-tool flow).
7. **Comparisons, sites, news.** `compare X and Y`, `X vs Y` research "X vs Y"; `search X on
   github` (and other well-known sites) searches with `site:`; `latest news about X` searches its
   news.
8. **Folder structure.** `show the folder structure`, `project tree`, `directory layout`,
   misspellings like `folderstacter`, optionally with a folder (or the whole system → `/`), propose
   a new read-only built-in, `folders [DIR]`: a tree two levels deep, hidden entries left out,
   build and dependency folders shown but not opened. (`tree` is not on the allowlist and is
   often missing on a small PC; `find` prints a flat list.)
9. **Installed software.** `how many packages/tools/programs are installed`, `what is installed
   on my system` run a new read-only built-in, `packages`: counts per package manager found
   (dpkg, pacman, apk, rpm database present, snap, flatpak, cargo, pipx) and the programs on
   `PATH`, from their files on disk (standard library only; nothing is changed or contacted). A
   question about the user's system is never taken as a question about Cyore's help.

## Safety

No new way to run anything: pages are read with the same `lightpanda` command (allowlisted flags,
one http(s) URL, shown, needs `y`); `folders` (at most one folder, names only, no link followed)
and `packages` (no argument) are built-ins that only read, checked by `check_reader`, and need
`y` like every command. The plain results page is fetched
by the same `curl` call as the API, to the same company's host, after the same confirmation.

## Impact

- agent: `websearch.rs` (DuckDuckGo parsing, plain results page), `tools.rs` (query and topic
  cleaning, page reading, result opening, comparisons, structure), `notes.rs` (note phrasing),
  `steps.rs` (note expansion), `help.rs` (system questions), `builtin/packages.rs` (new),
  `safety.rs` (`packages` built-in), `skills.rs` (`learn about X so you can use it`).
