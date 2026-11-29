# Proposal

## Why

The owner wants Cyore to grow OSINT and reconnaissance tools, pointing at OpenStreetMap,
DorkSearch, OSINT Framework, Hunter.io, Shodan and Nmap (2026-11-29). These differ from every
tool so far: they look at *other* machines, domains and places, not the local PC. So this change
starts with the parts that can be done safely and within each service's rules, and adds the
safety rules that every later recon tool must follow.

A survey (2026-11-29) shaped the scope:

- **Nmap** is a local program, but scanning hosts you do not own can be illegal. Cyore cannot
  check ownership, so v1 only scans loopback and private (RFC 1918) addresses: your own
  machine and home or lab network.
- **DNS and whois** records are public and meant to be looked up. DNS is already covered:
  `dns example.com` → `getent hosts example.com` through the model's `dns_lookup` intent, so
  no new tool. `whois` is added (optional program, not installed here).
- **OpenStreetMap**: Nominatim answers Lightpanda with "Access denied", and Photon's
  robots.txt disallows everything. So Cyore *prints an OpenStreetMap link* for the user's own
  browser and fetches nothing.
- **DorkSearch** only builds Google queries with operators (`site:`, `filetype:`, …), and
  Google forbids bots. Cyore builds the same query and *prints the link*; it fetches nothing.
- **Hunter.io and Shodan** need an account and API key, and Hunter returns personal data
  (people's e-mail addresses). They are left for a later change with key handling and a
  privacy review.
- **OSINT Framework** is a directory of links, not a tool; not needed in Cyore.

## What Changes

New built-in tools, each claimed by an explicit prefix (so the model never sees them) and each
proposing a command that is checked, shown and confirmed as usual:

| You type | Proposed command | Notes |
|---|---|---|
| `scan ports <target>` | `nmap -sT --top-ports 100 -T3 --host-timeout 60s <target>` | target: `localhost`, a loopback or private IPv4 address |
| `scan network <cidr>` | `nmap -sn <cidr>` | host discovery; private ranges, prefix /24 to /32 |
| `whois <domain>` | `whois <domain>` | public registration record |

Only `scan ports` and `scan network` are claimed: a bare "scan …" stays with the model, which
already reads "scan src for TODO" as a local text search (fix-search-folder-phrasing).
| `map <place>` | *(none: prints a link)* | `https://www.openstreetmap.org/search?query=<place>` |
| `dork <query>` | *(none: prints a link)* | `https://www.google.com/search?q=<query>` |

- **Safety (`safety.rs`)**: `nmap` and `whois` join the allowlist, each with an argument
  rule like `lightpanda`'s: fixed flags, and one target that must pass a validator. `nmap`
  targets must be `localhost`, `127.0.0.0/8`, `10.0.0.0/8`, `172.16.0.0/12` or
  `192.168.0.0/16` (single address or CIDR /24–/32); public addresses and host names are
  refused. Domains for `whois` must be plain DNS names (letters, digits, `-`, `.`, not
  starting with `-`).
- **A reminder in the confirmation line** for scans: "only scan networks you own or may test".
- Scans get a longer timeout (120 s) by program, like web commands.
- Docs: `agent/README.md`, README, `safety.md` (recon rules), `SECURITY.md`,
  `docs/ARCHITECTURE.md`, `project-status.md`.

### Non-goals

- No scans of public IP addresses or host names, no other nmap scan types (SYN, UDP, OS or
  version detection, scripts), and no root. A later change may add an explicit, per-target
  "I am authorised" flow if the owner wants it.
- No Shodan or Hunter.io (API keys, personal data): a later change.
- No fetching of map or Google pages, and no scraping of any service whose robots.txt or
  usage policy forbids it.
- No model or dataset change.
- No bundling of `nmap` or `whois`: optional programs, like `lightpanda`.

### Invariants

- Learning-plan stage: Stage 3 (agent tools).
- Nothing runs without `y`; `safety::check` stays the single choke point; every new program
  has an argument rule, so neither the model nor `again` can widen what it does.
- No tool contacts a host the user could not legitimately reach: scans stay on loopback and
  private networks; lookups use public registries; link tools contact nothing.
- `make check` passes without `nmap`, `whois` or network access.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `command-agent`: scan, whois, map-link and dork-link tools, their argument rules, the
  scan timeout and reminder.

## Impact

- Changed: `agent/src/tools.rs` (new tools), `agent/src/safety.rs` (allowlist entries,
  argument rules, target validators), `agent/src/agent.rs` (tool order, scan timeout,
  install hints), docs.
- New dependencies: none in Rust. Optional at run time: `nmap`, `whois`.
- Active changes: `add-intent-model` (accuracy) does not overlap.
