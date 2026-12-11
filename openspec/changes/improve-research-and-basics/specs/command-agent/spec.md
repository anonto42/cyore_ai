# Spec Delta

## ADDED Requirements

### Requirement: Web search answers
A DuckDuckGo Instant Answer response SHALL be read only as one (abstract, answer, definition,
official site, results, related topics). When it has no answer, the default backend SHALL read
DuckDuckGo's plain results page for web results. Links to DuckDuckGo itself SHALL be dropped, and
an empty search SHALL say there were no results.

#### Scenario: Instant answer has nothing
- **WHEN** the Instant Answer API returns no abstract, results or topics
- **THEN** no developer credit or other `meta` link is shown as a result

### Requirement: Clean search topics
A search or research topic SHALL drop misspelled search verbs, leading `about`/`on`/`this`, a
trailing `tool`/`program`/`command`, politeness, and a clause addressed to Cyore.

#### Scenario: Long research sentence
- **WHEN** the user says `research the tmux tool that you have to use the tmux all the commands`
- **THEN** Cyore researches `tmux`

### Requirement: Reading a page
A request with a web address and a reading or research word, or the address alone, SHALL read
that page with the web tool and make a report of it, shown and confirmed, instead of searching
for the address. After a search, `open N` or `read the Nth result` SHALL do the same for result N.

#### Scenario: Research a website
- **WHEN** the user says `research about this 'https://sohidul.site/'`
- **THEN** Cyore proposes reading `https://sohidul.site/` with the web tool, as a report

### Requirement: Notes after research
`make a note about X after a web search`, `research X and make a note` and `search X and
remember it` SHALL run the research, then save it as the note X. `make a note about X` alone
SHALL save the last answer as note X, or research X first when there is no answer yet.

#### Scenario: Note after search
- **WHEN** the user says `make a note about tmux after web search`
- **THEN** Cyore researches tmux and then saves the result as the note "tmux"

### Requirement: Folder structure and installed software
Requests for the folder structure SHALL propose the read-only built-in `folders` for the folder,
two levels deep. Requests about how many packages or programs are installed SHALL
propose the read-only built-in `packages`, and SHALL never be answered with Cyore's help.

#### Scenario: Installed packages
- **WHEN** the user says `how many tools currently downloaded on my system or the packages`
- **THEN** Cyore proposes `packages`, which counts packages per package manager and programs on PATH
