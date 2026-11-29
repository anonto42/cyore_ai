# Design

No new math; agent plumbing and input validation.

## 1. Tools and claims

One tool per prefix, all before `WebTool` and the model in `Agent::new`:
`ScanTool` (`scan ports …`, `scan network …`), `WhoisTool` (`whois …`), `MapTool` (`map …`),
`DorkTool` (`dork …`). No DNS tool: `dns <host>` already maps to `getent hosts` via the model. Prefix matching reuses `after_prefix` from the web tool (word boundary,
any case). A missing argument prints a usage line.

Clashes with the model: the catalog has "scan {dir} for {text}" (search_text), so only the
two-word prefixes `scan ports` / `scan network` are claimed; "dns {host}" is a catalog
phrasing, hence no DNS tool. "map", "dork" and "whois" start no catalog phrasing (`whois` is
close to the `whoami` intent but a different word). A test runs every catalog phrasing
through the claim rules to prove none is claimed by a new tool.

## 2. Target validation (in `safety.rs`, used by both tools and the check)

`fn is_private_target(s) -> bool`, standard library only:

- `localhost` → yes.
- Parse with `std::net::Ipv4Addr`, optionally `/<prefix>`:
  - address must satisfy `is_loopback()` or `is_private()` (both in std);
  - a CIDR prefix must be 24–32 (at most 256 addresses, keeps scans short); the whole range is
    private if its first address is, since every private block is at least /16 and aligned.
- Anything else (public IPv4, IPv6, host names) → no. Host names are refused because their
  address can change between the check and the scan (DNS rebinding); the user can type the
  private address.

`fn is_domain(s) -> bool`: 1–253 characters, labels of `[A-Za-z0-9-]` (1–63, not starting or
ending with `-`), at least one dot. This also blocks a leading `-` (option injection).

## 3. Argument rules

Generalise the `lightpanda` rule into a `match program` in `check`:

| Program | Accepted arguments |
|---|---|
| `lightpanda` | `WEB_FLAGS` + one http(s) URL (unchanged) |
| `nmap` | `SCAN_FLAGS` + one private target, or `-sn` + one private CIDR |
| `whois` | one domain |

Flag lists are `pub const` in `safety.rs` and the tools build commands from them (as with
`WEB_FLAGS`), so tools and rules cannot drift.

`SCAN_FLAGS = ["-sT", "--top-ports", "100", "-T3", "--host-timeout", "60s"]`:
- `-sT`: TCP connect scan, works without root (no raw packets).
- `--top-ports 100`: the 100 most common ports, fast.
- `-T3`: nmap's normal timing; no aggressive timing.
- `--host-timeout 60s`: one slow host cannot hold the scan.

## 4. Link tools

`MapTool` and `DorkTool` return `Decision::Say` with the link (words percent-encoded with
`encode_query`), plus one line saying it was not opened. No command, no network, nothing to
confirm. The dork tool passes operators through as typed, encoded (`site:example.com
filetype:pdf` → `site%3Aexample%2Ecom+filetype%3Apdf`).

## 5. Timeout and reminder

`timeout_for`: `nmap` → `max(--timeout, 120 s)`. `ScanTool` puts "only scan networks you own
or may test" in the proposal's `why`, so it appears on the line shown before `Run this?`.
Install hints for `nmap` and `whois` reuse the `lightpanda` hint mechanism (a small table of
program → hint).

## Risks

- **Private does not mean yours** (office or café Wi-Fi). Mitigated by the reminder and the
  confirmation; documented. Refusing all scans would remove the feature.
- **nmap output can be long**: capped by the runner (200 lines), and `--top-ports 100` keeps
  it short.
- **whois servers rate-limit**; one lookup per confirmed request is far below any limit.
