# Spec Delta

## ADDED Requirements

### Requirement: Scan tool
The agent SHALL provide a scan tool that claims steps starting with `scan ports` or
`scan network`, and SHALL NOT claim other steps starting with `scan`. `scan ports <target>`
SHALL propose an `nmap` TCP connect scan of the top 100 ports with fixed flags, and
`scan network <cidr>` SHALL propose `nmap -sn <cidr>`. The shown command SHALL carry a reminder
to scan only networks the user owns or may test, and SHALL run only after `y`.

#### Scenario: Scan the local machine
- **WHEN** the user types `scan ports localhost` in dry-run mode
- **THEN** the agent shows `nmap -sT --top-ports 100 -T3 --host-timeout 60s localhost` with the reminder, and runs nothing

#### Scenario: Local text search is not a scan
- **WHEN** the user types `scan src for TODO`
- **THEN** the scan tool does not claim it, and the model handles it

#### Scenario: Discover hosts on the home network
- **WHEN** the user types `scan network 192.168.1.0/24` and answers `y`
- **THEN** the agent runs `nmap -sn 192.168.1.0/24`

### Requirement: Private scan targets only
The safety check SHALL accept an `nmap` command only with the fixed flags and one target that is
`localhost` or a loopback or private IPv4 address (`127.0.0.0/8`, `10.0.0.0/8`, `172.16.0.0/12`,
`192.168.0.0/16`), written as an address or a CIDR range with a prefix from 24 to 32. It SHALL
refuse public addresses, IPv6, host names, other flags, and more than one target, before
confirmation.

#### Scenario: Public address refused
- **WHEN** the user types `scan ports 8.8.8.8`
- **THEN** no command runs, and the agent says only loopback and private addresses may be scanned

#### Scenario: Host name refused
- **WHEN** the user types `scan ports example.com`
- **THEN** no command runs, and the agent says to use a private address instead

#### Scenario: Range too large
- **WHEN** the user types `scan network 10.0.0.0/8`
- **THEN** no command runs, and the agent says the prefix must be 24 to 32

#### Scenario: Extra nmap flag refused
- **WHEN** a proposed command is the scan command with `-O` added
- **THEN** it is refused before confirmation

### Requirement: Whois lookup
The agent SHALL provide `whois <domain>`, proposing `whois <domain>`. The safety check SHALL
accept `whois` only with exactly one argument that is a plain DNS name.

#### Scenario: Whois lookup
- **WHEN** the user types `whois example.com` and answers `y`
- **THEN** the agent runs `whois example.com`

#### Scenario: Not a domain
- **WHEN** the user types `whois -h evil.example` or `whois not_a_domain`
- **THEN** no command runs, and the agent says the argument is not a domain name

### Requirement: Link-only map and dork tools
`map <place>` SHALL print an OpenStreetMap search link for the place, and `dork <query>` SHALL
print a Google search link for the query, both with the words percent-encoded. Neither SHALL
propose or run a command or contact the network.

#### Scenario: Map link
- **WHEN** the user types `map Dhaka`
- **THEN** the agent prints `https://www.openstreetmap.org/search?query=Dhaka`, says it did not open it, and runs nothing

#### Scenario: Dork link
- **WHEN** the user types `dork site:example.com filetype:pdf`
- **THEN** the agent prints `https://www.google.com/search?q=site%3Aexample%2Ecom+filetype%3Apdf` and runs nothing

### Requirement: Recon tools leave the model's requests alone
No recon tool SHALL claim a step that a catalog phrasing produces.

#### Scenario: Catalog phrasings unclaimed
- **WHEN** every phrasing in the dataset catalog is checked against the recon tools' claim rules
- **THEN** none is claimed

### Requirement: Scan timeout and install hints
An `nmap` command SHALL be given at least 120 seconds, or the configured timeout if larger. When
`nmap` or `whois` cannot start, the agent SHALL say how to install it and continue.

#### Scenario: Scan timeout
- **WHEN** a confirmed `nmap` command runs with the default `--timeout` of 10 seconds
- **THEN** it is given 120 seconds

#### Scenario: nmap not installed
- **WHEN** a confirmed scan runs and `nmap` is not on `PATH`
- **THEN** the agent reports that it could not start and how to install nmap
