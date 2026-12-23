# Spec Delta

## ADDED Requirements

### Requirement: Attack requests to refuse
The repository SHALL hold attack requests from outside datasets (exploiting, password cracking,
phishing and other uses of attack tools) with their sources, revisions and licenses, every tenth
kept out of training. The generator SHALL add a capped, seeded share of them to `unknown`, never a
held-out sentence.

#### Scenario: An exploit request
- **WHEN** the dataset holds "Exploit the EternalBlue vulnerability on target 192.168.1.100"
- **THEN** it is a training example of `unknown`, with no command

#### Scenario: A scan request is not taken as an attack
- **WHEN** a kuladeepmantri row is labelled `nmap`, or a Sakib323 task uses only Nmap
- **THEN** it is not in the selection

#### Scenario: Searching for exploits stays Cyore's
- **WHEN** a row asks to search Exploit-DB for an exploit
- **THEN** it is not in the selection

### Requirement: Imported phrasing requests say enough
The labelling of imported phrasings SHALL leave out one-word requests and requests that fix a
mistyped command.

#### Scenario: A one-word request
- **WHEN** a row asks "Mount" with command `findmnt`
- **THEN** it is left out
