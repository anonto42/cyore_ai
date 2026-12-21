# Spec Delta

## ADDED Requirements

### Requirement: Declared scope for recon
`scope add <target>` SHALL declare an allowed target: a host name, a domain (covering its
subdomains), an IPv4 address, or an IPv4 CIDR range. `scope` SHALL list the scope, `scope remove
<n>` SHALL remove one, and `scope clear` SHALL empty it. Scope SHALL be saved to the scope file and
SHALL work for the session without being written in a dry run.

#### Scenario: Declaring and listing
- **WHEN** the user types "scope add example.com" then "scope"
- **THEN** example.com is listed as an allowed target

### Requirement: Recon is confined to the scope
While the scope is non-empty, `scan`/`portscan`/`netscan`, `whois` and `shodan` SHALL refuse a
target outside the scope, before the command is shown, and SHALL NOT run it. An empty scope SHALL
gate nothing. The gate SHALL only restrict: it SHALL NOT let a command skip the private-address
rule, the safety check or the confirmation. Reading a web page and web/Wikipedia search SHALL NOT
be gated.

#### Scenario: Out of scope is refused
- **WHEN** the scope is "example.com" and the user asks "whois other.com"
- **THEN** the command is refused as outside the scope and does not run

#### Scenario: In scope is allowed
- **WHEN** the scope is "example.com" and the user asks "whois sub.example.com"
- **THEN** the command is proposed as usual

#### Scenario: No scope gates nothing
- **WHEN** the scope is empty and the user asks "whois example.com"
- **THEN** the command is proposed as usual
