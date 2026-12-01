# Proposal

## Why

Only `web <words>` and `search the web for <words>` reached the web tool. "search rust on the
web", "search the internet for rust" and "search online for rust" became `grep -rn rust .`, and
"look up rust online" became `ping -c 4 rust`.

## What Changes

- `natural_web_query` (tools.rs): a step that starts with a search verb (search, look up, find,
  google, lookup) and mentions a web place (web, internet, online, wikipedia, google) is a web
  search; the verb, the place and the little words around them are removed and the rest is the
  query, spelled as typed. `google <words>` needs no other place word.
- Without a web word nothing changes: "search src for TODO" stays a local search. The existing
  test over every dataset phrasing and dev sentence proves no request is taken from the model.

## Capabilities

### Modified Capabilities
- `command-agent`: plain-English web search.

## Impact
- `agent/src/tools.rs`, `agent/src/help.rs`, docs.
