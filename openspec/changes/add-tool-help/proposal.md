# Proposal

## Why

The owner asked how scan, shodan, web and the other tools work, which tool to use for what, and
for them to handle edge cases well, on a screen that fits any terminal width. A sweep of edge
cases found real gaps:
- "scan port X", "scan localhost", typed `portscan`/`netscan` went to the model. There was no
  way to choose ports, and "scan my network" became `ip addr`.
- `whois example.co.uk` showed IANA's record for `.uk`, because IANA names no `.uk` server.
  Links (`https://…`), `www.` names and IP addresses were refused.
- `web open example.com` needed `https://`, and URLs with `&` were refused.
- Shodan showed raw JSON, and "no information" came out as a failure (exit 22). Web pages
  showed raw Markdown with link targets and citation marks.
- `help` was one long list with no detail, and long lines broke the layout.

## What Changes

- **Help topics** (`help.rs`): `help <topic>` for tools, requests, commands, scan, shodan, web,
  whois, map, dork, shortcuts, history, brains and safety. Each topic covers what it does, how it
  works, which program does the work, examples, limits, and what to do if it fails. Questions
  such as "how do I scan ports?" or "what can I do with shodan?" open the topic. A test proves no
  dataset sentence (phrasings, dev) is taken from the model.
- **Overview:** `help` shows the counts, one line per area with examples, every tool, and the topics.
- **Responsive screen:** text is word-wrapped to the terminal width, measured before every request,
  keeping list indentation. Output wraps inside the `⎿` column. A long command wraps, and its
  reason moves to its own line. Piped output is never wrapped.
- **Scan:** `scan port(s)`, `port scan`, `portscan`, `scan <address>`, `scan <range>`,
  `netscan`. Port lists (`22,80,8000-8100`, `addr:22`) of at most 1,024 ports
  (`safety::parse_ports`). `scan network` / "scan my network" find this machine's /24 without
  sending anything (UDP route lookup). `nmap …` explains the built-in scanner instead.
- **Whois:** falls back to the `whois:` line and a small table (`.uk` → `whois.nic.uk`). Takes
  IPv4 addresses, and reduces links, ports and `www.` to the domain. Drops `#` banners and the
  terms of use after ">>>".
- **Web:** `web open example.com` means `https://example.com`. `&` is allowed inside the fetched
  URL only (no shell ever sees it).
- **Readable answers** (`webtext.rs`): Markdown becomes plain text (links → text, tables →
  `name: value`, no citation marks). Shodan JSON becomes a summary, and "no information" is a
  result. Lightpanda HTTP errors become a sentence. Only what is shown changes, never what runs.

### Invariants
- Nothing runs without `y`. `safety::check` stays the choke point (new rules: `portscan` port
  list, whois IPv4, `&` only in a lightpanda URL). No public scan targets.

## Capabilities

### Modified Capabilities
- `command-agent`: help topics, responsive screen, scan/whois/web forms, readable web answers.

## Impact
- New `agent/src/help.rs`, `agent/src/webtext.rs`. Changed `tools.rs`, `agent.rs`, `ui.rs`,
  `safety.rs`, `builtin/{mod,portscan,whois}.rs`, `main.rs`. Direct dependency `serde_json`
  (already built for `dataset`). Docs.
