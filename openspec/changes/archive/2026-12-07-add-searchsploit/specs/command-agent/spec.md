# Spec Delta

## ADDED Requirements

### Requirement: SearchSploit searches only
The safety check SHALL accept `searchsploit` only with its search and output flags and refuse the
flags that open, copy, download or update an exploit (`-x`, `-m`, `-p`, `-u`).

#### Scenario: Examine refused
- **WHEN** the command is `searchsploit -x 50123`
- **THEN** it is refused before the user is asked

### Requirement: CVE terms use the indexed field
When a SearchSploit search term is a CVE identifier, the agent SHALL run it as
`searchsploit --cve <id>` rather than a plain search.

#### Scenario: CVE rewrite
- **WHEN** the request is "find exploits for CVE-2021-44228"
- **THEN** the proposed command is `searchsploit --cve CVE-2021-44228`
