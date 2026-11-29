# Design

There is no new math in this change (no model, loss or gradient changes); it is agent plumbing.

## Context

The agent loop is perceive → decide → act → observe. Tools decide; only the agent checks, shows,
confirms and runs (`agent/src/tools.rs` header). Built-in tools claim exact words before the
model; the model claims everything else. `safety::check` turns a command string into a
`CheckedCommand`, the only type the runner accepts.

## Decisions

### 1. Prefix trigger, not a model intent

`WebTool` claims a step when it starts with `web ` (case-insensitive) or `search the web for `.
A bare `search …` is **not** claimed: the catalog already has `search {dir} for {text}` and
`search this folder for {pattern} files` (intents `search_text` / `find_by_name`), and stealing
those would break working requests. The tool sits after `quit` and before the model in the tool
order.

- `web open <url>` → page reader.
- `web <words>` and `search the web for <words>` → Wikipedia search.
- `web` alone, or `web open` with no URL → `Say` a one-line usage hint, no command.

Why not a model intent: free-text queries are hard for the slot tagger, and the model is still
below its accuracy target. A prefix is predictable and costs nothing.

### 2. The commands

Search (words percent-encoded, space → `+`):

```
lightpanda fetch --obey-robots --block-private-networks --fail-on-http-error --wait-ms 20000 --dump markdown --strip-mode clutter --strip-mode ui --strip-mode shell --dump-max-bytes 20000 https://en.wikipedia.org/wiki/Special:Search?search=rust+programming+language
```

Open: the same flags with the user's URL as the last argument.

- `--obey-robots`: respects each site's `robots.txt` (owner's choice; Brave and Bing search pages
  are refused by it, Wikipedia `Special:Search` passes).
- `--block-private-networks`: no LAN, localhost or cloud-metadata addresses, so a page or a
  redirect cannot reach into the user's own network.
- `--fail-on-http-error`: a 404 becomes exit status 22, so the agent reports a failure.
- `--wait-ms 20000`: added during implementation (decision 8). The default 5 s is shorter than
  Lightpanda's 8 s connect timeout, so on a network with broken IPv6 the page was often empty.
- `--strip-mode clutter|ui|shell`: removes navigation, images and other page chrome. Measured on
  Brave and Wikipedia pages, this turns a page full of menus into readable text.
- `--dump-max-bytes 20000`: keeps output readable; the runner's 200-line cap still applies.
- `--wait-until load` (Lightpanda's default) is kept: `domcontentloaded` returned an empty page
  on JavaScript-rendered results in testing.

The exact strip flags may be tuned during implementation if the output reads badly; the
safety rule's fixed flag list is changed with them, in one place.

### 3. URL encoding (search)

Every byte of the query that is not `A–Z a–z 0–9` is written as `%XX`, and a space as `+`. So
the URL contains no whitespace (it stays one argument after `split_whitespace`), no shell
metacharacter (`& | ; < > $ \``), and never starts with `-`. Hand-written, a few lines, no crate.
Unit tests cover spaces, `&`, `;`, non-ASCII (UTF-8 bytes), and a leading `-`.

### 4. Page URLs (open)

`web open <url>` accepts one token starting with `http://` or `https://`. It is passed as the
`url` slot, so the existing option-injection check also applies. A URL containing a shell
metacharacter (most often `&` in a query string) is refused by the existing generic check, with
the existing message. This is a known limit of v1, kept on purpose: loosening the metacharacter
rule for one program is a bigger safety change than this feature needs.

### 5. Safety: an argument rule for `lightpanda`

`lightpanda` goes on the allowlist, and `check` gains one step after the allowlist: if the
program is `lightpanda`, the arguments must be exactly `WEB_FLAGS` (a `pub const` in
`safety.rs`, used by `WebTool` to build its commands) followed by exactly one URL that starts
with `http://` or `https://`. Otherwise: `Refusal("lightpanda may only fetch one http(s) page
with Cyore's fixed safe flags")`. This blocks `serve`, `mcp`, `--cookie-jar` (writes a file),
`--inject-script` (runs code), `--dump pdf`, `file://` URLs, and dropped `--obey-robots` /
`--block-private-networks`, whether the command came from the tool, `again`, or a confused model.

Owning the flag list in `safety.rs` and having the tool import it means the tool and the rule
cannot drift apart; a test builds commands with `WebTool` and checks they pass.

### 6. Timeout

The agent picks the timeout from the checked program in one place, `fn timeout_for(program)`
in `act`: `lightpanda` gets `max(settings.timeout, 30 s)`, everything else `settings.timeout`.
So `--timeout 60` still wins and normal commands keep 10 s.

Rejected: a `min_timeout` field on `Proposal`. `again` replays a stored command and its slots,
not the proposal, so a repeated web command would silently fall back to 10 s. Deciding by program
covers the tool, `again` and any future source of the command alike.

### 7. Observe

- Exit 0 with empty stdout and stderr → `[done: no output]` instead of `[done]`. Useful for every
  command, and it explains a page refused by `robots.txt` (Lightpanda exits 0 and prints nothing).
- `FailedToStart` for `lightpanda` → append "install it from https://lightpanda.io/ to use web
  requests".

### 8. Found during implementation: empty pages on broken IPv6

Lightpanda 1.0.3 sometimes exited 0 with empty output (`--json`: `http_status: 0`,
`error: null`; 4 of 10 runs against lightpanda.io, each taking 5, 10 or 15 s). Cause: this
machine has no working IPv6 (`curl -6` fails, `curl -4` answers in 0.4 s), lightpanda.io has an
IPv6 address, and Lightpanda's default `--wait-ms` (5 s) is shorter than its
`--http-connect-timeout` (8 s), so it stopped waiting before falling back to IPv4. Lightpanda
has no IPv4-only flag. With `--wait-ms 20000`, 12 of 12 runs returned the page (slow ones in
5.4 s). For the rare empty page that remains (a site that really does not answer),
`[done: no output]` for `lightpanda` adds a retry hint.

## Risks

- **Wikipedia changes `robots.txt` or its search redirect.** Then search prints nothing and says
  `[done: no output]`; the page reader still works. Low risk, easy to switch hosts.
- **Prompt injection is not a risk here**: page text is only printed for the user, never fed back
  into the model or used to build a command.
- **Privacy**: search words leave the machine. Mitigated by showing the full command (with the
  URL) and requiring `y`; documented in README, `agent/README.md` and `SECURITY.md`.
- **Lightpanda flags change between versions** (written against 1.0.3). An unknown flag makes
  Lightpanda exit non-zero, which the agent reports; no crash.

## Footprint

No new crate; `cyore`'s size should change by a few KB. Lightpanda is a separate, optional
program (~ tens of MB) the user installs only if they want web requests.
