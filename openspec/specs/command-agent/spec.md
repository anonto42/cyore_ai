# command-agent Specification

## Purpose
The `cyore` agent: it reads plain-English requests, lets the trained model propose terminal commands, enforces the project safety rules in code, and runs a command only after showing it and getting explicit confirmation. This is the Stage 3 milestone of the learning plan.

## Requirements

### Requirement: Confirmation before every execution
The agent SHALL print the exact command and ask `Run this? (y/n)` before running it, and SHALL run it only if the answer is `y` or `yes` (case-insensitive, surrounding spaces ignored). Any other answer, including an empty line or end of input, SHALL skip the command.

#### Scenario: Confirmed
- **WHEN** the model proposes `ls -la Pictures` and the user answers `y`
- **THEN** the command runs and its output is shown

#### Scenario: Declined
- **WHEN** the user answers `n`, anything other than `y`/`yes`, or input ends
- **THEN** the command is not run and the agent says it was skipped

#### Scenario: Dry run
- **WHEN** the agent runs with `--dry-run`
- **THEN** commands are shown and checked but never run, and no confirmation is asked

### Requirement: Allowlist
The agent SHALL run only commands whose program is on its allowlist, and every command template in the dataset catalog SHALL use an allowlisted program.

#### Scenario: Program not allowed
- **WHEN** a proposed command's program is not on the allowlist
- **THEN** the agent refuses it, says why, and does not ask for confirmation

### Requirement: Blocklist and argument safety
Whatever the model's confidence, the agent SHALL refuse a command that matches the safety blocklist: the programs `rm`, `mkfs` (and `mkfs.*`), `dd`, `shutdown`, `reboot`, `halt`, `poweroff`, `sudo`, `su`; any argument containing `/dev/sd`; a fork bomb `:(){`; `chmod -R 777 /`; or `rm -rf /`. It SHALL also refuse a command whose slot value starts with `-`, because such a value would be read as an option (for example `find -delete …`).

#### Scenario: Option injection through a slot
- **WHEN** the request supplies a slot value such as `-delete`
- **THEN** the command is refused before confirmation, with a reason naming the value

#### Scenario: Blocklisted pattern
- **WHEN** a proposed command contains `/dev/sda` as an argument
- **THEN** the command is refused before confirmation

### Requirement: No shell
The agent SHALL execute a command by passing its program and arguments directly to the operating system, never through a shell. It SHALL expand a leading `~` or `~/` in an argument to the user's home directory, and SHALL pass every other character literally.

#### Scenario: Glob passed literally
- **WHEN** the confirmed command is `find . -name *.txt`
- **THEN** the program `find` receives the argument `*.txt` unchanged

### Requirement: Uncertain and unsupported requests
The agent SHALL NOT propose a command when the model's confidence is below the threshold (default 0.7), when the intent is `unknown`, or when a required slot is missing. Instead it SHALL explain why and, when unsure, show the top guesses and ask the user to rephrase.

#### Scenario: Low confidence
- **WHEN** the model's confidence for a request is 0.4
- **THEN** no command is shown or run, and the agent asks the user to rephrase, listing its top guesses

### Requirement: Timeouts and graceful failure
Every executed command SHALL have a timeout (default 10 seconds) after which the process is killed and the agent reports the timeout. A missing program, a non-zero exit status, or output that is not valid UTF-8 SHALL produce a message, not a crash. Output shown SHALL be capped (default 200 lines), with a note saying how much was cut.

#### Scenario: Timeout
- **WHEN** a confirmed command is still running when the timeout expires
- **THEN** it is killed and the agent reports that it timed out, then continues

#### Scenario: Failure
- **WHEN** a confirmed command exits with a non-zero status
- **THEN** the agent shows its error output and exit status and continues with the next request

### Requirement: Multi-step requests
A request SHALL be split into steps at `;` and at the word `then` (an `and` or a comma right before it is dropped). Each step is decided and confirmed on its own, in order. If a step's command fails or times out, the remaining steps SHALL be skipped with a message. A declined step SHALL NOT stop the steps after it.

#### Scenario: Two steps
- **WHEN** the request is `show disk space and then list the files`
- **THEN** the agent proposes and confirms `df -h`, then proposes and confirms `ls -la`

### Requirement: Memory and built-in tools
The agent SHALL remember the last 20 commands it was asked to run, with their outcomes (ran with exit status, timed out, failed to start, declined). Built-in tools SHALL be recognised before the model is consulted: `help` lists the tools; `history` shows remembered commands; `again` proposes the most recent command again, which still needs confirmation; `quit` or `exit` ends interactive mode.

#### Scenario: Again
- **WHEN** the user types `again` after a command ran
- **THEN** the same command is shown and must be confirmed again before it runs

### Requirement: Modes and robustness
Run with no request, the agent SHALL loop: show a prompt, handle each line, and end on `quit`, `exit`, or end of input. Run with a request as arguments, it SHALL handle that request once and exit. A missing model SHALL produce a message naming `make intent-train` and a non-zero exit status. No input SHALL make the agent panic.

#### Scenario: One-shot
- **WHEN** `cyore show my files` runs and the user answers `y`
- **THEN** `ls -la` runs, its output is shown, and the program exits with status 0

### Requirement: Footprint
The release `cyore` binary SHALL be at most 30 MB, and an interactive session that loads the model and handles a request SHALL use less than 100 MB of RAM at peak.

#### Scenario: Measure
- **WHEN** the release binary is built and a one-shot dry run is measured
- **THEN** the file size is ≤ 30 MB and the peak resident memory is < 100 MB

### Requirement: Web tool
The agent SHALL provide a built-in web tool that claims a step starting with `web ` (any case)
or `search the web for `, and SHALL NOT claim a step that merely starts with `search`.
`web open <url>` SHALL propose reading that page with Lightpanda; `web <words>` and
`search the web for <words>` SHALL propose searching English Wikipedia for the words. The
command SHALL be shown and SHALL run only after the user answers `y`.

#### Scenario: Search the web
- **WHEN** the user types `web rust programming language` in dry-run mode
- **THEN** the agent shows `lightpanda fetch` with the fixed flags and the URL `https://en.wikipedia.org/wiki/Special:Search?search=rust+programming+language`, and runs nothing

#### Scenario: Read a page
- **WHEN** the user types `web open https://lightpanda.io/` and answers `y`
- **THEN** the agent runs `lightpanda fetch` with the fixed flags and that URL, and shows the page as Markdown

#### Scenario: Local search requests stay with the model
- **WHEN** the user types `search src for TODO`
- **THEN** the web tool does not claim it, and the model handles it as before

### Requirement: Web command form
The web tool SHALL build a `lightpanda fetch` command from one fixed safe flag set, which
includes `--obey-robots` and `--block-private-networks`, with the URL as the last argument. In a
search URL, every character of the words other than an ASCII letter or digit SHALL be
percent-encoded, and a space SHALL be written as `+`.

#### Scenario: Special characters in the words
- **WHEN** the user types `web cats & dogs -rm`
- **THEN** the proposed URL contains `cats+%26+dogs+%2Drm` and the command passes the safety check

### Requirement: Web usage hint
When a web step has no words, or `web open` has no URL, the web tool SHALL print how to use it
and SHALL propose no command.

#### Scenario: Usage hint
- **WHEN** the user types `web` or `web open`
- **THEN** the agent prints how to use the web tool and proposes no command

### Requirement: Lightpanda argument rule
The allowlist SHALL include `lightpanda`. The safety check SHALL accept a `lightpanda` command
only when its arguments are exactly the fixed safe flag set followed by one URL starting with
`http://` or `https://`, and SHALL refuse any other `lightpanda` command before confirmation,
with a reason. The generic shell-syntax and option-injection checks SHALL still apply.

#### Scenario: Extra flag refused
- **WHEN** a proposed command is the web tool's command with `--cookie-jar out.json` added
- **THEN** it is refused before confirmation

#### Scenario: Safe flag missing
- **WHEN** a proposed `lightpanda fetch` command lacks `--obey-robots`
- **THEN** it is refused before confirmation

#### Scenario: Other subcommand refused
- **WHEN** a proposed command is `lightpanda serve`
- **THEN** it is refused before confirmation

#### Scenario: Other scheme refused
- **WHEN** the user types `web open file:///etc/passwd`
- **THEN** no command runs, and the agent says why

#### Scenario: Shell syntax in a URL
- **WHEN** the user types `web open https://example.com/?a=1&b=2`
- **THEN** the command is refused for its shell syntax `&`, before confirmation

#### Scenario: Repeat keeps the rule
- **WHEN** the user types `again` after a web command
- **THEN** the same `lightpanda` command is proposed, checked by the same rule, and needs `y`

### Requirement: Web command timeout
A `lightpanda` command SHALL be given at least 30 seconds before it is killed, or the configured
timeout if that is larger. Every other command keeps the configured timeout.

#### Scenario: Default timeout
- **WHEN** a confirmed `lightpanda` command runs with the default `--timeout` of 10 seconds
- **THEN** it is given 30 seconds before it is killed

#### Scenario: Larger configured timeout
- **WHEN** a confirmed `lightpanda` command runs with `--timeout 60`
- **THEN** it is given 60 seconds

### Requirement: No-output note
When a confirmed command exits with status 0 and prints nothing, the agent SHALL report that it
finished with no output.

#### Scenario: Page refused by robots.txt
- **WHEN** a confirmed web command exits with status 0 and prints nothing
- **THEN** the agent reports that it finished with no output

### Requirement: Lightpanda install hint
When a `lightpanda` command cannot start, the agent SHALL report that, add where to install
Lightpanda, and continue without crashing.

#### Scenario: Lightpanda not installed
- **WHEN** a confirmed web command runs and `lightpanda` is not on `PATH`
- **THEN** the agent reports that it could not start and how to install Lightpanda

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
