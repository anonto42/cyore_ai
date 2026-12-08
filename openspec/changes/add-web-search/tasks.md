# Tasks

- [x] 1. `websearch.rs` (new): `Config` from `CYORE_SEARCH_URL`/`CYORE_SEARCH_KEY`/
      `CYORE_SEARCH_HEADER` (`None` when unset); build the real URL + optional header from the
      template and an encoded query; `masked_url`/`host` with the key masked; unit tests for
      building and masking
- [x] 2. `websearch.rs`: tolerant JSON result parsing — a generic walk for the array with the most
      objects carrying a title-like and an http link field (plus a snippet-like field), returning
      `Vec<SearchResult>`; unit tests with SerpAPI, SearXNG, Brave and Google-style fixtures
- [x] 3. `websearch.rs`: `fetch(query, config, timeout)` via `curl` (URL as one arg, `-H` when a
      header is configured, `--max-time`, generic UA), returning the body or an error (key masked);
      result and report formatters; a best-effort `file://` fetch+parse test
- [x] 4. `tools.rs`: `Decision::WebSearch { query, report, size }` and `web_backend_decision`; the
      web/research dispatch (WebTool, ReportTool, research_report) chooses the API when `Config` is
      set and the user did not name Wikipedia, else Wikipedia
- [x] 5. `agent.rs`: handle `WebSearch` — show `● Search("<query>") · via <host>`, confirm `y`
      (skip in `--dry-run`), fetch, then show the top results or a report; failures shown, not fatal;
      the last output is set so `save`/`remember` work
- [x] 6. `help.rs` + `/status`: say whether web search is on and where it points, and that the query
      and key go to that provider; `help web` documents the env setup
- [x] 7. Docs (agent/README.md, README, CHANGELOG), `make check`,
      `openspec validate add-web-search --strict`
