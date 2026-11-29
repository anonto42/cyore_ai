# Proposal

## Why

`scan` and `whois` (add-recon-tools) need the external programs `nmap` and `whois`, which are
not installed on the owner's machine. The owner asked to merge them into the agent so no
`apt install` is needed (2026-11-29).

Bundling the real programs does not fit:

- **Size and portability**: `nmap` 7.95 is 4.5 MB plus `nmap-common` and nine shared libraries
  (libpcap, libssl, Lua, …). It would break the single small static binary (x86_64 and ARM64
  musl) that Stage 4 delivered.
- **Licence**: Nmap uses the Nmap Public Source License, which restricts redistributing it
  inside other software; Cyore is Apache-2.0.
- **Safety**: unpacking and running a hidden executable at run time is fragile and looks like
  malware.

Cyore only uses a small, simple part of each tool, and that part is easy to write with the Rust
standard library: a TCP connect scan is "try to connect to each port", and whois is a
plain-text protocol on TCP port 43. Writing them is also in the spirit of the project: learn
how a thing works by building it.

## What Changes

- **Built-in programs** (`agent/src/builtin/`): `portscan`, `netscan` and `whois`, run inside
  `cyore` instead of as processes. Standard library only (`std::net`, `std::thread`).
  - `portscan <target>`: TCP connect to Cyore's own list of 100 common ports, in parallel, 1 s
    per attempt; prints open ports with their usual service name ("22/tcp open ssh").
  - `netscan <range>`: for each address (at most 256), try a few common ports; a connection
    *or a refusal* means a device is there. Prints the addresses that answered.
  - `whois <domain>`: ask `whois.iana.org` (port 43) which server handles the domain's
    top-level domain (`refer:`), then ask that server; print its answer.
- **Same choke point**: the tools propose `portscan …`, `netscan …`, `whois …`; `safety::check`
  applies the same target and domain rules as before (moved from `nmap`/`whois` to the
  built-ins) and returns a `CheckedCommand`; the runner executes a checked built-in in-process,
  with the same timeout and output caps, and returns the same `RunOutcome`. Nothing runs
  without `y`. The shown line says `(built in)`.
- `nmap` is removed from the allowlist and its flag lists (`SCAN_FLAGS`, `DISCOVER_FLAGS`) are
  deleted; the name `whois` now always means the built-in. The install hints for `nmap` and
  `whois` go away.
- Docs: `agent/README.md`, README, `safety.md`, `SECURITY.md`, `docs/ARCHITECTURE.md`,
  `AGENTS.md`, CHANGELOG, `project-status.md`.

### Non-goals

- No service or version detection, OS detection, SYN/UDP scans, or raw sockets (no root).
- No ICMP ping in `netscan` (needs raw sockets); devices that refuse and drop every probed
  port are missed. Unprivileged `nmap -sn` has the same limit.
- No change to which targets may be scanned (loopback and private IPv4, at most 256
  addresses) or to the link-only `map`/`dork` tools.
- No new crates. No change to the model or dataset.

### Invariants

- Learning-plan stage: Stage 3 (agent tools), with Stage 4's footprint goal.
- `safety::check` stays the only way to get a `CheckedCommand`, and the runner only runs a
  `CheckedCommand`, built-in or not.
- Tests never touch the internet: the scanners are tested against listeners on `127.0.0.1`,
  and whois against a fake local whois server.
- `cyore` stays one static file; size grows by well under 100 KB.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `command-agent`: scan and whois run as built-in programs (no `nmap`/`whois` needed); the
  argument rules move to `portscan`, `netscan` and `whois`; scan timeout applies to the
  built-ins; the install-hint requirement no longer covers `nmap` and `whois`.

## Impact

- New: `agent/src/builtin/{mod.rs,portscan.rs,netscan.rs,whois.rs,ports.rs}`.
- Changed: `agent/src/safety.rs` (built-in list and rules, `nmap` removed), `agent/src/runner.rs`
  (in-process dispatch), `agent/src/tools.rs` (commands), `agent/src/agent.rs` (timeouts,
  hints), docs.
- Network use: `whois` contacts `whois.iana.org` and the registry it names, on port 43, after
  `y`. Scans contact only loopback and private addresses.
- Active changes: `add-intent-model` does not overlap.
