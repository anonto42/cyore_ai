# Spec Delta

## ADDED Requirements

### Requirement: Shodan InternetDB lookup
The agent SHALL provide `shodan <address>`, proposing a Lightpanda fetch of
`https://internetdb.shodan.io/<address>` with the fixed safe web flags, only for a public IPv4
address, run only after `y`. It SHALL refuse private, loopback, link-local, multicast,
broadcast, documentation and unspecified addresses and host names, with a reason.

#### Scenario: Public address
- **WHEN** the user types `shodan 1.1.1.1` in dry-run mode
- **THEN** the agent shows `lightpanda fetch` with the fixed flags and `https://internetdb.shodan.io/1.1.1.1`, and runs nothing

#### Scenario: Private address refused
- **WHEN** the user types `shodan 192.168.1.10`
- **THEN** no command is proposed and the agent suggests `scan ports` for the user's own network

#### Scenario: Host name refused
- **WHEN** the user types `shodan example.com`
- **THEN** no command is proposed and the agent suggests looking up the address with `dns example.com`
