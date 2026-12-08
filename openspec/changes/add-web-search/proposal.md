# Whole-internet web search (optional search API)

## Why

`web <words>` and research only search Wikipedia, because the web tool reads pages with Lightpanda
under `--obey-robots`, and every general search engine closes its results to bots: DuckDuckGo
(`html.`/`lite.`) and SearXNG instances return bot CAPTCHAs/verification walls, and Mojeek,
Marginalia and even the SerpAPI/Google API endpoints `Disallow` their search path in `robots.txt`.
So a robots-obeying headless browser cannot reach any of them. The owner wants Cyore to search the
whole internet, not only Wikipedia, when asked to "search the web" or "research" something.

## What Changes

- **Search works by default, with no setup — DuckDuckGo built in.** Out of the box a web search or
  research request queries DuckDuckGo's Instant Answer API (keyless, reached with `curl`), so
  searching just works on a fresh install; it answers well-known (encyclopedic) topics. For
  whole-internet results the user sets `CYORE_SEARCH_URL` (a template containing `{query}`, and
  optionally `{key}`) to a search API they have a key for; search then queries that instead.
  `CYORE_SEARCH_KEY` fills `{key}`; an optional `CYORE_SEARCH_HEADER` (e.g. `X-Subscription-Token:
  {key}`) carries a header key. The design is provider-agnostic: SerpAPI, a self-hosted SearXNG with
  `format=json`, Brave, etc. all fit by their own template. Nothing is hard-coded to one paid vendor
  and no key ships in the binary.
- **Fetched directly, not through Lightpanda.** A search API is called with `curl` (as
  `cyore upgrade` already does for GitHub), because `robots.txt` forbids *crawlers* from these
  endpoints while an authorized client holding the user's key is expected to call them. The request
  goes only to the one host in `CYORE_SEARCH_URL`; the query is URL-encoded (one argument, no shell
  syntax); the key is sent but never shown or saved.
- **Human-in-the-loop kept.** A search is shown as `● Search("<query>") · via <host>` and needs `y`
  before any network call, exactly like every command. `--dry-run` shows it and fetches nothing. The
  key is masked in everything shown and in history.
- **Results and reports.** The API's JSON is parsed tolerantly (a generic walk for the array of
  result objects with a title and a link, plus a snippet) so it works across providers; the
  DuckDuckGo Instant Answer shape (whose abstract is not in an array) is parsed on its own. A search
  shows the top results (title, link, snippet); a research/report request builds a report from them
  (`webtext`), with the source host named.
- **Free, no-paid-engine routes documented.** `help web` lists the free options: DuckDuckGo's
  Instant Answer API (no key, no setup, but encyclopedic topics only), a self-hosted SearXNG
  (`format=json`), and Marginalia (free non-commercial key). They work with the same env config.
- **DuckDuckGo is the default; Wikipedia stays available by name.** With no `CYORE_SEARCH_URL`,
  search uses the built-in DuckDuckGo default. `/status` and `help web` say where web search points.
  `web wikipedia <words>` still searches Wikipedia via Lightpanda, and `web open <url>` still reads a
  page via Lightpanda.

### Non-goals

- No key in the binary. The built-in default (DuckDuckGo) is keyless and is contacted only after the
  user confirms each search with `y`; no other provider is contacted unless the user sets the env.
- No new crate: `curl` is reused (already assumed by the installer and `upgrade`); JSON is parsed
  with `serde_json`, already a dependency.
- No scraping of engines that forbid bots, and no CAPTCHA solving — the whole reason for an API.
- No change to the safety choke point for model-proposed commands; the search fetch is an agent-run
  action (like `save`/the research graph), not an allowlisted shell command.

## Impact

- Affected specs: `command-agent` (ADDED: optional web search backend).
- Affected code: new `agent/src/websearch.rs` (env config, `curl` fetch, tolerant JSON result
  parsing, key masking, result/report formatting); `agent/src/tools.rs` (a `Decision::WebSearch` and
  the web/research dispatch choosing API vs Wikipedia); `agent/src/agent.rs` (handle `WebSearch`:
  show, confirm, fetch, show results or report); `agent/src/help.rs` and `/status` text. Docs:
  `agent/README.md`, README, CHANGELOG.
- Privacy: when enabled, the user's search words and their key go to the configured provider; this is
  stated in `help web`, `/status` and the docs, and happens only after the user sets the env and
  answers `y`.
- Tests: result parsing across provider shapes (SerpAPI, SearXNG, Brave, Google-style), URL/header
  building and key masking, and an end-to-end fetch against a local HTTP server serving fixture JSON.
  Existing Wikipedia-path tests are unchanged (no env set).
