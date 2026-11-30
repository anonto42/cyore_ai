# Proposal

## Why

The owner asked for Shodan and Hunter.io style tools. Shodan's full API needs an account and
key, but Shodan also runs **InternetDB** (`https://internetdb.shodan.io/<ip>`): a free, keyless
lookup of what Shodan's own scans already know about a public IP (open ports, hostnames,
software, known vulnerabilities). It is passive: Cyore asks Shodan, and never contacts the
address itself. Its robots.txt imposes no limits and Lightpanda can fetch it with Cyore's fixed
safe flags, so no new program or safety rule is needed.

Hunter.io is not added: its purpose is finding people's e-mail addresses at a company, which is
personal data, and it needs an API key. That conflicts with the project's privacy rules
(`.agents/shared/rules/safety.md`, rule 6); it stays out unless a separate proposal with a
privacy review says otherwise.

## What Changes

- `shodan <public IPv4 address>` proposes `lightpanda fetch <WEB_FLAGS>
  https://internetdb.shodan.io/<ip>`, checked by the existing `lightpanda` rule, shown, and run
  only after `y`.
- Private, loopback, link-local, multicast, broadcast, documentation and unspecified addresses are
  refused with a reason (InternetDB knows nothing about them; use `scan ports` for your own
  network); host names are refused with a hint to look the address up first (`dns <host>`).
- Docs; `shodan` joins the reserved prefixes for shortcuts.

### Non-goals
- No Shodan API key or paid endpoints; no Hunter.io; no scanning of the address.

### Invariants
- Stage 3. Nothing runs without `y`; `safety::check` stays the single choke point.

## Capabilities
### New Capabilities
None.
### Modified Capabilities
- `command-agent`: passive Shodan InternetDB lookup.

## Impact
- `agent/src/tools.rs` (`ShodanTool`), `agent.rs` (order), `shortcuts.rs` (reserved prefix), docs.
