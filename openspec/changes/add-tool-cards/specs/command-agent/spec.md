## ADDED Requirements

### Requirement: Tool cards
The agent SHALL keep what it read about a learned tool, and SHALL answer questions about the tool
and its options from that text without running anything. A card SHALL NOT allow any command.

#### Scenario: An option Cyore never runs
- **WHEN** ripgrep is learned and the user asks "what does ripgrep -g do"
- **THEN** its manual's description is shown and nothing runs

### Requirement: Package names
The agent SHALL read the name of an installed package as its program where a request names a tool.

#### Scenario: ripgrep
- **WHEN** the user asks "what is ripgrep" and the package installs `rg`
- **THEN** the agent offers to learn `rg`

### Requirement: A learned search program is used for fast and regex searches
The agent SHALL propose a learned program that searches files when a request asks for a fast or
regular-expression search, and SHALL ask for confirmation as for every command.

#### Scenario: Not named
- **WHEN** `rg` is learned and the user says "do a fast search with regex for T.DO in src"
- **THEN** `rg T.DO src` is proposed
