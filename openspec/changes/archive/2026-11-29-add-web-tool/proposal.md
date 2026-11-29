# Proposal

## Why

Today `cyore` can only answer questions about the local machine (files, disk, processes, git,
network settings). The owner wants it to look things up on the web too. Lightpanda
(<https://lightpanda.io/>) is a small headless browser built for automation: `lightpanda fetch
--dump markdown <url>` loads a page, runs its JavaScript and prints it as Markdown in about five
seconds, with no Chrome install. That fits the minimal-footprint goal far better than a
Chromium-based tool.

A survey of search sources (2026-11-29) showed that general search engines do not welcome
this: DuckDuckGo and Mojeek answer bots with a captcha, and Brave and Bing list
`Disallow: /search` in `robots.txt`. Wikipedia's `Special:Search` is allowed by its
`robots.txt`, needs no API key, and jumps straight to the best-matching article. Ordinary pages
can be read whenever their own `robots.txt` allows it. The owner chose this compliant option:
**search Wikipedia, and read any page by URL**, both through Lightpanda with `--obey-robots`.

## What Changes

- A new built-in `WebTool` in `agent/src/tools.rs`, claimed by an explicit prefix so it never
  competes with the model:
  - `web <words>` or `search the web for <words>` → search Wikipedia for the words.
  - `web open <url>` → read that page.
  It *proposes* a fixed `lightpanda fetch …` command; the agent still checks, shows and asks
  `Run this? (y/n)` as for every other command.
- `lightpanda` joins the allowlist, with an **argument rule** in `safety.rs`: a `lightpanda`
  command is only accepted when its arguments are exactly the fixed flag set the tool writes
  (`fetch`, `--obey-robots`, `--block-private-networks`, `--fail-on-http-error`, the dump and
  strip flags) followed by one `http://` or `https://` URL. Anything else (`--cookie-jar`,
  `--inject-script`, `serve`, `mcp`, a second URL, `file://`) is refused, so neither the model
  nor `again` can turn Lightpanda into something that writes files or runs scripts.
- Web commands get a longer timeout: at least 30 seconds (or `--timeout`, if larger), because a
  page load takes 5–10 s and the default 10 s is too tight.
- A command that succeeds but prints nothing gets a note (`[done: no output]`), so a page refused
  by `robots.txt` (Lightpanda prints nothing) is not silent.
- If `lightpanda` is not installed, the existing "could not start" message gets an install hint.
- Docs: `agent/README.md`, README (tool list), `.agents/shared/rules/safety.md` (network rule),
  `SECURITY.md`, `docs/ARCHITECTURE.md`, `project-status.md`.

### Non-goals

- No general web search engine (Brave, Bing, Google, DuckDuckGo): their `robots.txt` or
  captchas forbid automated use. A self-hosted SearXNG or an official search API can be a later
  change.
- No new Rust dependency, no HTTP client in `cyore`, and no bundling of Lightpanda: it stays an
  optional external program like `git`.
- No model or dataset change: web requests are claimed by the prefix before the model sees them.
  Teaching the model a `web_search` intent with a free-text slot is a possible later change.
- No summarising or ranking of the page text: the page is shown as Lightpanda prints it, capped.
- No OSINT or network-reconnaissance tools (map lookup, search dorks, Shodan, Hunter.io, `nmap`).
  The owner wants these later. They need their own proposal and new safety rules, because they
  reach other people's machines and data instead of reading the local PC.
- No non-English Wikipedia (the host is fixed to `en.wikipedia.org` for search).

### Invariants

- Learning-plan stage: Stage 3 (agent tools). Adding a capability = one new `Tool`.
- Nothing runs without `y`: the web tool only proposes; `safety::check` stays the single choke
  point and the only way to build a `CheckedCommand`.
- Every Lightpanda call obeys `robots.txt` and blocks private networks (no LAN or localhost
  pages), and the safety layer refuses any Lightpanda command without those flags.
- `make check` passes without Lightpanda installed; tests never touch the network.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `command-agent`: a web tool (Wikipedia search and page reading through Lightpanda), the
  per-program argument rule for `lightpanda`, the longer timeout for web commands, and the
  empty-output note.

## Impact

- Changed: `agent/src/tools.rs` (`WebTool`, URL encoding), `agent/src/safety.rs` (allowlist
  entry, `lightpanda` argument rule), `agent/src/agent.rs` (tool order, web timeout, empty-output
  note, install hint), docs listed above.
- New dependencies: none in Rust. At run time, `lightpanda` must be on `PATH` for web requests
  only; every other request works without it.
- Privacy: a web request sends the search words or URL to Wikipedia or the named site. This is
  the first `cyore` feature that uses the internet, and it only happens after `y`.
- Active changes: `add-intent-model` (model accuracy) does not overlap; this change does not touch
  `intent/` or `dataset/`.
