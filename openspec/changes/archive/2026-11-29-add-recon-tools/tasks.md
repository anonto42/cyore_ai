# Tasks

## 1. Safety

- [x] 1.1 `is_private_target` (localhost, loopback/private IPv4, CIDR /24–/32) and `is_domain` in `agent/src/safety.rs`, with tests: each private block, edges (`172.15.0.1` no, `172.31.255.255` yes), public, IPv6, host names, `/23`, garbage, leading `-`
- [x] 1.2 `SCAN_FLAGS`, allowlist `nmap` and `whois`, and turn the `lightpanda` rule into a per-program `match` with rules for all three
- [x] 1.3 Tests: tool commands pass; extra flags (`-O`, `--script`), two targets, public targets and non-domains are refused

## 2. Tools

- [x] 2.1 `ScanTool` (`scan ports <target>`, `scan network <cidr>`, reminder in `why`, friendly refusal for public targets and host names; bare `scan …` not claimed)
- [x] 2.2 `WhoisTool`
- [x] 2.3 `MapTool`, `DorkTool` (link only, `encode_query`)
- [x] 2.4 Register them before `WebTool`; test that no catalog phrasing is claimed by a new tool
- [x] 2.5 Unit tests for every scenario in the spec delta

## 3. Agent

- [x] 3.1 `timeout_for`: `nmap` ≥ 120 s; test
- [x] 3.2 Install hints table (`lightpanda`, `nmap`, `whois`); tests

## 4. Docs and verification

- [x] 4.1 `agent/README.md`, README, `.agents/shared/rules/safety.md` (recon rules), `SECURITY.md`, `docs/ARCHITECTURE.md`, `project-status.md`, CHANGELOG
- [x] 4.2 Manual: `cyore --dry-run` for each tool; `scan ports localhost` with `y` if nmap is installed (otherwise record the install hint); `scan src for TODO` still reaches the model
- [x] 4.3 `make check` passes; `openspec validate add-recon-tools --strict` passes
