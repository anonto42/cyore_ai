# Spec Delta

## ADDED Requirements

### Requirement: Built-in network programs
The agent SHALL implement `portscan`, `netscan` and `whois` itself, without any external
program. A checked built-in SHALL run only after `y`, inside the agent, with the same timeout
and output caps as a process, and its result SHALL be reported like a process's (output, then
done or failed). The shown line SHALL say the command is built in.

#### Scenario: No external program needed
- **WHEN** `nmap` and `whois` are not installed and the user confirms `scan ports localhost`
- **THEN** the scan runs and prints the open ports it found on `127.0.0.1`

#### Scenario: Port states
- **WHEN** `portscan` scans a port with a listener and a port without one on `127.0.0.1`
- **THEN** the first is reported open and the second closed

#### Scenario: Whois referral
- **WHEN** the user confirms `whois example.com`
- **THEN** the agent asks `whois.iana.org` on port 43, follows its `refer:` server if that is a plain domain name, and prints that server's answer

## MODIFIED Requirements

### Requirement: Scan tool
The agent SHALL provide a scan tool that claims steps starting with `scan ports` or
`scan network`, and SHALL NOT claim other steps starting with `scan`. `scan ports <target>`
SHALL propose the built-in `portscan <target>` (a TCP connect scan of 100 common ports), and
`scan network <cidr>` SHALL propose the built-in `netscan <cidr>`. The shown command SHALL
carry a reminder to scan only networks the user owns or may test, and SHALL run only after `y`.

#### Scenario: Scan the local machine
- **WHEN** the user types `scan ports localhost` in dry-run mode
- **THEN** the agent shows `portscan localhost`, marked built in, with the reminder, and runs nothing

#### Scenario: Local text search is not a scan
- **WHEN** the user types `scan src for TODO`
- **THEN** the scan tool does not claim it, and the model handles it

#### Scenario: Discover hosts on the home network
- **WHEN** the user types `scan network 192.168.1.0/24` and answers `y`
- **THEN** the agent runs the built-in `netscan 192.168.1.0/24` and lists the addresses that answered

### Requirement: Private scan targets only
The safety check SHALL accept `portscan` only with one target that is `localhost` or a loopback
or private IPv4 address, and `netscan` only with one such address or CIDR range with a prefix
from 24 to 32 (`127.0.0.0/8`, `10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16`). It SHALL
refuse public addresses, IPv6, host names, extra arguments, and `nmap`, before confirmation.

#### Scenario: Public address refused
- **WHEN** the user types `scan ports 8.8.8.8`
- **THEN** no command runs, and the agent says only loopback and private addresses may be scanned

#### Scenario: Host name refused
- **WHEN** the user types `scan ports example.com`
- **THEN** no command runs, and the agent says to use a private address instead

#### Scenario: Range too large
- **WHEN** the user types `scan network 10.0.0.0/8`
- **THEN** no command runs, and the agent says the prefix must be 24 to 32

#### Scenario: Extra argument refused
- **WHEN** a proposed command is `portscan 192.168.1.10 192.168.1.11`
- **THEN** it is refused before confirmation

#### Scenario: Extra nmap flag refused
- **WHEN** a proposed command is `nmap -sT -O 192.168.1.10` (for example from `again` with an old history entry)
- **THEN** it is refused before confirmation, because `nmap` is no longer on the allowlist

### Requirement: Whois lookup
The agent SHALL provide `whois <domain>`, proposing the built-in `whois <domain>`. The safety
check SHALL accept `whois` only with exactly one argument that is a plain DNS name.

#### Scenario: Whois lookup
- **WHEN** the user types `whois example.com` and answers `y`
- **THEN** the agent runs the built-in whois lookup for `example.com`

#### Scenario: Not a domain
- **WHEN** the user types `whois -h evil.example` or `whois not_a_domain`
- **THEN** no command runs, and the agent says the argument is not a domain name

### Requirement: Scan timeout and install hints
A `portscan` or `netscan` SHALL be given at least 120 seconds and a `whois` lookup at least 30
seconds, or the configured timeout if larger; a built-in that reaches its time limit SHALL stop
and report what it found. When an optional external program such as `lightpanda` cannot start,
the agent SHALL say how to install it and continue.

#### Scenario: Scan timeout
- **WHEN** a confirmed `portscan` runs with the default `--timeout` of 10 seconds
- **THEN** it is given 120 seconds

#### Scenario: nmap not installed
- **WHEN** a confirmed scan runs and `nmap` is not on `PATH`
- **THEN** the scan runs anyway, because it is built in, and no install hint is shown

#### Scenario: Unreachable whois server
- **WHEN** a confirmed `whois` lookup cannot reach its server
- **THEN** the agent reports the failure with a message and continues
