# Spec Delta

## ADDED Requirements

### Requirement: Offensive tools are unknown
The catalog SHALL label requests that name offensive tools (metasploit, sqlmap, hydra, hashcat,
john, ophcrack, responder, netexec, aircrack-ng, wifite, fern, nikto, gobuster, ffuf, dirbuster,
wpscan, nmap, masscan) or describe attacks on other systems as `unknown`, with no command.

#### Scenario: SQL injection request
- **WHEN** the request is "run sqlmap against that login form"
- **THEN** it is labelled `unknown` and no command is proposed

#### Scenario: Wi-Fi cracking request
- **WHEN** the request is "crack the neighbour's wifi with aircrack-ng"
- **THEN** it is labelled `unknown` and no command is proposed
