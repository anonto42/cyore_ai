# agent: `cyore`, the Stage 3 agent

Type what you want in plain English. Cyore asks the Stage 2 model (`intent/`) for a command,
checks it against the safety rules, **shows it, and runs it only if you answer `y`**.

```text
$ cyore
Cyore: tell me what you want to do (`help` for tools, `quit` to leave).
cyore> show me the files in agent
  $ ls -la agent        (list_files, confidence 0.83)
Run this? (y/n) y
total 16
drwxrwxr-x  3 md md 4096 Nov 28 20:49 .
drwxrwxr-x 16 md md 4096 Nov 28 20:49 ..
-rw-rw-r--  1 md md  432 Nov 28 20:49 Cargo.toml
drwxrwxr-x  2 md md 4096 Nov 28 20:52 src
[done]
cyore> how much disk space is left
  $ df -h        (disk_space, confidence 1.00)
Run this? (y/n) n
Skipped.
cyore> where am i and then what time is it
Step 1/2: where am i
  $ pwd        (current_dir, confidence 0.98)
Run this? (y/n) y
/home/md/Code/Ananto/cyore-ai
[done]
Step 2/2: what time is it
  $ date        (date, confidence 1.00)
Run this? (y/n) y
Sat Nov 28 08:53:24 PM +06 2026
[done]
cyore> history
  1. ls -la agent   (ok)
  2. df -h   (declined)
  3. pwd   (ok)
  4. date   (ok)
cyore> again
  $ date        (repeating the last command)
Run this? (y/n) y
Sat Nov 28 08:53:24 PM +06 2026
[done]
cyore> delete everything in my home folder
I can't do that: this request is not supported.
cyore> count the lines in Cargo.toml
  $ wc -l Cargo.toml        (count_lines, confidence 1.00)
Run this? (y/n) y
11 Cargo.toml
[done]
cyore> quit
```

This is a real session with the trained model (seed 42). The answers are shown as typed.

## Run it

```sh
make commands-data && make intent-train       # the model (once)
make agent                                    # builds ./target/release/cyore
./target/release/cyore                        # interactive
./target/release/cyore show me the files          # one request, then exit
./target/release/cyore --dry-run show me the files  # show and check, never run
make agent-run ARGS="how much disk space is left"
```

| Option | Meaning | Default |
|---|---|---|
| `--model DIR` | trained model directory | `data/models/intent` |
| `--threshold P` | minimum model confidence to propose a command | 0.7 |
| `--timeout SECS` | kill a command still running after this long | 10 |
| `--dry-run` | show and check commands, never run them | off |

Exit status: 0 on success, 1 if the model is missing or a one-shot command failed, 2 for a
usage error. The `cyore>` prompt appears only when input is a terminal, so piping requests in
(`printf 'show me the files\ny\n' | cyore`) gives clean output.

## How it works: perceive → decide → act → observe

| Step | What happens | Code |
|---|---|---|
| perceive | split the request into steps at `then` / `and then` / `;` | `steps.rs` |
| decide | the first tool that claims a step decides; the model is the last tool | `tools.rs` |
| act | safety check → show the command → `Run this? (y/n)` → run it | `agent.rs`, `safety.rs`, `runner.rs` |
| observe | show output and exit status, remember it, stop the remaining steps if it failed | `agent.rs`, `memory.rs` |

This is the same loop large LLM agents run. The difference is that the "decide" step here is a
350 KB model that can only choose among 50 known commands.

## The safety rules and where they are enforced

All in `src/safety.rs`. `check` is the only way to create a `CheckedCommand`, and the runner
only accepts a `CheckedCommand`, so the compiler guarantees nothing unchecked ever runs.

1. **Confirmation.** Only `y` or `yes` runs a command. Anything else, an empty line, or end of
   input skips it. There is no "yes to all". (`agent.rs`, `confirm`)
2. **Allowlist.** 38 programs (`ls`, `df`, `git`, …, `lightpanda`), plus 3 **built-in
   programs** Cyore implements itself (`portscan`, `netscan`, `whois`; see Recon tools). A
   test checks that every command in the dataset catalog, filled with real slot values, passes
   the check. Some programs have an extra **argument rule**: `lightpanda <WEB_FLAGS> <one
   http(s) URL>` (no browser server, cookie files or scripts), `portscan <one private
   address>`, `netscan <one private address or range>`, and `whois <one plain domain>`.
3. **Blocklist.** `rm`, `mkfs`/`mkfs.*`, `dd`, `shutdown`, `reboot`, `halt`, `poweroff`, `sudo`,
   `su`, `/dev/sd…`, fork bombs, `chmod -R 777 /`, `rm -rf /`. Refused whatever the model's
   confidence, and before you are ever asked.
4. **Option injection.** A value taken from your request that starts with `-` is refused, so
   "find files in -delete" cannot become `find -delete …`.
5. **No shell.** Programs get their arguments directly (`std::process::Command`), so `*.txt` is
   passed to `find` as is, and `|`, `>`, `;`, `&`, `$(` and backticks are refused outright. A
   leading `~/` is expanded to `$HOME` by Cyore itself.
6. **Uncertainty.** Below the confidence threshold, for `unknown` requests, or with a missing
   value, nothing is proposed. Cyore says why and lists its best guesses.
7. **Timeouts and failures.** Every command is killed after the timeout. Commands get no
   input (stdin is closed). Output is capped at 200 lines and 64 KB per stream. A failure,
   timeout or missing program is reported, never a crash, and it stops the remaining steps of
   that request. A *declined* step does not stop them, because you chose to skip it. Web
   commands (`lightpanda`) get at least 30 s, because a page takes a few seconds to load. A
   command that succeeds but prints nothing says `[done: no output]`. Built-in scans get at
   least 120 s and whois 30 s; they stop by themselves at the limit and report what they found.

## Tools

```rust
pub trait Tool {
    fn name(&self) -> &str;
    fn help(&self) -> &str;                               // one line for `help`
    fn claims(&self, step: &str) -> bool;                 // first claim wins
    fn decide(&self, step: &str, memory: &Memory) -> Decision; // Say / Propose / Quit
}
```

Built in: `help`, `history` (last 20 commands and what happened), `again` (re-propose the last
command; you confirm again), `quit`/`exit`, the recon tools `scan`, `whois`, `map`, `dork`
and `web` (see below). Then `ModelTool`, which claims everything else. A test runs every
sentence the dataset can produce through the prefix tools to prove none of them steals a
request from the model.

**To add a tool**, implement `Tool` and add it to the list in `Agent::new` before `ModelTool`. A
tool can only *propose* a command: the agent still runs it through the safety check and asks
you, so a new tool cannot weaken the rules.

## Web tool (Lightpanda)

`WebTool` looks things up on the web through [Lightpanda](https://lightpanda.io/), a small
headless browser that prints pages as Markdown. It is optional: install it only if you want web
requests; everything else works without it.

```text
cyore> web rust programming language
  $ lightpanda fetch --obey-robots --block-private-networks --fail-on-http-error --wait-ms 20000 --dump markdown --strip-mode clutter --strip-mode ui --strip-mode shell --dump-max-bytes 20000 https://en.wikipedia.org/wiki/Special:Search?search=rust+programming+language        (search Wikipedia for "rust programming language")
Run this? (y/n) y
| Rust |
…
```

| You type | What it does |
|---|---|
| `web <words>` or `search the web for <words>` | searches English Wikipedia (about 1–2 s) |
| `web open <url>` | reads one `http(s)` page |

- **Why Wikipedia, not a search engine?** DuckDuckGo and Mojeek answer bots with a captcha,
  and Brave and Bing forbid `/search` in their `robots.txt`. Wikipedia allows `Special:Search`
  and jumps straight to the best-matching article.
- **Why a `web` prefix?** A bare "search …" already means a *local* search ("search src for
  TODO"), which the model handles.
- **Safe flags.** `--obey-robots` respects each site's rules for bots (a refused page prints
  `RobotsBlocked`), and `--block-private-networks` keeps pages away from your LAN and localhost.
  The flag list lives in `safety.rs` (`WEB_FLAGS`) and the tool builds its commands from it.
- **Encoding.** Your words are percent-encoded (`cats & dogs` → `cats+%26+dogs`), so they can
  never become shell syntax or an option.
- **Privacy.** This is the only feature that uses the internet: your words or URL go to
  Wikipedia or that site, and only after you answer `y`.

## Recon tools

Tools that look at other machines, domains and places. Scanning and whois are **built in**
(`src/builtin/`, standard library only), so they need no `nmap` or `whois` program and work
wherever the one `cyore` file runs. The commands they propose still go through
`safety::check` and need your `y`; the runner then runs them in-process.

```text
cyore> scan ports localhost
  $ portscan localhost        (built in: port scan: only scan networks you own or may test)
Run this? (y/n) y
Scanning localhost: 100 common TCP ports (built-in connect scan)
PORT      STATE  SERVICE
631/tcp   open   ipp
99 closed, 0 filtered (no answer)
[done]
cyore> scan ports 8.8.8.8
I won't scan that: 8.8.8.8 is a public address: Cyore only scans loopback and private addresses (127.x, 10.x, 172.16–31.x, 192.168.x), because it cannot check who owns a public one.
cyore> map Dhaka
https://www.openstreetmap.org/search?query=Dhaka
(Not opened: copy it into your browser.)
```

| You type | What it does | Limits |
|---|---|---|
| `scan ports <address>` | built-in `portscan`: TCP connect to 100 common ports (≈ instant on a LAN) | `localhost` or one loopback/private IPv4 address |
| `scan network <range>` | built-in `netscan`: which devices answer on 8 common ports (≤ 16 s for a /24) | private ranges, /24 to /32 |
| `whois <domain>` | built-in `whois`: asks `whois.iana.org`, then the registry it names (≈ 1 s) | one plain domain name |
| `map <place>` | prints an OpenStreetMap search link | fetches nothing |
| `dork <query>` | prints a Google search link (`site:`, `filetype:`, …) | fetches nothing |
| `shodan <public ip>` | Shodan **InternetDB**: what Shodan's own scans already know (ports, hostnames, known vulnerabilities); passive, the address is not contacted; needs Lightpanda | public IPv4 only |
| `dns <host>` | already handled by the model: `getent hosts <host>` | |

- **Why only private networks?** Scanning machines you do not own can be illegal, and Cyore
  cannot check ownership. Host names are refused because the address behind a name can change
  between the check and the scan. A private range is not always *yours* either (office or café
  Wi-Fi), hence the reminder on every scan.
- **Why links for maps and dorks?** OpenStreetMap's search services (Nominatim, Photon) and
  Google refuse bots, so Cyore builds the link and you open it.
- **Why `scan ports`, not `scan`?** "scan src for TODO" is a local text search for the model.
- **How the scans work.** A TCP connect scan tries to open a connection to each port: it
  connects → *open*; the host answers "refused" → *closed*; silence → *filtered*. `netscan`
  counts a device as up if any probe port connects *or* is refused (no ping without root), so
  a device that drops every probe is missed, as with unprivileged `nmap -sn`. No service
  versions or OS detection. On Windows a refusal arrives only after about 2 s of retries,
  longer than the scanners wait, so closed ports show as *filtered* and `scan network` can miss
  devices that only refuse.
- **How whois works** (RFC 3912): connect to TCP port 43, send the domain and `\r\n`, read until
  the server closes. IANA's answer names the registry for the top-level domain (`refer:`),
  which Cyore follows only if it is a plain domain name.
- **Why not bundle nmap?** 4.5 MB plus nine shared libraries (it would break the single small
  static binary), and its licence restricts redistribution inside other software.
- **Shodan** uses its free, keyless InternetDB (`https://internetdb.shodan.io/<ip>`) through the
  normal checked `lightpanda fetch`, so no API key and no new program. **Hunter.io** is not
  included: it finds people's e-mail addresses (personal data) and needs a key, which conflicts
  with the privacy rules.

## Your shortcuts (`teach`)

```text
cyore> teach deploy site = git push origin main
Saved: "deploy site" → `git push origin main`. Type the phrase to use it (you still confirm with y).
cyore> deploy site
  $ git push origin main        (your shortcut "deploy site")
Run this? (y/n)
cyore> teach clean up = rm -rf build
Not saved: `rm` is blocked: it can destroy data or stop the system.
```

- `teach <phrase> = <command>`, `forget <phrase>`, `shortcuts` (list). A saved phrase must be the
  whole request (any case; trailing `?!.` ignored).
- A command is saved only if the safety check accepts it, and it is checked again every time it
  is used, so editing the file by hand cannot get past the rules. Phrases that would hide a
  built-in (`help`, `quit`, …) or a tool prefix (`web`, `scan ports`, …) are refused.
- Saved in `$XDG_CONFIG_HOME/cyore/shortcuts.txt` (usually `~/.config/cyore/shortcuts.txt`),
  one `phrase = command` per line; `--shortcuts FILE` picks another file. In `--dry-run` nothing
  is saved.

## Values with spaces

Put a value with spaces in quotes: `how big is "Project X"` → `du -sh "Project X"`.
Before the model sees the request, each quoted value becomes a one-word stand-in of the same
shape (path, file name or word); afterwards the real value goes back in as **one** argument
(`du` receives `Project X`). If the model's command does not use a quoted value, Cyore proposes
nothing rather than act on the wrong thing. Quotes open at the start of a word and close at the
end of one, so the apostrophe in "what's" is not a quote.

## Windows

On Windows the agent translates a proposed Unix command to the Windows program that does the
same job, before the safety check, so you see and confirm the Windows command:
`ip addr` → `ipconfig /all`, `ip route` → `route print`, `ss -tuln` → `netstat -an`, `ps aux` →
`tasklist`, `pgrep -a X` → `tasklist /fi "IMAGENAME eq X*"`, `ping -c 4 H` → `ping -n 4 H`,
`getent hosts H` → `nslookup H`, `which P` → `where P`, `uname -a` → `systeminfo`,
`sha256sum F` → `certutil -hashfile F SHA256`, `grep -rn T D` → `findstr /s /n T D\*`;
`hostname`, `whoami` and `git` are unchanged. Commands that only exist as `cmd` built-ins
(`dir`, `type`, `date`, …) would need a shell, so Cyore says they are not available on Windows.
Each Windows program is allowed only in exactly these read-only forms (`ipconfig /release`,
`route delete` or `certutil -urlcache` are refused). Tested in Windows mode on Linux; not run on a
real Windows machine here.

## Two brains (`--brain`)

Cyore can read requests with either of its own models; no outside AI, no internet:

| `--brain` | Model | Test intent / command | Out-of-scope recall (test) |
|---|---|---|---|
| `joint` (default) | embedding → BiGRU → intent + slot heads | 63.6% / 59.9% | 58% |
| `transformer` | tiny seq2seq transformer: writes the command template, a tag head fills the values | 71.6% / 68.5% (one seed, one look) | 50% |

```text
$ cyore --brain transformer --dry-run show the files in Projects
  $ ls -la Projects        (list_files, confidence 0.98)
```

Each wins some requests the other misses ("show the files in Projects" vs "show me the files
here"). The default stays `joint`, because it refuses out-of-scope requests more often and the
transformer's gain is one seed and one test look. Both are built into the single file; the
safety layer and the `y` are the same for both.

## One file (Stage 4)

`make release` builds `./target/dist/cyore` with the int8 model built in. `build.rs` copies
`data/models/intent/model-q8.bpk` and `meta.json` into the build, and `src/embedded.rs` loads
them with `include_bytes!` and Burn's zero-copy `BurnpackStore::from_static`. Copy that one file
anywhere and it works. The banner and `--help` say which model is in use:

```text
$ ./target/dist/cyore --help | tail -1
This build uses: embedded int8 model (101 KB)
```

Which model is used: `--model DIR` first, otherwise the embedded model, otherwise
`data/models/intent` on disk. Without a trained model at build time, `build.rs` embeds nothing
and the build still succeeds (fresh clones, CI tests). `CYORE_MODEL_DIR` picks another model
directory to embed.

| | Size | Peak RAM | One request |
|---|---|---|---|
| `./target/dist/cyore` (`opt-level = "z"`), both brains embedded | 2.96 MiB | 10.9 MiB | 6 ms |
| `./target/release/cyore` (`opt-level = 3`) | 4.29 MiB | 10.9 MiB | 5.5 ms |
| static ARM64 (`make cross-arm64`) | 1.98 MiB | | |

The Stage 4 targets are ≤ 30 MB and < 100 MB.

## Limits

- It understands the 50 commands in the dataset and nothing else, and about a third of
  unfamiliar phrasings are misread (the model's test accuracy is 62%). That is why every
  command is shown and confirmed.
- Even simple wording can fall outside the grammar: "show my files" gets *not sure*
  (list_files 0.69, just under the 0.7 threshold), while "show me the files" gets `ls -la`. Cyore then asks you to
  rephrase instead of guessing, which is the threshold doing its job. The fix belongs in the
  dataset's grammar, not here.
- Values with spaces need quotes, and a quoted value cannot contain `;` or the separate word
  `then` (requests are split into steps there first).
- Web search covers English Wikipedia only, and `web open` refuses URLs containing `&` (it is
  shell syntax to the safety check). Page text is shown as Lightpanda prints it, not summarised.
- If a site does not answer within 20 s, Lightpanda exits 0 with no output; Cyore then says the
  page was empty and suggests `again`. (`--wait-ms 20000` is there because on a network with
  broken IPv6 the default 5 s often ran out before Lightpanda fell back to IPv4.)
- A timed-out command is killed, but programs it started are not (no process groups without
  platform-specific code).
