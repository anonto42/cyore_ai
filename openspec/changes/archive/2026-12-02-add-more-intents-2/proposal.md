# Proposal

## Why

More of what people ask at a terminal, with Cyore's own models only: network adapters, DNS
servers, the shell, the time zone, counting matches, finding folders by name.

## What Changes

- Six intents with read-only commands of allowlisted programs: `network_interfaces` (`ip link`),
  `dns_servers` (`cat /etc/resolv.conf`), `current_shell` (`printenv SHELL`), `timezone`
  (`date +%Z`), `count_matches` (`grep -c {text} {file}`), `find_dirs_by_name`
  (`find {dir=.} -type d -name {dirname}`) with a new `dirname` value pool (folder names).
- Held-out sentences written first; validation overlaps fixed (network interfaces stay with
  `ip_addresses`); `os_release` left out (would make an existing test label ambiguous).
- `explain` options for `ip link`, `grep -c`, `date +%Z`. Both brains retrained.

## Capabilities

### Modified Capabilities
- `command-dataset`: six intents, `dirname` pool.

## Impact
- `dataset/src/catalog.rs`, `agent/src/explain.rs`, retrained models, docs.
