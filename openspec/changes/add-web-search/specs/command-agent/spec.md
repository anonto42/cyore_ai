# Spec Delta

## ADDED Requirements

### Requirement: Web search with a default and configurable backend
A web-search or research request SHALL query a search API with `curl` and show the top results, or a
report built from them. By default the backend SHALL be DuckDuckGo's keyless Instant Answer API, so
search works with no setup. When `CYORE_SEARCH_URL` is set, that API SHALL be used instead. Every
search SHALL be shown naming the destination host and SHALL require confirmation before any network
call; `web wikipedia <words>` SHALL still use Wikipedia.

#### Scenario: Search works by default with no setup
- **WHEN** `CYORE_SEARCH_URL` is not set and the user asks to search the web for something
- **THEN** Cyore shows a search naming `api.duckduckgo.com`, and after `y` fetches it and shows the
  top results (title, link, snippet); a research request builds a report from them; `--dry-run`
  fetches nothing; no host other than the backend is contacted

#### Scenario: Search the web with a backend configured
- **WHEN** `CYORE_SEARCH_URL` is set and the user asks to search the web for something
- **THEN** Cyore shows a search naming that host, and after `y` fetches that API and shows the top
  results or, for a research request, a report built from them

#### Scenario: Wikipedia is still reachable on request
- **WHEN** the user asks for `web wikipedia <words>`
- **THEN** Wikipedia is used (via Lightpanda) even when a search backend is configured

### Requirement: Search key handling and privacy
The search key SHALL come only from the environment (`CYORE_SEARCH_KEY`), never from the binary, and
SHALL be sent to the configured provider either in the URL or in a configured header. The key SHALL
be masked everywhere it would otherwise be shown or saved (the shown command, history, logs). `help
web` and `/status` SHALL state where web search points (the built-in DuckDuckGo default or the
configured host) and that the query and key go to that provider.

#### Scenario: The key is never shown
- **WHEN** a configured search runs
- **THEN** the destination host is shown but the key is masked in the shown search and in history

#### Scenario: Status reports the backend
- **WHEN** the user runs `/status` or `help web`
- **THEN** it says which host web search points to (the DuckDuckGo default or the configured host)
