# Spec Delta

## ADDED Requirements

### Requirement: Narrowed lines wrap at words
When the full-screen view becomes narrower than a line already in the conversation, the line
SHALL be re-wrapped at word boundaries, each continuation row starting under the line's text
(its leading spaces and any leading list marker); only a word longer than the row MAY be cut.

#### Scenario: The window gets narrower
- **WHEN** a help line wrapped for 100 columns is shown in a 90-column window
- **THEN** no word is split between two rows, and the rest of the line starts under its indent

### Requirement: Learning requests in the user's own words
A sentence that asks to learn, use or be taught a security tool Cyore describes, and does not ask
to scan, SHALL get that tool's description. A sentence with "learn" or "teach" that names exactly
one installed program Cyore has not learned (and that is not an ordinary catalog word) SHALL start
the same flow as `learn <program>`.

#### Scenario: Learning nmap in a long sentence
- **WHEN** the user types "i want to use nmap so learn everything about the nmap tools"
- **THEN** Cyore describes nmap and says it does not run it, as for `learn nmap`

#### Scenario: Learning an installed program
- **WHEN** tmux is installed and the user types "i want to learn tmux"
- **THEN** Cyore starts learning tmux (research, then its manual, each shown and confirmed)

### Requirement: What a program is for
"what (things) can i/we/you do with X" (also "what think …") and "what is X used for" SHALL be
read as a question about X: when X is installed and not learned, Cyore offers to learn it; when
the model does not know X, it is researched.

#### Scenario: A program that is not installed
- **WHEN** tmux is not installed and the user types "what think we can do with tmux"
- **THEN** Cyore researches "tmux" instead of refusing

### Requirement: Scan requests in the user's own words
A sentence with "scan" or "nmap" and a network word SHALL be a scan of this machine's network (or
of the range it gives); one with "nmap" or "port"/"ports" and a word for this machine SHALL be a
port scan of localhost; "nmap <address>" SHALL be a port scan of that address. Words such as
"with nmap" after `scan network` or `scan ports <address>` SHALL be ignored. When nmap is named,
the reason SHALL say Cyore uses its own scanner. Target rules and confirmation are unchanged.

#### Scenario: nmap on the current range
- **WHEN** the user types "scan my current system with nmap on my current ip range"
- **THEN** `netscan <this machine's /24>` is proposed, with a reason saying Cyore's own scanner is
  used instead of nmap, and it runs only after `y`
