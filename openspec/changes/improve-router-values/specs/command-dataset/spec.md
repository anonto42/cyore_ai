# Spec Delta

## ADDED Requirements

### Requirement: Words and pings counted
The catalog SHALL have a command that counts a file's words (`wc -w {file}`), and SHALL send the
number of pings a request asks for (`ping -c {count} {host}`, 4 when none is given).

#### Scenario: Words
- **WHEN** the user asks "count the words in notes.txt"
- **THEN** `wc -w notes.txt` is proposed

#### Scenario: Pings
- **WHEN** the user asks "ping example.com 3 times"
- **THEN** `ping -c 3 example.com` is proposed

### Requirement: Routers judged on the data they learned from
A trained router SHALL record a fingerprint of its training data, and the scenario run SHALL
stop when the router was trained on other data than the current catalog makes.

#### Scenario: A stale router
- **WHEN** the catalog changed after the router was trained and `make scenarios` runs
- **THEN** it stops and says to retrain the router
