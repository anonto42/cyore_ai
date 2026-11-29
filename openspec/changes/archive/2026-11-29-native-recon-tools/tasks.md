# Tasks

## 1. Built-in programs (`agent/src/builtin/`)

- [x] 1.1 `ports.rs`: `COMMON`, 100 sorted unique `(port, service)` pairs; test
- [x] 1.2 `portscan.rs`: parallel TCP connect scan (≤ 32 threads, 1 s per attempt, deadline), open/closed/filtered, nmap-like output; tests against `127.0.0.1` listeners
- [x] 1.3 `netscan.rs`: range expansion (/24–/32, skip network/broadcast for /24–/30), parallel probe of `PROBE_PORTS` (≤ 64 threads, 0.5 s), up = connected or refused; tests
- [x] 1.4 `whois.rs`: RFC 3912 query (`domain\r\n`, read to close, 10 s, 64 KB), `refer:` parsing (referral must pass `is_domain`), two-step lookup; tests with a fake local server
- [x] 1.5 `mod.rs`: `run(program, args, deadline) -> Option<RunOutcome>`

## 2. Safety and runner

- [x] 2.1 `BUILTINS` and rules for `portscan` (address or `localhost`), `netscan` (address or CIDR), `whois` (domain); remove `nmap`, `SCAN_FLAGS`, `DISCOVER_FLAGS`; tests (incl. `nmap` now not allowlisted)
- [x] 2.2 `ProcessRunner::run` dispatches built-ins in-process, capped like process output; tests

## 3. Tools and agent

- [x] 3.1 `ScanTool` proposes `portscan`/`netscan`, `why` starts with `built in:`; `WhoisTool` marks built in; update tests
- [x] 3.2 `timeout_for`: `portscan`/`netscan` ≥ 120 s, `whois` ≥ 30 s; drop `nmap`/`whois` install hints; update tests

## 4. Docs and verification

- [x] 4.1 `agent/README.md`, README, `.agents/shared/rules/safety.md`, `SECURITY.md`, `docs/ARCHITECTURE.md`, `AGENTS.md`, CHANGELOG, `project-status.md`
- [x] 4.2 Manual, without nmap/whois installed: `scan ports localhost`, `scan network` on this machine's private /24, `whois example.com`; record times and the `dist` size change
- [x] 4.3 `make check` passes; `openspec validate native-recon-tools --strict` passes
