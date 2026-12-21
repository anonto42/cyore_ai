# Scope gate: only investigate targets you declared

## Why

ARTEX will not explore assets outside a declared scope. Cyore's recon tools already refuse the
public internet for scans (private addresses only), but nothing stops `whois` or `shodan` on a
target that is not part of the engagement. A scope gate lets the operator declare the targets this
session may investigate; the active-recon tools then refuse anything outside it. It is opt-in: with
no scope declared, nothing changes. Once a scope is set, a target outside it is refused before the
command runs — a brake, never a way to reach more.

## What Changes

- `scope add <target>` declares an allowed target: a host name, a domain (which also covers its
  subdomains), an IPv4 address, or an IPv4 CIDR range. `scope` lists them, `scope remove <n>`
  removes one, `scope clear` empties it.
- While the scope is non-empty, the active-recon tools refuse a target outside it, before the
  command is shown: `scan`/`portscan`/`netscan` (the address or range), `whois` (the domain or IP),
  and `shodan` (the IP). The refusal names the target and says how to add it.
- Out of scope deliberately: reading a web page (`web open <url>`), Wikipedia and web search are
  research, not target probing, so the scope does not gate them (it would block looking things up).
- The gate only restricts: it never lets a command skip the private-address rule, the safety check
  or the `y`. An empty scope gates nothing.
- Rules saved in `~/.config/cyore/scope.txt` (`--scope FILE`), not written in a dry run.
- `help scope` explains it.

## Impact

- New `agent/src/scope.rs` (store, two tools, matching incl. CIDR); wired in `agent/src/agent.rs`
  (store, tools, the gate in `act`), `agent/src/main.rs` (`--scope`), `agent/src/help.rs`,
  `agent/src/lib.rs`.
- No model, dataset or dependency change.
