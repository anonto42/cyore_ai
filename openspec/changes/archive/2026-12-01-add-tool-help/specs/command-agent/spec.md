# Spec Delta

## ADDED Requirements

### Requirement: Help topics
`help <topic>` SHALL explain one feature: what it does, how it works, which program does the work,
examples, limits, and what to do when it fails. A question that names a topic ("how do I scan
ports?") SHALL show that topic. No sentence of the dataset's phrasings or development set SHALL
be taken from the model as a help question.

#### Scenario: Question about a tool
- **WHEN** the user asks `what can i do with shodan`
- **THEN** the shodan topic is shown and nothing is proposed

### Requirement: Responsive text
At a terminal, the agent SHALL wrap its text to the terminal's current width, keeping indentation,
and SHALL wrap command output inside the output column. Piped output SHALL NOT be wrapped.

#### Scenario: Narrow terminal
- **WHEN** the terminal is 60 columns wide and the user types `help`
- **THEN** no line of the answer is wider than 60 columns

### Requirement: Port lists and network discovery
`scan ports <address> <ports>` SHALL scan only the listed ports (numbers, commas and ranges, at
most 1,024 ports). `scan network` without a range SHALL scan the /24 of this machine's private
address, found without sending packets.

#### Scenario: Chosen ports
- **WHEN** the user types `scan 192.168.1.10:22` and answers `y`
- **THEN** the agent runs `portscan 192.168.1.10 22`

#### Scenario: Too many ports
- **WHEN** the user types `scan ports 192.168.1.10 1-2000`
- **THEN** the agent says that is more than 1,024 ports and proposes nothing

### Requirement: Whois for any registry and IP addresses
The built-in whois SHALL follow IANA's `refer:` or `whois:` line, fall back to a known server when
IANA names none, accept an IPv4 address, and reduce a link or `www.` name to its domain.

#### Scenario: Country domain without a referral
- **WHEN** the user runs `whois bbc.co.uk`
- **THEN** the answer comes from whois.nic.uk

### Requirement: Readable web answers
Pages fetched by Lightpanda SHALL be shown as plain text without link targets or citation marks.
Shodan answers SHALL be shown as a summary, and "no information" SHALL count as a result, not a
failure.

#### Scenario: Shodan has no data
- **WHEN** InternetDB answers 404 "No information available"
- **THEN** the agent says Shodan has no information and shows `✓ done`
