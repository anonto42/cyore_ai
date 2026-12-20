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
SHALL propose the built-in `portscan <target>` (a TCP connect scan of 100 common ports), and
`scan network <cidr>` SHALL propose the built-in `netscan <cidr>`. The shown command SHALL
carry a reminder to scan only networks the user owns or may test, and SHALL run only after `y`.

#### Scenario: Scan the local machine
- **WHEN** the user types `scan ports localhost` in dry-run mode
- **THEN** the agent shows `portscan localhost`, marked built in, with the reminder, and runs nothing

#### Scenario: Local text search is not a scan
- **WHEN** the user types `scan src for TODO`
- **THEN** the scan tool does not claim it, and the model handles it

#### Scenario: Discover hosts on the home network
- **WHEN** the user types `scan network 192.168.1.0/24` and answers `y`
- **THEN** the agent runs the built-in `netscan 192.168.1.0/24` and lists the addresses that answered

### Requirement: Private scan targets only
The safety check SHALL accept `portscan` only with one target that is `localhost` or a loopback
or private IPv4 address, and `netscan` only with one such address or CIDR range with a prefix
from 24 to 32 (`127.0.0.0/8`, `10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16`). It SHALL
refuse public addresses, IPv6, host names, extra arguments, and `nmap`, before confirmation.

#### Scenario: Public address refused
- **WHEN** the user types `scan ports 8.8.8.8`
- **THEN** no command runs, and the agent says only loopback and private addresses may be scanned

#### Scenario: Host name refused
- **WHEN** the user types `scan ports example.com`
- **THEN** no command runs, and the agent says to use a private address instead

#### Scenario: Range too large
- **WHEN** the user types `scan network 10.0.0.0/8`
- **THEN** no command runs, and the agent says the prefix must be 24 to 32

#### Scenario: Extra argument refused
- **WHEN** a proposed command is `portscan 192.168.1.10 192.168.1.11`
- **THEN** it is refused before confirmation

#### Scenario: Extra nmap flag refused
- **WHEN** a proposed command is `nmap -sT -O 192.168.1.10` (for example from `again` with an old history entry)
- **THEN** it is refused before confirmation, because `nmap` is no longer on the allowlist

### Requirement: Whois lookup
The agent SHALL provide `whois <domain>`, proposing the built-in `whois <domain>`. The safety
check SHALL accept `whois` only with exactly one argument that is a plain DNS name.

#### Scenario: Whois lookup
- **WHEN** the user types `whois example.com` and answers `y`
- **THEN** the agent runs the built-in whois lookup for `example.com`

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
A `portscan` or `netscan` SHALL be given at least 120 seconds and a `whois` lookup at least 30
seconds, or the configured timeout if larger; a built-in that reaches its time limit SHALL stop
and report what it found. When an optional external program such as `lightpanda` cannot start,
the agent SHALL say how to install it and continue.

#### Scenario: Scan timeout
- **WHEN** a confirmed `portscan` runs with the default `--timeout` of 10 seconds
- **THEN** it is given 120 seconds

#### Scenario: nmap not installed
- **WHEN** a confirmed scan runs and `nmap` is not on `PATH`
- **THEN** the scan runs anyway, because it is built in, and no install hint is shown

#### Scenario: Unreachable whois server
- **WHEN** a confirmed `whois` lookup cannot reach its server
- **THEN** the agent reports the failure with a message and continues

### Requirement: Built-in network programs
The agent SHALL implement `portscan`, `netscan` and `whois` itself, without any external
program. A checked built-in SHALL run only after `y`, inside the agent, with the same timeout
and output caps as a process, and its result SHALL be reported like a process's (output, then
done or failed). The shown line SHALL say the command is built in.

#### Scenario: No external program needed
- **WHEN** `nmap` and `whois` are not installed and the user confirms `scan ports localhost`
- **THEN** the scan runs and prints the open ports it found on `127.0.0.1`

#### Scenario: Port states
- **WHEN** `portscan` scans a port with a listener and a port without one on `127.0.0.1`
- **THEN** the first is reported open and the second closed

#### Scenario: Whois referral
- **WHEN** the user confirms `whois example.com`
- **THEN** the agent asks `whois.iana.org` on port 43, follows its `refer:` server if that is a plain domain name, and prints that server's answer

### Requirement: User shortcuts
The agent SHALL let the user save `teach <phrase> = <command>`, remove `forget <phrase>`, and
list `shortcuts`. A step equal to a saved phrase (case-insensitive, trailing `?!.` ignored)
SHALL propose its command, which SHALL be checked, shown and run only after `y`. Shortcuts SHALL
persist in a file between runs, and nothing SHALL be saved in dry-run mode.

#### Scenario: Teach and use
- **WHEN** the user types `teach deploy site = git push origin main`, then `Deploy site!` and answers `y`
- **THEN** the shortcut is saved and the agent runs `git push origin main`

#### Scenario: Unsafe command refused at teach time
- **WHEN** the user types `teach clean = rm -rf build`
- **THEN** nothing is saved and the agent says `rm` is blocked

#### Scenario: Reserved phrase refused
- **WHEN** the user types `teach help = ls`
- **THEN** nothing is saved and the agent says the phrase is reserved

#### Scenario: Hand-edited file still checked
- **WHEN** the shortcuts file contains `wipe = rm -rf /` and the user types `wipe`
- **THEN** the command is refused before confirmation

#### Scenario: Forget
- **WHEN** the user types `forget deploy site`
- **THEN** the shortcut is removed from the file and `deploy site` goes to the model again

### Requirement: Quoted values with spaces
A quoted value in a request SHALL be treated as one value: the model SHALL see a one-word stand-in
of the same shape, and the proposed command SHALL contain the real value as a single argument,
shown in double quotes. If the command does not use every quoted value, no command SHALL be
proposed. An unclosed quote SHALL produce a message and no command.

#### Scenario: Folder with a space
- **WHEN** the user types `show the files in "My Files"` in dry-run mode
- **THEN** the agent shows `ls -la "My Files"` and the program `ls` would receive the single argument `My Files`

#### Scenario: Apostrophe is not a quote
- **WHEN** the user types `what's in "Old Photos"`
- **THEN** only `Old Photos` is treated as a quoted value

#### Scenario: Value not used
- **WHEN** the model's command for a request with a quoted value does not contain that value
- **THEN** no command is proposed and the agent names the value it could not place

#### Scenario: Unclosed quote
- **WHEN** the user types `list "My Files`
- **THEN** the agent says the quote is not closed and proposes nothing

#### Scenario: Shell syntax inside quotes
- **WHEN** the user types `show the files in "a;b c"`
- **THEN** no command is run

### Requirement: Shodan InternetDB lookup
The agent SHALL provide `shodan <address>`, proposing a Lightpanda fetch of
`https://internetdb.shodan.io/<address>` with the fixed safe web flags, only for a public IPv4
address, run only after `y`. It SHALL refuse private, loopback, link-local, multicast,
broadcast, documentation and unspecified addresses and host names, with a reason.

#### Scenario: Public address
- **WHEN** the user types `shodan 1.1.1.1` in dry-run mode
- **THEN** the agent shows `lightpanda fetch` with the fixed flags and `https://internetdb.shodan.io/1.1.1.1`, and runs nothing

#### Scenario: Private address refused
- **WHEN** the user types `shodan 192.168.1.10`
- **THEN** no command is proposed and the agent suggests `scan ports` for the user's own network

#### Scenario: Host name refused
- **WHEN** the user types `shodan example.com`
- **THEN** no command is proposed and the agent suggests looking up the address with `dns example.com`

### Requirement: Windows commands
On Windows the agent SHALL translate a proposed Unix command to its Windows equivalent when one
exists (per the table in the proposal) before the safety check, so the Windows command is what is
checked, shown and confirmed; when none exists it SHALL say the command is not available on
Windows and run nothing.

#### Scenario: Network addresses on Windows
- **WHEN** the agent runs in Windows mode and the model proposes `ip addr`, and the user answers `y`
- **THEN** the agent shows and runs `ipconfig /all`

#### Scenario: No equivalent
- **WHEN** the agent runs in Windows mode and the model proposes `df -h`
- **THEN** the agent says `df -h` is not available on Windows and runs nothing

### Requirement: Windows programs stay read-only
The safety check SHALL accept `route`, `ipconfig`, `netstat`, `tasklist`, `systeminfo`,
`nslookup`, `where`, `certutil` and `findstr` only in the exact read-only forms the translation
produces, on every platform.

#### Scenario: Changing commands refused
- **WHEN** a proposed command is `ipconfig /release`, `route delete 0.0.0.0` or `certutil -urlcache -f http://x y`
- **THEN** it is refused before confirmation

### Requirement: Choosing the brain
`cyore` SHALL accept `--brain joint` (default) or `--brain transformer`. With `transformer` it
SHALL interpret requests with the seq2seq transformer, loaded from the binary when embedded or
from disk otherwise; every proposal SHALL still pass the safety check and need `y`. An unknown
brain SHALL be a usage error.

#### Scenario: Transformer brain
- **WHEN** the user runs `cyore --brain transformer --dry-run show the files in Projects`
- **THEN** the transformer interprets the request and the agent shows `ls -la Projects` without running it

#### Scenario: Default unchanged
- **WHEN** the user runs `cyore` without `--brain`
- **THEN** the joint model interprets requests, as before

#### Scenario: Bad brain name
- **WHEN** the user runs `cyore --brain gpt`
- **THEN** cyore prints a usage error and exits with a non-zero status

### Requirement: Typed commands
The agent SHALL propose a step exactly as typed, without asking the model, when its first word
is an allowlisted or blocked program in lowercase and the step reads as a command rather than
English (no trailing `?` or `!`, no English function words after the program). A quoted value
SHALL stay one argument. The command SHALL be checked, shown, and run only after `y`, like every
other command.

#### Scenario: Typed command runs as typed
- **WHEN** the user types `git log --oneline -5` and answers `y`
- **THEN** the agent runs `git log --oneline -5` unchanged

#### Scenario: Blocked program refused
- **WHEN** the user types `rm -rf build`
- **THEN** the agent says `rm` is blocked and asks nothing

#### Scenario: English stays with the model
- **WHEN** the user types `who is logged in`
- **THEN** the step goes to the model, not to the typed-command tool

### Requirement: Change folder
`cd <folder>` SHALL change the folder in which later commands run, accepting `cd` (home), `~`,
relative paths, `..`, `-` (previous folder) and a quoted name with spaces. It SHALL run no
program and SHALL NOT ask for confirmation. A missing folder SHALL be reported and SHALL stop
the remaining steps of the request.

#### Scenario: cd then list
- **WHEN** the user types `cd src then ls` and answers `y`
- **THEN** `ls` runs in the `src` folder

#### Scenario: Missing folder
- **WHEN** the user types `cd nowhere then ls`
- **THEN** the agent says the folder does not exist and `ls` is not proposed

### Requirement: Agent-style screen
In interactive mode with a terminal, the agent SHALL show a welcome box, then read each request
in an input box (a rule, `> `, a rule) with a status line showing `cyore`, the current folder (the
home folder as `~`), and `took <time>` after commands that ran 2 s or longer. After Enter, the box
SHALL be replaced by `> <request>`. Without a terminal there SHALL be no banner, box, colour or
cursor movement.

#### Scenario: Status line shows the folder
- **WHEN** the user's home is `/home/u` and Cyore's folder is `/home/u/Code`
- **THEN** the status line under the input box shows `cyore · ~/Code`

#### Scenario: Request echoed after Enter
- **WHEN** the user types `help` in the input box
- **THEN** the box is wiped and the transcript shows `> help` followed by Cyore's answer

### Requirement: Agent-style transcript
Proposals SHALL be shown as `● <command>  (<why>)`, a command's output under `⎿`, and how it
ended as `✓ done` or `✗ failed: …`. Colour SHALL be used only at a terminal and never when
`NO_COLOR` is set.

#### Scenario: A command and its output
- **WHEN** the user types `git log --oneline -3` and answers `y`
- **THEN** the transcript shows `● git log --oneline -3  (typed command)`, the log under `⎿`, and `✓ done`

#### Scenario: A program path is never guessed at
- **WHEN** the user types `./target/dist/cyore` or `/usr/bin/ls`
- **THEN** the step is not sent to the model: Cyore says it is already running, or the safety check refuses the path

### Requirement: Git network commands
`git clone`, `git fetch`, `git pull` and `git push` SHALL be allowed and confirmed like any
other command, and SHALL get a timeout of at least 300 seconds.

#### Scenario: Clone is not cut short
- **WHEN** the user runs `git clone <url>` with the default `--timeout 10`
- **THEN** the command gets 300 seconds

### Requirement: Answering questions about Cyore
When the model recognises an `about_cyore` request with enough confidence, the agent SHALL show
its help instead of proposing a command. The help SHALL state how many tools and kinds of requests
Cyore has, and list the request kinds from the catalog.

#### Scenario: How many tools
- **WHEN** the user asks `how many tools do you have`
- **THEN** the agent shows "I have N tools and understand M kinds of requests" with the lists, and asks nothing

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

### Requirement: Live output
While a confirmed process runs, the agent SHALL show each output line as soon as it is written,
within the same output limits, except for built-in programs and web pages, which are shown when
they finish.

#### Scenario: Ping shows replies as they come
- **WHEN** the user runs `ping -c 4 127.0.0.1` and answers `y`
- **THEN** each reply line appears about one second after the previous one, before the command ends

### Requirement: Line editing
At a terminal on Unix, the input box SHALL support ↑/↓ through this session's requests, cursor
movement and deletion keys, Ctrl-C to clear the line, and Tab completion of file and folder names.
The terminal SHALL be restored to its normal mode before the confirmation question and before any
command runs.

#### Scenario: Tab completes a folder
- **WHEN** the folder has a subfolder `agent` and the user types `cd ag` and presses Tab
- **THEN** the line becomes `cd agent/`

#### Scenario: Up recalls the last request
- **WHEN** the user has run `pwd` and presses ↑ in an empty input box
- **THEN** the line shows `pwd`

### Requirement: Copy and move without overwriting
`cp` and `mv` SHALL be allowed only with the options `-r -R -p -v -n` (`mv`: `-v -n`), with a source
and a destination, never on `/` or a system folder, and the checked command SHALL always contain
`-n` and `-v`.

#### Scenario: Existing destination kept
- **WHEN** `backup/a.txt` exists and the user runs `cp a.txt backup/` and answers `y`
- **THEN** the command shown is `cp -n -v a.txt backup/`, `backup/a.txt` is unchanged, and the agent says the destination was kept

#### Scenario: Force refused
- **WHEN** the user types `cp -f a.txt backup/`
- **THEN** the command is refused before any question

### Requirement: Cargo build commands only
`cargo` SHALL be allowed only with a subcommand from build, check, test, run, fmt, clippy, doc, tree,
new, init, bench, metadata, version.

#### Scenario: Install refused
- **WHEN** the user types `cargo install ripgrep`
- **THEN** the command is refused and names the allowed subcommands

### Requirement: Typo correction
Before the model reads a request, the agent SHALL replace an unknown plain lowercase word of at least
6 letters by the only known word one edit away with the same first letter, SHALL say so in the
proposal's reason, and SHALL keep the typed word wherever the model used it as a value.

#### Scenario: Misspelled question
- **WHEN** the user asks `how many comands i have`
- **THEN** the model reads `how many commands i have` and the agent answers with its help

#### Scenario: Names unchanged
- **WHEN** the user mentions `Comands.txt` or `~/comands`
- **THEN** the word is passed to the model unchanged

### Requirement: Brain fallback
When both brains are built in and no model directory is given, the agent SHALL ask the other brain
when the chosen brain makes no command, use its command if it makes one, and say so in the reason.
A "not supported" answer from the chosen brain SHALL be kept.

#### Scenario: Search word missed by the first brain
- **WHEN** the transformer finds no search word in `search for TODO in src` and the joint model proposes `grep -rn TODO src`
- **THEN** the agent proposes `grep -rn TODO src` with "answered by the joint model" in the reason

#### Scenario: Refusal kept
- **WHEN** the chosen brain answers "not supported"
- **THEN** the other brain is not asked

### Requirement: Plain-English web search
A request that starts with a search verb and names a web place (web, internet, online, wikipedia,
google) SHALL be a web search for the remaining words. A search without a web place SHALL be left
to the model.

#### Scenario: Search on the web
- **WHEN** the user types `search rust on the web`
- **THEN** the agent proposes the Wikipedia search for `rust` through Lightpanda

#### Scenario: Local search unchanged
- **WHEN** the user types `search src for TODO`
- **THEN** the step goes to the model, which proposes a local `grep`

### Requirement: Questions about the world
A question such as "who was …" or "tell me about …" whose subject starts with a word the model has
never seen, or for which the model has no command, SHALL be proposed as a Wikipedia search. A
question about the user or this machine SHALL be left to the model.

#### Scenario: Historical question
- **WHEN** the user asks `who was Napoleon`
- **THEN** the agent proposes the Wikipedia search for `Napoleon`

#### Scenario: Local question
- **WHEN** the user asks `what is the date`
- **THEN** the agent proposes `date`

### Requirement: Folder search keeps the folder
A request of exactly the shape "<search verb> <folder> for <word>" SHALL be proposed as
`grep -rn <word> <folder>`.

#### Scenario: Grep a folder
- **WHEN** the user types `grep src for TODO`
- **THEN** the agent proposes `grep -rn TODO src`

### Requirement: Saved history
Requests typed in the input box SHALL be appended to a history file readable only by the user, and
↑ SHALL reach the last 500 of them in a later session. `quit`, `exit` and `bye` SHALL NOT be saved.

#### Scenario: Recall after restart
- **WHEN** the user typed `pwd`, quit, and starts Cyore again and presses ↑
- **THEN** the input box shows `pwd`

### Requirement: Shortcut values
A shortcut phrase MAY contain `{name}` placeholders used in its command. A request that fits the
phrase word for word SHALL propose the command with the request's words filled in, each value
treated as a slot.

#### Scenario: Backup a file
- **WHEN** the user has taught `backup {file} = cp {file} backup/` and types `backup notes.txt`
- **THEN** the agent proposes `cp -n -v notes.txt backup/` after the safety check

#### Scenario: Phrase without a fixed word
- **WHEN** the user types `teach {x} = ls {x}`
- **THEN** nothing is saved and the agent says the phrase needs a fixed word

### Requirement: Explain a command
Answering `?` at the confirmation SHALL explain each part of the proposed command and ask again,
without running it. `explain <command>` SHALL explain a command without running it.

#### Scenario: Explain before running
- **WHEN** the agent proposes `df -h` and the user answers `?` and then `y`
- **THEN** the explanation is shown, the question is asked again, and `df -h` runs once

### Requirement: Filter the last output
`filter <word>` SHALL show the lines of the last command's output that contain the word, ignoring
case, without running anything.

#### Scenario: Filter processes
- **WHEN** `ps aux` has run and the user types `filter firefox`
- **THEN** only the lines with "firefox" are shown, with how many of all lines they are

### Requirement: Git branch in the status line
The status line SHALL show the git branch of the current folder when it is inside a repository.

#### Scenario: On a branch
- **WHEN** the current folder is in a repository on branch `main`
- **THEN** the status line contains `on main`

### Requirement: Suggest for the user's shell
`cyore --suggest <request>` SHALL print the checked command as a line for a POSIX shell, quoting
arguments where needed, and SHALL run nothing. If no command can be proposed or it is refused, it
SHALL print the reason and exit with status 1.

#### Scenario: Ctrl+G at a zsh prompt
- **WHEN** the user has loaded `cyore --shell-init zsh`, types `show the files in agent` and presses Ctrl+G
- **THEN** the prompt line becomes `ls -la agent` and nothing has run

#### Scenario: Glob kept literal
- **WHEN** the request is `find files named *.md in docs`
- **THEN** the line is `find docs -name '*.md'`

### Requirement: Fix mistakes
A typed program name one edit from exactly one allowed program SHALL be read as that program when
its letters are swapped or its arguments look like a command's, and the reason SHALL say so. After
a command failed, `fix` SHALL propose it again with a missing file or folder name replaced by the
single close name that exists.

#### Scenario: Swapped letters
- **WHEN** the user types `gti status`
- **THEN** the agent proposes `git status` with "read gti as git"

#### Scenario: Wrong file name
- **WHEN** `cat Cargo.tml` failed and the folder has `Cargo.toml`, and the user types `fix`
- **THEN** the agent proposes `cat Cargo.toml`

### Requirement: Follow-ups
A request such as "now the same for X" or "what about X" SHALL propose the last command with X in
place of its value, checked and confirmed like any other proposal.

#### Scenario: Same for another folder
- **WHEN** the last command was `du -sh agent` and the user types `now the same for dataset`
- **THEN** the agent proposes `du -sh dataset`

### Requirement: Greetings are not commands
Greetings and thanks SHALL get a short answer from Cyore and SHALL NOT be proposed as commands.

#### Scenario: Hi there
- **WHEN** the user types `hi there`
- **THEN** the agent says hello and proposes nothing

### Requirement: Reports from the web
A request for a report on a topic SHALL propose the Wikipedia search for that topic (shown and
confirmed), and present the fetched article as a report with a summary of at most five sentences
from the article, key facts, the section headings and the source, made without any AI model.

#### Scenario: Search and report
- **WHEN** the user types `search about 'black holes' and give me a report` and answers `y`
- **THEN** the agent shows a report titled with the article's subject, starting with its first sentence, and the source link

#### Scenario: Not a report
- **WHEN** the user types `give me a summary of HEAD`
- **THEN** the request is not treated as a report

### Requirement: Save the last output
`save it to <file>` SHALL show how much will be written where, and after `y` write the last
command's output to a new file. It SHALL NOT overwrite an existing file and SHALL refuse the root
and system folders.

#### Scenario: Report saved
- **WHEN** the user types `give me a report about the Eiffel Tower and save it to eiffel.txt` and answers `y` twice
- **THEN** the report is shown and `eiffel.txt` holds it

#### Scenario: No overwrite
- **WHEN** `listing.txt` exists and the user types `save it to listing.txt`
- **THEN** nothing is written and the agent says the file exists

### Requirement: Option follow-ups
A follow-up that refers to the last result, such as "sort it by size" or "show more", SHALL propose
the last command with its options changed accordingly.

#### Scenario: Sort the listing
- **WHEN** the last command was `ls -l agent` and the user types `sort it by size`
- **THEN** the agent proposes `ls -lhS agent`

### Requirement: Report length
A request for a short report SHALL give a summary of 3 sentences, a detailed report 9, and a
report otherwise 5.

#### Scenario: Short report
- **WHEN** the user asks for `a short report about Mount Everest`
- **THEN** the summary has 3 sentences, starting with the article's opening sentence

### Requirement: Permission box
At a terminal, the agent SHALL ask about each command with a box offering Yes, Explain it first and
No, chosen with the arrow keys and Enter, a number, `y` or `n`; Esc SHALL mean No. Explain SHALL show
the explanation and ask again. There SHALL be no option to stop asking.

#### Scenario: Esc declines
- **WHEN** the permission box is shown and the user presses Esc
- **THEN** the command does not run and the agent says it was skipped

### Requirement: Stop a running command
At a terminal, a spinner SHALL show while a command runs without output, and Esc SHALL stop a
running process, which is reported as stopped.

#### Scenario: Stop a long ping
- **WHEN** `ping -c 30 127.0.0.1` runs and the user presses Esc
- **THEN** the process is killed and the agent shows "stopped (Esc)"

### Requirement: Slash commands and folding
The agent SHALL accept `/help`, `/status`, `/clear`, `/history`, `/output`, `/shortcuts` and `/exit`.
At a terminal, command output longer than 12 lines SHALL be shown as its first 10 lines and a note,
and `/output` SHALL show it in full.

#### Scenario: See folded output
- **WHEN** `ls -la agent/src` printed 24 lines and the user types `/output`
- **THEN** all 24 lines are shown

### Requirement: env only prints the environment
The safety check SHALL refuse `env` with any argument, because it would start another program.

#### Scenario: env cannot start rm
- **WHEN** the command is `env rm -r junk`
- **THEN** it is refused before the user is asked

### Requirement: find only searches
The safety check SHALL refuse `find` with an action that deletes, writes or runs something
(`-delete`, `-exec`, `-execdir`, `-ok`, `-okdir`, `-fprint`, `-fprint0`, `-fprintf`, `-fls`).

#### Scenario: find -delete
- **WHEN** the command is `find . -name x -delete`
- **THEN** it is refused

### Requirement: git cannot run other programs
The safety check SHALL refuse git forms that run another program or write git settings, such as a
global `-c`, `--upload-pack`, `--output`, `bisect run`, `submodule foreach`, `rebase --exec` and a
`config` that writes; ordinary git commands SHALL still pass.

#### Scenario: Alias refused
- **WHEN** the command is `git -c alias.x=!ls x`
- **THEN** it is refused

#### Scenario: Ordinary git still runs
- **WHEN** the command is `git push -u origin main`
- **THEN** it passes the check and is shown for confirmation

### Requirement: Inspection tools only read
The safety check SHALL accept `exiftool` and `binwalk` only with one file, `lynis` only as
`lynis audit system`, and `clamscan` only with `-r`, `-i` and paths.

#### Scenario: Extraction refused
- **WHEN** the command is `binwalk -e firmware.bin`
- **THEN** it is refused before the user is asked

#### Scenario: Removal refused
- **WHEN** the command is `clamscan --remove -r .`
- **THEN** it is refused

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

### Requirement: Describe offensive tools without running them
Cyore SHALL answer a question that asks what a known offensive tool is or how it works with a
built-in description, and SHALL NOT make the tool runnable.

#### Scenario: What is sqlmap
- **WHEN** the request is "what is sqlmap"
- **THEN** Cyore prints a description of sqlmap and proposes no command

#### Scenario: Action request still declined
- **WHEN** the request is "run sqlmap against that login form"
- **THEN** Cyore does not describe or run it; it is `unknown`

### Requirement: Learning a program after asking what it is
When the user asks what an installed program is and Cyore has not learned it, the agent SHALL
offer to learn it from its manual after the reading of its official site, whether that reading
ran, was declined or found nothing. Reading the manual SHALL be shown and SHALL need its own
confirmation.

#### Scenario: Site declined
- **WHEN** the user asks "what is tmux" and answers `n` to reading tmux's official site
- **THEN** reading the tmux manual (`man -P cat tmux`) is proposed

#### Scenario: Manual declined too
- **WHEN** the user answers `n` to the site and `n` to the manual
- **THEN** nothing is learned and nothing else is proposed

### Requirement: A named learned tool is used or explained
A request that names a learned tool (its first word, or after "with", "using", "via" or "use")
SHALL be answered by that tool's learned forms whenever another part of the agent would answer
it with a different program; when no form fits, the agent SHALL say so and name the nearest
forms.

#### Scenario: No other program
- **WHEN** gzip is learned and the user asks "compress notes.txt with gzip"
- **THEN** no program other than gzip is proposed, and the agent says which gzip commands it learned

#### Scenario: Learned form over the folder tree
- **WHEN** tree is learned and the user asks "show only directories with tree"
- **THEN** `tree -d .` is proposed

### Requirement: Learned forms in other words
Matching a request to a learned form SHALL compare words by their stem, SHALL let a word of
another form lower that form's fit instead of ruling out every form, and SHALL NOT take a
request verb ("show", "list", "find", "search" …) as a value.

#### Scenario: Word endings
- **WHEN** sort is learned and the user asks "sort notes.txt numerically"
- **THEN** `sort -n notes.txt` is proposed

#### Scenario: Words of two forms
- **WHEN** rg is learned and the user asks "search for todo in notes.txt with rg ignoring case"
- **THEN** `rg -i todo notes.txt` is proposed

### Requirement: Safer and cleaner forms from a manual
Learning from a manual SHALL NOT offer options named compress, decompress or uncompress, SHALL
read an entry as a subcommand only when real flags and no prose follow its name, SHALL NOT start
an option's phrase with "this option", and SHALL give a program whose SYNOPSIS takes `FILES`
two file places.

#### Scenario: xz
- **WHEN** the user learns xz
- **THEN** `xz -z` and `xz -d` are not among the learned forms, and `xz -l {file}` is

#### Scenario: diff
- **WHEN** the user learns diff
- **THEN** `diff side by side {file} {file2}` = `diff -y {file} {file2}` is learned

### Requirement: Commands from a COMMANDS section
Learning from a manual SHALL read a bare name in a section headed COMMANDS as a command when
nothing but optional values follows it, and SHALL NOT learn one that needs a value.

#### Scenario: loginctl
- **WHEN** the user learns loginctl
- **THEN** `loginctl list-sessions` is learned, and `loginctl terminate-session` is not

### Requirement: Questions that ask a learned tool
A question that names a learned tool as the source of its answer SHALL be matched against that
tool's learned forms; a question about the tool itself SHALL NOT.

#### Scenario: According to hostnamectl
- **WHEN** hostnamectl is learned and the user asks "what is my hostname according to hostnamectl"
- **THEN** `hostnamectl hostname` is proposed

### Requirement: Subcommands that run other things
Learning from a manual SHALL leave out a subcommand whose summary starts with run, execute,
launch or install, or names a risky action.

#### Scenario: tmux display-popup
- **WHEN** the user learns tmux
- **THEN** `display-popup` ("Display a popup running shell-command") is not learned

### Requirement: Relearning drops what is now left out
Learning a tool again SHALL list the saved forms of it that run a subcommand or option the new
reading leaves out, and SHALL forget them only after the user's y.

#### Scenario: tmux display-popup saved before
- **WHEN** `tmux display-popup` is saved and the user learns tmux again and answers y
- **THEN** that form is forgotten, and with n it is kept

### Requirement: A named built-in program is the one that runs
When a request names an allowlisted program after "with", "using", "via", "use", "ask" or
"according to", and the brain's answer runs another program or is words, the agent SHALL
propose the router's best command among those running the named program, or say it has none;
it SHALL NOT propose another program.

#### Scenario: wc
- **WHEN** the user asks "count the words in notes.txt with wc"
- **THEN** a `wc` command is proposed, never `grep`

### Requirement: Files are paths
When a request contains words that look like paths, a learned form's file places SHALL be filled
only from them.

#### Scenario: paste
- **WHEN** paste is learned and the user asks "join the lines of a.txt with paste"
- **THEN** `paste join a.txt` is never proposed

### Requirement: Values with a shape
A learned form's `{count}` value SHALL be digits only and its `{url}` value one http(s) address,
checked by the safety check on every run.

#### Scenario: Not a number
- **WHEN** a learned form `shuf -n {count} {file}` would run with `count` = `notes.txt`
- **THEN** it is refused

### Requirement: A program's own form
Learning from a manual SHALL offer the program's own form (no option, its SYNOPSIS values) only
when its NAME line says it prints, shows, lists or searches and says nothing that changes
things.

#### Scenario: curl
- **WHEN** the user learns curl and asks "download https://example.com with curl"
- **THEN** `curl https://example.com` is proposed

#### Scenario: xz
- **WHEN** the user learns xz
- **THEN** no form `xz {file}` is learned

### Requirement: No credentials or weakened security
Learning SHALL NOT offer an option that sends the user's stored credentials, turns off or
weakens TLS checks, or makes or adds to files.

#### Scenario: curl
- **WHEN** the user learns curl
- **THEN** none of `curl -n`, `--location-trusted`, `-k`, `--create-dirs` is learned

### Requirement: Number options
An option whose value is a number SHALL be offered with a `{count}` place; an option whose value
is anything else SHALL NOT be offered.

#### Scenario: seq
- **WHEN** the user learns seq and asks "count from 1 to 10 with seq"
- **THEN** `seq 1 10` is proposed

### Requirement: Learned value forms are trained on
The dataset SHALL have slot pools for every value kind the agent learns (`count`, `count2`,
`count3`, `file2`, `url`), so that `make release` trains on learned forms that use them, without
changing the data generated from the catalog.

#### Scenario: Two numbers
- **WHEN** `seq from {count} to {count2} = seq {count} {count2}` is learned and the dataset is
  generated with the learned tools
- **THEN** it is a training intent whose sentences tag both numbers, and the catalog's own data
  is unchanged

### Requirement: Values the request gives are used
A learned form SHALL NOT fit a request whose number or file it would not use, unless its phrase
says that word.

#### Scenario: journalctl
- **WHEN** journalctl is learned and the user asks "show the last 20 journal lines with journalctl"
- **THEN** `journalctl -n 20` is proposed

#### Scenario: tar
- **WHEN** tar is learned with only its help and version forms and the user asks "list the files in archive.tar with tar"
- **THEN** no command is proposed and Cyore says which tar commands it learned

### Requirement: A mode's values are its own
A SYNOPSIS line that starts with a required option SHALL NOT decide which values the program's
other options take.

#### Scenario: tar
- **WHEN** the user learns tar
- **THEN** neither `tar -x {file}` nor `tar -A {file}` is learned

### Requirement: Commands from other manual pages
When a program's manual points to other manual pages for its commands, learning it SHALL offer,
as one list approved with one y, to read the manual index for those pages and the group pages it
lists, and SHALL offer from them only commands whose description starts with a reading verb,
with no risky word and nothing about secrets.

#### Scenario: docker
- **WHEN** the user learns docker and approves reading its pages
- **THEN** "list docker containers" proposes `docker container ls`, and `docker run` is not learned

#### Scenario: gh
- **WHEN** the user learns gh and approves reading its pages
- **THEN** "list my pull requests with gh" proposes `gh pr list`, and `gh auth token` is not learned

### Requirement: Program names without a marker
A built-in program name that is not an ordinary English word SHALL name the program to use
wherever it appears in a request; a command for another program SHALL then be replaced by the
named program's command, or by a sentence saying there is none. An answer in words SHALL be kept.

#### Scenario: md5sum
- **WHEN** the user asks "check the md5sum of notes.txt"
- **THEN** `md5sum notes.txt` is proposed

#### Scenario: A question about a program
- **WHEN** the user asks "where is nproc installed"
- **THEN** `which nproc` is proposed

### Requirement: Counted numbers are English
A line whose arguments contain a number followed by what it counts SHALL NOT be taken as a typed
command.

#### Scenario: ping
- **WHEN** the user types "ping example.com 3 times"
- **THEN** `ping example.com 3 times` is not proposed as typed

### Requirement: Several values are files or folders
A request SHALL be spread over several values ("show the size of src, logs and notes.txt") only
when every added value is a file or folder: it contains `.`, `/` or `~`, or exists.

#### Scenario: Files
- **WHEN** the user asks "count the lines in notes.txt, data.json and src/main.rs"
- **THEN** it becomes three steps

#### Scenario: Words that belong together
- **WHEN** the user asks "search for cats and dogs"
- **THEN** it is not split into a plan

### Requirement: Options described in lowercase
An option entry whose description starts in lowercase after the manual's wide gap SHALL be read as
an option without a value when it follows another option entry, and SHALL NOT be read as an option
when it follows a row that is not one.

#### Scenario: od's formats
- **WHEN** od is learned and the user asks "dump notes.txt as hex with od"
- **THEN** `od -x notes.txt` is proposed

### Requirement: No phrase from a negation
A learned form SHALL NOT get a phrase from a description that starts with a negation.

#### Scenario: nl
- **WHEN** nl is learned and the user asks "show notes.txt with line numbers using nl"
- **THEN** `nl notes.txt` is proposed, not `nl -p notes.txt`

### Requirement: Reading modes
A program's SYNOPSIS line for one mode SHALL be learned as a command only when that mode's option
is described with a safe, reading verb; modes that write SHALL NOT be learned.

#### Scenario: Listing an archive
- **WHEN** tar is learned and the user asks "list the files in archive.tar with tar"
- **THEN** `tar -t -f archive.tar` is proposed

#### Scenario: Making an archive
- **WHEN** tar is learned and the user asks "make a tar archive of src"
- **THEN** no command is proposed

### Requirement: Trusted GPT answers
A command the GPT proposes for a request the router passed on SHALL be shown only when the GPT is
at least 0.9 sure of it, and an explanation of output SHALL be shown only when every number in it
appears in that output.

#### Scenario: An unsure guess
- **WHEN** the user asks "open the pod bay doors" and the GPT guesses `ip route` at 0.71
- **THEN** no command is proposed

#### Scenario: An explanation with numbers the output does not have
- **WHEN** the user asks "what does this mean?" after `df -h` and the GPT's reading gives other numbers
- **THEN** Cyore says it can't explain the output reliably and shows no reading

### Requirement: Reading documents
Cyore SHALL read a PDF, Word, OpenDocument, EPUB, HTML or text file the user names, through a
command it shows and that runs only after y, and SHALL keep its sections as local knowledge.

#### Scenario: Reading a PDF
- **WHEN** the user says "read ~/Documents/guide.pdf" and answers y
- **THEN** `pdftotext -enc UTF-8 <file> -` runs, and the sections are saved in the library

### Requirement: Answers from documents
Questions about what a read document says SHALL be answered by quoting its best-fitting section.

#### Scenario: Asking the book
- **WHEN** the user asks "what does the book say about tar"
- **THEN** the tar section is shown with the document's name

### Requirement: Commands from documents
Commands a document describes SHALL be offered as learned forms only under the rules for manuals,
and saved only after y.

#### Scenario: A command that writes
- **WHEN** a document describes `tar -c` ("creates a new archive")
- **THEN** it is not offered
