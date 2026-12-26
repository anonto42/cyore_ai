# Operational Safety & Security Rules

These rules matter most from Stage 3 onward, when the model's output is executed as a shell command.

1. **Never Execute Unconfirmed Commands:**
   - The agent shows the generated command and asks `Run this? (y/n)` before every execution.
   - One exception, a shown list: a program's documentation pages (add-official-sources) are
     checked first and shown together, each as the exact command that will run, under one
     `Read these N pages? (y/n)`. A `y` approves exactly those command lines: each is checked
     again before it runs, each approval is used once, and the list is emptied when that reading
     ends (and at the start of every request). Nothing else is ever approved by a list.
   - Execute via `std::process::Command` with explicit arguments; never pass model output through
     `sh -c` unless the command template was chosen from the allowlist.

2. **Allowlist and Blocklist:**
   - Only commands whose program is on the allowlist may run.
   - Always refuse destructive patterns regardless of confidence: `rm -rf /`, `mkfs`, `dd`,
     `shutdown`, `reboot`, fork bombs, writes to `/dev/sd*`, and `chmod -R 777 /`.

3. **Confidence Threshold:**
   - If the model's confidence is below the threshold, ask the user to clarify instead of guessing.

4. **Timeouts and Graceful Failure:**
   - Every executed command has a timeout. Failures return an informative message; the agent never
     panics on bad model output or a failed command.

5. **Network Access Only Through the Web Tool:**
   - The only program that may reach the internet is `lightpanda`, and only as
     `lightpanda <WEB_FLAGS> <one http(s) URL>` (`agent/src/safety.rs`). `WEB_FLAGS` must keep
     `--obey-robots` (respect each site's robots.txt) and `--block-private-networks` (no LAN,
     localhost or cloud-metadata addresses), and must never allow flags that write files
     (`--cookie-jar`) or run code (`--inject-script`).
   - Exception: `git` (no argument rule) may reach the network with `clone`, `fetch`, `pull` and
     `push`, which the user usually types (shell mode, `add-shell-mode`). These are shown and
     confirmed like every command and get at least 300 s (`timeout_for` in `agent/src/agent.rs`).
   - Web commands are shown and confirmed like every other command.
   - Do not scrape sites whose robots.txt forbids it (general search engines' `/search` pages).
     Web search (`websearch.rs`) uses `curl` to one configured search API; the built-in default
     is DuckDuckGo's Instant Answer API and, when it has no answer, DuckDuckGo's plain results page
     (`lite.duckduckgo.com`, whose robots.txt says `Allow: /`), both named before the one `y`.
   - Tools that reach other people's machines or data (port scanners, OSINT lookups) need their
     own OpenSpec proposal and safety rules first.

6. **Recon Tools Stay in Bounds:**
   - Scans and whois are built-in programs (`agent/src/builtin/`, `BUILTINS` in
     `agent/src/safety.rs`), each with an argument rule: `portscan` one `localhost`/loopback/
     private IPv4 address, `netscan` one such address or CIDR /24–/32, `whois` one plain
     domain. `nmap` is not on the allowlist. No public scan targets, host names, raw packets,
     OS or version detection, or root.
   - `folders [DIR]` and `packages` (improve-research-and-basics) are read-only built-ins:
     `folders` lists at most one folder two levels deep (names only, no file contents, no symbolic
     link followed); `packages` takes no argument and counts installed software from the package
     managers' records on disk. Neither starts a program, writes, or uses the network
     (`check_reader`).
   - `beewave` (add-device-tools) is a read-only built-in that reads a bounded snapshot of a
     BeeWave board's serial debug log (its real Wi-Fi/BLE telemetry is binary-over-Bluetooth to the
     PWA, which Cyore does not decode). Its argument rule (`check_beewave`) takes no
     argument (default `/dev/ttyACM0`) or exactly one `/dev/ttyACM*` / `/dev/ttyUSB*` device; it
     opens the device read-only and never writes to it. Cyore describes the connected devices
     (BeeWave, the ZT9101 Wi-Fi dongle, the WalPad host) from a built-in table (`DEVICES`,
     help.rs) but drives none of the ZT9101's offensive capabilities (monitor mode, injection,
     deauth, handshake capture, cracking) — those are attack tools, refused under rule 11. Driver
     bring-up (`iw`, `wpa_supplicant`, `insmod`) is not on the allowlist.
   - Built-ins run only through the runner after `safety::check` and `y`, like processes.
   - `shodan` only queries Shodan's public InternetDB for public IPv4 addresses (passive), via
     the checked Lightpanda fetch. Hunter.io-style e-mail finding is not allowed (personal data).
   - Windows programs (`route`, `ipconfig`, `netstat`, `tasklist`, `systeminfo`, `nslookup`,
     `where`, `certutil`, `findstr`) are allowed only in the exact read-only forms of
     `agent/src/windows.rs`; `check_windows` refuses every other form.
   - User shortcuts (`teach`) are saved only if `safety::check` accepts them and are re-checked
     on every use.
   - Notes (`remember`/`recall`, `notes.rs`) are data: they store the last answer as local text
     and are only ever shown. A note is never executed and its text is never read as a command;
     `remember` writes nothing in `--dry-run`, and the notebook is bounded (`MAX_NOTES`).
   - Services whose policy forbids bots (OpenStreetMap search, Google) get a printed link, never
     a fetch.
   - API-key services (Shodan, Hunter.io) and anything returning personal data need a separate
     proposal with key handling and a privacy review.

7. **Copy, Move and Cargo (add-copy-move-cargo):**
   - `cp`/`mv`: only the options `-r -R -p -v -n` (`mv`: `-v -n`); at least a source and a
     destination; never `/` or a system folder (`SYSTEM_DIRS` in `safety.rs`). `check` always
     adds `-n` (never overwrite) and `-v` (list what was done), visibly, before the `y`.
   - `cargo`: only `CARGO_SUBCOMMANDS` (build, check, test, run, fmt, clippy, doc, tree, new,
     init, bench, metadata, version). Never install, publish, login, clean, update, add, remove.
     `cargo run`/`test` run the project's own code: the user typed it and confirms it.

8. **Suggest Mode (`--suggest`, Ctrl+G):**
   - Prints the checked command for the user's own shell and runs nothing. The same tools and
     `safety::check` decide it (refusals print the reason, exit 1); arguments are single-quoted
     for the shell where needed, so no value is globbed or split. The user sees the line at their
     prompt and runs it with Enter: that is the confirmation. Built-ins are not suggested.

9. **Shell Mode Keeps Every Rule:**
   - A command the user types (`CommandTool`) skips the model but not `safety::check` or the
     `y`. `cd` runs no program and only changes the folder the runner starts commands in.

10. **Allowed Programs Must Not Launch Others (close-program-launch-gaps):**
   - `env` only bare. `find` searches only: no `-delete`, `-exec`, `-execdir`, `-ok`, `-okdir`,
     `-fprint*`, `-fls`. `git` never with a global `-c`, `--config*`, `--upload-pack`,
     `--receive-pack`, `--exec`, `--extcmd`, `--output`, `--open-files-in-pager`, `--template`,
     nor `filter-branch`, `difftool`, `mergetool`, `bisect run`, `submodule foreach`,
     `rebase --exec`, `clone -u/-c`, `grep -O`, or a `config` that writes.
   - `man` only as `man -P cat <program>` (`check_man`): one plain program name, no path, no
     other option; or as exactly `man -s 1,8 -k .` (every manual's one-line description, read
     into `device.txt`: add-device-knowledge). Its own pager (`-P`, `MANPAGER`), browser (`-H`) and file reading (`-l`,
     `./page.1`) are refused. Only a manual's output is kept whole (1 MiB, not 64 KiB), to read
     a tool's commands from it (add-self-learning).
   - Before adding a program to the allowlist, check its options for ones that run programs,
     write or delete files, and give it an argument rule in `safety.rs` if it has any.

11. **Inspection Tools Read Only (add-inspection-tools):**
   - `strings`, `hexdump`, `md5sum`, `readelf`, `last`, `id` only read. `exiftool <file>`,
     `binwalk <file>`, `lynis audit system` and `clamscan [-r] [-i] <path>...` are allowed only in
     those forms (`check_inspection`): no tag writing, extraction, removal, moving or log files.
   - Attack tools (exploitation, password cracking or brute force, wireless attacks, sniffing or
     spoofing) are not added: they act on other people's systems, and the model is wrong too
     often to choose their targets. Requests for them are labelled `unknown`. Named tools
     (metasploit, sqlmap, hydra, hashcat, john, ophcrack, responder, netexec, aircrack-ng,
     wifite, fern, nikto, gobuster, ffuf, dirbuster, wpscan, nmap, masscan) and attack phrasings
     are trained as `unknown` so the model recognises and declines them
     (add-offensive-tools-unknown), never maps them to a near command. Cyore can *describe* these
     tools offline from a built-in table ("what is sqlmap"; `SECURITY_TOOLS`,
     add-security-tool-info) — reference knowledge, never a command, never operational
     target-by-target instructions.

12. **SearchSploit Searches Only (add-searchsploit):**
   - `searchsploit` may only search the local, offline Exploit-DB and print results. Its search and
     output flags (`-t -e -s -c -w -j --cve --nmap --exclude`) are allowed; the flags that open an
     exploit in a pager (`-x`), copy or download a file (`-m`, `-p`) or update the database over
     the network (`-u`) are refused (`check_searchsploit`). No exploit is fetched, opened or run.

13. **Learned Tools Run Only in Taught Forms (add-learn-tool):**
   - `learn <tool>` + `teach <phrase> = <command>` let the owner add a program that is not on
     the allowlist. `check_with` (`agent/src/safety.rs`) accepts it only when the command is
     exactly a taught form (fixed words equal; each `{name}` word equals that request value, one
     word, not starting with `-`), after the blocklist and before every other rule. Forms live
     in `skills.txt` and are re-checked on every use, so editing the file gets nothing more.
   - Never learnable (`NEVER_LEARN`, plus the blocklist): shells, interpreters, privilege and
     program launchers (`env`, `xargs`, `timeout`, …), package managers and build runners,
     schedulers and service managers, debuggers, and `cyore` itself. Allowlisted programs are not "learned" (use a
     shortcut).
   - Cyore never adds a tool or form without the owner. A tool is started only by the owner's
     `learn <tool>`. A form is typed by the owner (`teach`), or found in the tool's own manual
     (add-self-learning: `man -P cat <tool>`, shown and confirmed with `y`) and saved only after
     the owner answers `y` to the full list shown. A form from a manual is a subcommand with no
     values (`tmux list-sessions`), or an option that takes no value of its own with the values
     its SYNOPSIS names, by the dataset's names (add-option-learning: `jq -r {text} {file}`).
     Subcommands that end, delete or change things or run other code (`manual::RISKY`: kill,
     delete, run, send, source, set, …) and options that do (`manual::RISKY_OPTION`,
     `RISKY_SUMMARY`: in-place, force, overwrite, exec, …) are never offered; an option that takes
     a value of its own is never offered (it could name a file to write or a program to run); a
     program whose SYNOPSIS takes code to run (a command, script or program: sed, awk, nice,
     tmux) gets no option forms. Values fill a form like any slot: one word each, never read as
     an option. Every form passes the same checks as a taught one, and each still runs only
     after its own `y`.
   - One exception to "an option that takes a value of its own is never offered"
     (add-option-values): the forms in `agent/src/reviewed.rs`, each checked by a person
     (`cut -d , -f {count} {file}`, `dig -t {record} {host}`), offered when the manual describes
     those options. Their options may only choose, sort or format what is printed, each value is
     a word of its own, and `{record}` (a known DNS record type) and `{unit}` (a service name)
     have a shape the check enforces. A request with a word such a form does not understand gets
     no command from it. Never add one by reading manuals automatically.
   - A program with no manual (or nothing learnable in it) is read from its own `--help`
     (add-help-learning). That runs the program, so it is shown and needs `y`, and it passes the
     check only as exactly `<program> --help`, only for a program that may be learned, only
     while that reading lasts (it is never a saved form). Its forms follow the same rules.
   - A request naming an installed program Cyore has not learned only *offers* to learn it
     (add-device-knowledge): reading the manual needs `y`, saving the forms another `y`, and
     the request then answered is a proposal that needs its own `y`. A request in other words
     (`SkillStore::closest`) only ever proposes an existing learned form; its values are the
     request's other words, and the filled command is checked and shown before the `y`. `device.txt` (what each
     installed program is for) is knowledge only: it allows nothing.
   - Remote shells (`REMOTE_SHELLS`: ssh, telnet, …) may be learned, so a learned form may reach
     the network (an exception to rule 5), but a form names at most one destination and no
     command (what follows would run on the other machine, unchecked), and may not use `-o` or
     `-F` (they can start local programs, e.g. `ProxyCommand`).

14. **Install and Upgrade Verify Before Replacing (add-easy-install):**
   - `install.sh` / `install.ps1` install only an archive whose SHA-256 matches the release's
     `SHA256SUMS.txt`, never need root or admin, and never touch `~/.config/cyore/`.
   - `cyore upgrade` is a command-line subcommand, not a request: it shows what it will download
     and run, and runs the release's installer only after `y`. Cyore never checks for or installs
     updates by itself.

15. **The Language Model Is Local and Only Proposes (add-pretrained-brain):**
   - Qwen runs in `llama-server`, started by `agent/src/qwen/server.rs` with fixed arguments (it is
     not on the allowlist and no request can start it). It listens only on a Unix socket in a
     0700 folder (Windows: 127.0.0.1 with a random key) and stops when idle and at exit.
   - Its grammar allows only catalog and learned command forms; the result is matched to a template
     again, then goes through `safety::check` and `y` like any other. When the router is sure a
     request is out of scope, Qwen may answer a question in words, never with a command.
   - `cyore model install` shows source, size and license, downloads only after `y`, and keeps only
     files whose SHA-256 matches the pinned value. The installers (and `cyore upgrade`, which says
     so before its `y`) run it with `--yes` (add-model-with-install): running them is the yes. They
     leave it out with `--no-model`, on a computer with under 1.5 GB of memory, and after the
     owner once said no or removed it. Without the model, the first interactive start asks once.

16. **No Secrets in the Repo:**
   - Never commit API keys, tokens, or credentials. Training datasets must not contain real secrets,
     hostnames, or personal paths.
