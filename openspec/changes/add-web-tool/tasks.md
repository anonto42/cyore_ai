# Tasks

## 1. Safety rule

- [x] 1.1 Add `lightpanda` to `ALLOWLIST` and a `pub const WEB_FLAGS: &[&str]` with the fixed flag set (design decision 2) in `agent/src/safety.rs`
- [x] 1.2 Add the `lightpanda` argument rule to `check` (exact flags + one `http(s)://` URL), with a clear refusal reason
- [x] 1.3 Tests: the tool's commands pass; extra flag (`--cookie-jar`), missing `--obey-robots`, `serve`/`mcp`, two URLs, `file://` and a URL with `&` are refused

## 2. Web tool

- [x] 2.1 Add a hand-written `encode_query` (percent-encode all but ASCII letters/digits, space → `+`) with tests for spaces, `&`, `;`, a leading `-`, and non-ASCII text
- [x] 2.2 Add `WebTool` to `agent/src/tools.rs`: claims `web …` and `search the web for …` (not bare `search`), builds search and open commands from `WEB_FLAGS`, prints a usage hint when the words or URL are missing
- [x] 2.3 Tests: claim rules (including `search src for TODO` not claimed), the exact search command for `web rust programming language`, `web open <url>`, usage hints, `file://` rejected
- [x] 2.4 Register `WebTool` after `quit` and before the model in `Agent::new`, so it appears in `help`

## 3. Agent behaviour

- [x] 3.1 `timeout_for(program)` in `act`: `lightpanda` gets `max(settings.timeout, 30 s)`; test with the fake runner that records the timeout it was given, including via `again`
- [x] 3.2 `[done: no output]` when a command exits 0 and prints nothing; test
- [x] 3.3 Install hint when `lightpanda` fails to start; test
- [x] 3.4 Agent test: `web …` in dry-run shows the command and runs nothing; with `y` the fake runner receives the `lightpanda` command

## 4. Docs and verification

- [x] 4.1 Update `agent/README.md` and README (web tool, Lightpanda as optional, privacy note), `.agents/shared/rules/safety.md` and `SECURITY.md` (network rule: only through Lightpanda with `--obey-robots` and `--block-private-networks`, after `y`), `docs/ARCHITECTURE.md`
- [x] 4.2 Manual check with Lightpanda installed: `cyore web rust programming language` and `cyore web open https://lightpanda.io/` show readable text; record the time per request and the `cyore` size change in `project-status.md`
- [x] 4.3 `make check` passes (fmt, clippy `-D warnings`, tests, release build), also with `lightpanda` not on `PATH`
- [x] 4.4 `openspec validate add-web-tool --strict` passes
