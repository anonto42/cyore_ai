# Spec Delta

## ADDED Requirements

### Requirement: Exploit search
The catalog SHALL include an intent that maps requests to find known exploits for a piece of
software or a CVE to a SearchSploit command over a local Exploit-DB copy.

#### Scenario: Software name
- **WHEN** the request is "find exploits for apache"
- **THEN** it is labelled `search_exploits` with command `searchsploit apache`
