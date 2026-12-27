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

This is a real session with the trained model (seed 42), from before the agent-style screen.
The answers are shown as typed. Today the screen looks different (see
[Shell mode](#shell-mode-typed-commands-cd-and-the-agent-style-screen)): commands are shown as
`● ls -la agent` and output under `⎿`. The examples below keep the old `cyore>` form for short.

## Shell mode: typed commands, `cd` and the agent-style screen

Cyore looks like a coding agent (Claude Code, Codex) and works like a small shell: a welcome
box, an input box, `●` for what Cyore proposes, `⎿` for what the command printed. `cd` moves
around, and a command you type yourself runs exactly as typed. The same safety check and `y`
apply:

```text
╭──────────────────────────────────────────────╮
│ ✻ Cyore v0.7.0                               │
│   Type plain English or a command.           │
│                                              │
│   brain: router (built in) + Qwen (optional) │
│   cwd:   ~/Code/Ananto/cyore-ai              │
│                                              │
│   Nothing runs until you answer y.           │
╰──────────────────────────────────────────────╯

> how much disk space is left
● df -h  (disk_space, confidence 1.00)
  Run this? (y/n) y
  ⎿  Filesystem      Size  Used Avail Use% Mounted on
     /dev/nvme0n1p2  226G  147G   68G  69% /
  ✓ done

> git log --oneline -3
● git log --oneline -3  (typed command)
  Run this? (y/n) y
  ⎿  208271a chore(release): v0.7.0
     …
  ✓ done

> rm -rf x
✗ Refused `rm -rf x`: `rm` is blocked: it can destroy data or stop the system.

────────────────────────────────────────────────
> _
────────────────────────────────────────────────
  cyore · ~/Code/Ananto/cyore-ai · help · quit
```

- **Typed commands.** If a step starts with an allowlisted program in lowercase and reads like a
  command, not English, it skips the model and is proposed exactly as typed: `ls -la`,
  `git log --oneline -5`, `git clone <url>`, `git commit -m "fix the bug"` (a quoted value is
  one argument). Why skip the model? It rewrites everything into one of its 50 templates:
  `git push origin main` came out as `git remote -v` with confidence 1.00. "Reads like English"
  means it ends in `?` or `!`, or has a word like `the`, `is`, `my` or `which` after the program
  (`tools.rs`, `looks_like_command`). A test runs every dataset sentence and proves the rule never
  turns an English request into a *different* program. A step starting with a blocked program
  (`rm`, `sudo`, …) is claimed too, so it is refused by name. Programs not on the allowlist
  (`cp`, `mv`, `cargo`) still go to the model, which cannot run them either.
- **`cd`.** `cd`, `cd ~`, `cd ..`, `cd -` (previous folder, printed), `cd "My Files"`. It runs
  no program, so there is no `y`. A missing folder is reported and stops the rest of the request
  (`cd build then ls` never lists the wrong folder). Cyore keeps the folder itself and starts
  each command in it. It does not change your terminal's folder, so after `quit` you are where you
  started.
- **The screen** (`ui.rs`). At a terminal, the input box (a rule, `> `, a rule) is drawn first,
  with a status line under it: `cyore`, the folder (home as `~`), and `took 4s` when the last
  request's commands ran 2 s or longer (your time answering `y` does not count). Then the cursor
  moves back up to `> ` (ANSI "cursor up"). After Enter the box is wiped and replaced by
  `> your request`, so the scrollback reads like a conversation. The width comes from the terminal
  (`TIOCGWINSZ` through `libc`, else `$COLUMNS`, else 80). Coloured unless `NO_COLOR` is set.
  When input is piped there is no box, no banner, no colour and no cursor movement, just the
  `●`/`⎿` lines.
- **Paths and `cyore` itself.** A step starting with a program path (`./target/dist/cyore`,
  `/usr/bin/ls`) is always treated as typed, so the safety check refuses it by name; the model
  once turned `./target/dist/cyore` into `mkdir -p ./target/dist/cyore`. Typing `cyore` inside
  Cyore says you are already in it.
- **One-shot.** Everything after the first request word belongs to the request, so options pass
  through: `cyore git log --oneline -5`, `cyore ls -h`. Cyore's own options go first.
- **Claude Code-style screen** (claude-code-style-ui), at a terminal: a short welcome box; each
  action as a named tool call (`● Shell(df -h)`, `Web(url)`, `Scan(…)`, `Whois(…)`, `Save(…)`)
  with what it does and why; a **permission box** with a menu (`❯ 1. Yes / 2. Explain it first /
  3. No`: ↑/↓ and Enter, a number, `y`/`n`, Esc = No; no "don't ask again"); a spinner
  `✻ Working… (Ns · esc to stop)` until output arrives, and **Esc stops** a running process;
  output over 12 lines folded to 10 and `… +N lines (ctrl+o or /output to see all)` (**Ctrl-O** on an empty line shows it all); **colour-highlighted
  commands** (program, options, values) and **Markdown research reports** (headings, bullets,
  emphasis); slash commands `/help /status /theme /clear /history /output /shortcuts /update /exit`
  with a **live menu** under the box and **Tab completion** as you type `/`; a rounded input box
  with `? for shortcuts` and the folder and branch in the footer (`cyore --brain` picks the
  brains at start); `/theme <name>` changes the accent colour (cyan, green,
  blue, magenta, yellow, red). Piped input keeps plain lines and the one-line question. Cyore
  keeps its own name and colours.
- **Full-screen viewport** (add-fullscreen-viewport, `screen.rs` + `frame.rs`, at a terminal on
  Unix): Cyore runs on the **alternate screen**, laid out like a terminal coding agent with no
  outer border — a welcome header at the top (a small `>_` logo beside the name, version, brain
  and folder), the conversation in a scrollable region under it, and the **`❯` input line pinned
  at the bottom** between two rules, with the status line (`? for shortcuts` on the left, folder
  and git branch on the right) under it — so the
  conversation never flows into your terminal's scrollback and the real terminal is restored
  untouched on quit. The conversation is kept in an in-memory buffer and only a window of it is
  drawn; **PageUp/PageDown**, **Ctrl-Up/Ctrl-Down** and the **mouse wheel** scroll it, and new
  output snaps the view back to the newest line. Resizing the terminal redraws at once (the
  window-resize signal wakes the input). Under the input, typing `/` lists the matching commands
  with what each does; Tab's choices and the Ctrl-R search show there too. A long request wraps
  onto more input rows (up to six, then it scrolls with the cursor). The permission menu (Yes /
  Explain it first / No) takes the input area's place while it asks; `✻ Working… (esc to stop)`
  sits just above the input while a command runs, and Esc (or Ctrl-C) stops it — a mouse-wheel
  scroll does not. Long output folds as it does elsewhere (Ctrl-O shows it all). The frame fits
  any window, down to a couple of rows: rows are given up from the top (the conversation, then the
  hint row) and the status line goes before the input, which is always the last row left. When
  input or output is not
  a terminal, none of this runs and the output stays plain streamed lines.
- **Update from GitHub** (add-fullscreen-viewport): at startup a background thread checks GitHub
  **once** for a newer release (silent on failure, no personal data sent, never for a source
  build). When one is newer than the running build, `v<version> ⬆ /update` appears **just above
  the input line**, at the right (with `↓ PgDn for newer` beside it while you are scrolled back). Type **`update`** (or **`/update`**) to run the same checked, confirmed
  upgrade as `cyore upgrade`, answered in the input box.
- **Keys** (`editor.rs`, at a terminal on Unix): ↑ ↓ earlier requests (the last 500 are kept
  in `~/.config/cyore/history`, readable only by you; `quit` is not saved), **Ctrl-R** searches
  them, ← → Home End, Tab completes file and folder names or a `/command` (choices show under the
  box), Ctrl-A/E, Ctrl-U/K/W, Ctrl-C
  clears the line, Ctrl-D on an empty line quits, Ctrl-O on an empty line shows the last output in
  full, PageUp/PageDown and Ctrl-Up/Ctrl-Down scroll the
  conversation. The terminal is in raw mode only while you type
  (restored before any command runs).
- **Ctrl+G in your own shell** (`--suggest`, `--shell-init zsh|bash`): add
  `eval "$(cyore --shell-init zsh)"` to `~/.zshrc` (or `bash` to `~/.bashrc`). Type a request at
  your normal prompt and press Ctrl+G: the line becomes the checked command (`ls -la agent`),
  quoted for the shell (`find docs -name '*.md'`), to edit or run with Enter. A refusal or "not
  sure" is shown under the prompt instead. Cyore runs nothing here; built-ins (scans, whois)
  are only available inside cyore.
- **Explain before you run** (`explain.rs`): answer `?` at "Run this? (y/n, ? explains)", or
  type `explain ls -la` / "what does df -h do", to see each part of the command explained from
  a built-in table of every allowed program and its usual options. Nothing runs.
- **Follow-ups** (Cyore's own memory, no AI): "now the same for docs", "what about src?",
  "again for ~/Downloads" propose the last command with the new value in the slot that fits (a
  file name in `file`, otherwise `dir`, or the only one); for a typed command, its last argument.
  Greetings and thanks get a short answer and never become a command.
  Option follow-ups (`RefineTool`): "sort it by size|time|name", "show more|fewer", "show 50
  lines", "only the big ones" (→ `find <dir> -type f -size +100M`), "with hidden files",
  "reverse it", "do it recursively" change the last command's options (`ls`, `head`/`tail -n`,
  `git log -n`, `ping -c`). Only phrases that refer to the last result are claimed ("sort by
  size" alone still goes to the model).
- **Mistakes** (like thefuck, but it only proposes): a mistyped program name is read as the
  allowed program one edit away (`gti status` → `git status`, `sl` → `ls`), only when the letters
  are swapped or the rest looks like a command (an option, a path, a real subcommand), with the
  same first letter and 3+ letters, so English stays English ("get cpu info", "is google.com
  up"). After a command fails on a wrong file or folder name, `fix` proposes it with the one
  close name that exists (`cat Cargo.tml` → `cat Cargo.toml`).
- **Save the last output** (`save it to report.txt`, `save the report as notes.md`, or "… and
  save it to x.txt" in the same request, which becomes its own step): Cyore writes what the last
  command printed (a report, a listing) to a new file itself. It shows "save N line(s) to …" and
  needs `y`; a file that exists is never overwritten (`create_new`), and `/` and system folders
  are refused.
- **Filter the last output** (`filter <word>`, `| grep <word>`, `filter -v <word>`): the lines
  of the last command's output with (or without) the word, ignoring case. Nothing runs.
- **Git branch** in the status line (`on main`), read from `.git/HEAD` without starting git.
- **Live output.** Lines appear as the command writes them, so `git clone` or `ping` show
  progress (`Runner::run_live`); built-ins and web pages are shown when they finish.
- **Git and the network.** `git` has no argument rule, so `git clone/fetch/pull/push` work.
  They get at least 300 s instead of the 10 s default. Commands get no input, so a password or
  passphrase prompt may hang until the timeout: use an SSH agent or a credential helper.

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
| perceive | split the request into steps at `then` / `and then` / `;`, then into tasks (below) | `steps.rs`, `agent.rs` |
| decide | the first tool that claims a step decides; the model is the last tool | `tools.rs` |
| act | safety check → show the command → `Run this? (y/n)` → run it | `agent.rs`, `safety.rs`, `runner.rs` |
| observe | show output and exit status, remember it, stop the remaining steps if it failed | `agent.rs`, `memory.rs` |

This is the same loop large LLM agents run. The difference is that the "decide" step here is a
350 KB model that can only choose among 79 known commands.

## The safety rules and where they are enforced

All in `src/safety.rs`. `check` is the only way to create a `CheckedCommand`, and the runner
only accepts a `CheckedCommand`, so the compiler guarantees nothing unchecked ever runs.

1. **Confirmation.** Only `y` or `yes` runs a command. Anything else, an empty line, or end of
   input skips it. There is no "yes to all". (`agent.rs`, `confirm`)
2. **Allowlist.** 41 programs (`ls`, `df`, `git`, `cp`, `mv`, `cargo`, …, `lightpanda`), plus 4 **built-in
   programs** Cyore implements itself (`portscan`, `netscan`, `whois`, `beewave`; see Recon tools and
   Devices). A
   test checks that every command in the dataset catalog, filled with real slot values, passes
   the check. Some programs have an extra **argument rule**: `lightpanda <WEB_FLAGS> <one
   http(s) URL>` (no browser server, cookie files or scripts), `portscan <one private
   address>`, `netscan <one private address or range>`, `whois <one plain domain or IPv4>`,
   `beewave [one /dev/ttyACM* or /dev/ttyUSB* device]` (read-only serial snapshot, default
   `/dev/ttyACM0`; see Devices),
   `cp`/`mv` (options `-r -R -p -v -n` only, never `/` or a system folder, and Cyore adds
   `-n -v` so nothing is overwritten and what moved is listed), and `cargo` (build, check,
   test, run, fmt, clippy, doc, tree, new, init, bench, metadata, version; not install,
   publish, clean or update). Cargo gets 10 minutes, cp/mv 5.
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

Built in: `help`, `cd`, typed commands (see Shell mode), `history` (last 20 commands and what happened), `again` (re-propose the last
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
| `give me a report about black holes`, `search about "rust" and give me a report`, `write a report on X`, `research X` | a **report** built from web search results (DuckDuckGo by default): a summary and the top results' facts, made by Cyore's own code (no AI). `… from wikipedia` instead builds the fuller report from the Wikipedia article (`webtext::make_report`: the article's first and most important sentences, info-box facts, section headings, and a **"Read more"** list) |
| questions about the world: `who was Napoleon`, `tell me about black holes`, `what is the capital of France` | the same search, when the subject starts with a word the model never saw or the model has no command; "what is the date" or "what is in src" stay local (a test checks every dataset sentence). "what is python" gives `pgrep` (python is a program name it knows): say `web python` |
| plain English with a web word: `search rust on the web`, `look up Alan Turing online`, `search wikipedia for X`, `google X` | the same search (a search verb + web, internet, online, wikipedia or google; naming "wikipedia" uses Wikipedia; without a web word, "search src for TODO" stays a local search) |
| `web open <url>` | reads one `http(s)` page (Lightpanda) |

### Web search (`websearch.rs`)

Search works out of the box, with **no setup and no browser**: `web <words>`,
`search the web for <words>` and `research X` call a search API with `curl` and show the top results
(title, link, snippet) or, for a research request, a short report built from them. The built-in
default is **DuckDuckGo's Instant Answer API** — free, no key, nothing to install — which answers
well-known (encyclopedic) topics. When it has no answer, Cyore reads **DuckDuckGo's plain results
page** (`lite.duckduckgo.com`, robots.txt `Allow: /`) for real web results, after the same `y`.

### Research the way you ask (`research.rs`)

| You type | Cyore does |
|---|---|
| `web serch about the IELTS`, `reserch tmux` | fixes the verb, searches `IELTS` / `tmux` (no filler words in the query) |
| `research the tmux tool that you have to use …` | researches `tmux` (a clause addressed to Cyore is not the topic) |
| `research about this 'https://sohidul.site/'`, `what is on example.com`, `summarize <url>` | reads **that page** and reports on it (`lightpanda`, needs `y`) |
| `open 2`, `read the first result` | reads result 2 / 1 of the last search as a report |
| `make a note about tmux after web search`, `research rust and make a note` | two steps: research, then `remember <topic>` |
| `make a note about tmux` | saves the last answer if it is about tmux, else researches first |
| `learn about black holes` | research; `learn about tmux so you can operate it` → `learn tmux` |
| `compare rust and go`, `difference between tcp and udp`, `python vs js` | researches `X vs Y` (files are still compared with `diff`) |
| `search tmux on github` (stack overflow, reddit, youtube, crates.io, docs.rs, arxiv, …) | a search limited to that site |
| `latest news about rust`, `what's new in python` | a search for its news |
| `show the folder structure`, `folderstacter like tree`, `project layout of src` | `folders [dir]`: a built-in tree, two levels deep, hidden and build folders left closed |
| `how many packages are installed`, `what tools are on my system` | `packages`: installed software per package manager (dpkg, pacman, apk, snap, flatpak, Homebrew, cargo, pipx, npm) and the programs on `PATH` |

Every one of these is a rule in front of the model, tested never to take a sentence of the command
dataset from its own intent.

To search the **whole internet** (general, current or person queries, which DuckDuckGo leaves
empty), point Cyore at a search API you have a key for by setting two environment variables; then
search queries that instead.

```sh
# SerpAPI (free tier, key in the URL); {query} and {key} are filled in by Cyore.
export CYORE_SEARCH_URL='https://serpapi.com/search.json?engine=google&api_key={key}&q={query}'
export CYORE_SEARCH_KEY='your-key'
# A header-key provider (e.g. Brave) instead:
# export CYORE_SEARCH_URL='https://api.search.brave.com/res/v1/web/search?q={query}'
# export CYORE_SEARCH_HEADER='X-Subscription-Token: {key}'
```

**Free options (no paid engine).** The default (DuckDuckGo) is already free and keyless, but only
encyclopedic. There is no free, comprehensive, zero-setup *whole-web* API — the open engines block
bots — but two genuinely free whole-web routes work with the same config, because Cyore fetches with
`curl` (so it can reach `localhost` and send a header):

```sh
# DuckDuckGo Instant Answer — this is the built-in default, so you need set nothing for it. Shown
# here only for completeness. Free, no key; answers well-known encyclopedic topics (a summary +
# official links), empty for general, current or person queries (its real web results are CAPTCHA'd).
# export CYORE_SEARCH_URL='https://api.duckduckgo.com/?q={query}&format=json&no_html=1&skip_disambig=1'

# Self-hosted SearXNG — free, no key, aggregates Google/Bing/… (most complete). Run it with Docker,
# enable JSON output (add 'json' under `search: formats:` and set `server: limiter: false`), then:
export CYORE_SEARCH_URL='http://127.0.0.1:8080/search?format=json&q={query}'

# Marginalia — free, independent index of the non-commercial web. Email
# contact@marginalia-search.com for a free non-commercial key (the shared 'public' key is usually
# rate-limited). The key goes in a header:
export CYORE_SEARCH_URL='https://api2.marginalia-search.com/search?query={query}'
export CYORE_SEARCH_HEADER='API-Key: {key}'
export CYORE_SEARCH_KEY='your-free-key'
```

- **Fetched with `curl`, not Lightpanda.** A search API `Disallow`s crawlers in `robots.txt`, and
  Lightpanda obeys robots; but an authorized client holding your key is not a crawler, so the search
  is fetched directly with `curl` (as `cyore upgrade` already does for GitHub). Only the one host in
  the template is contacted. The JSON is parsed tolerantly (it finds the result array across
  providers: `organic_results`, `results`, `web.results`, `items`, …), so SerpAPI, a self-hosted
  SearXNG with `format=json`, Brave and others all fit by their own template.
- **Human-in-the-loop and privacy.** Every search is shown as `● Search("<query>") · via <host>`
  and asks `y` before any network call; `--dry-run` fetches nothing. Your **query and key go to that
  provider**. The **key is never shown or saved** — it is masked in the shown command, in history,
  and in errors. `/status` and `help web` say whether web search is on and where it points.
- **Default and fallbacks.** With the variables unset, search uses the built-in DuckDuckGo default
  (only `api.duckduckgo.com` contacted). `web wikipedia <words>` always uses Wikipedia (via
  Lightpanda) even when a backend is configured.

- **Why DuckDuckGo by default, not a full search engine?** DuckDuckGo's Instant Answer API is the
  one whole-engine endpoint that is **keyless and reachable with `curl`** — no signup, nothing to
  install, so search works on a fresh install. Its tradeoff is coverage: encyclopedic topics only.
  The general engines block anonymous bots (DuckDuckGo/Mojeek captcha, SearXNG verification wall,
  Marginalia and the search APIs `Disallow` `/search`), so a keyless *whole-web* default is
  impossible — hence the opt-in key or self-hosted SearXNG above. Wikipedia (via Lightpanda) remains
  for `web wikipedia <words>` and `web open <url>`.
- **Why a `web` prefix?** A bare "search …" already means a *local* search ("search src for
  TODO"), which the model handles.
- **Safe flags.** `--obey-robots` respects each site's rules for bots (a refused page prints
  `RobotsBlocked`), and `--block-private-networks` keeps pages away from your LAN and localhost.
  The flag list lives in `safety.rs` (`WEB_FLAGS`) and the tool builds its commands from it.
- **Encoding.** Your words are percent-encoded (`cats & dogs` → `cats+%26+dogs`), so they can
  never become shell syntax or an option.
- **Privacy.** This is the only feature that uses the internet: your words or URL go to
  Wikipedia or that site, and only after you answer `y`.

## Help topics

`help` shows an overview; `help <topic>` explains one feature in detail (what it does, how it
works, which program does the work, examples, limits, what to do when it fails): tools,
requests, commands, scan, shodan, web, whois, map, dork, shortcuts, history, brains, safety.
Questions work too: "how do I scan ports?", "what can I do with shodan?" (`help.rs`; a test proves
no dataset sentence is mistaken for a help question). Web pages and Shodan answers are shown as
clean text (`webtext.rs`): only what is shown changes, never what runs.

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
| `scan ports <address> [ports]` | built-in `portscan`: TCP connect to 100 common ports, or the ports you list (`22,80,8000-8100`, `addr:22`; also `scan port`, `scan <address>`, `portscan`) | `localhost` or one loopback/private IPv4 address; at most 1,024 ports |
| `scan network [range]` | built-in `netscan`: which devices answer on 8 common ports (≤ 16 s for a /24); without a range, this machine's own /24 (found without sending anything) | private ranges, /24 to /32 |
| `whois <domain or IP>` | built-in `whois`: asks `whois.iana.org`, then the registry it names (`.uk` → whois.nic.uk when IANA names none); links and `www.` are reduced to the domain; terms of use cut | one plain domain name or IPv4 address |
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

## Devices

Cyore can run on a small Linux host (an aarch64 tablet, say) with other hardware plugged in. It
knows two things about them, and only those:

- **Describe them.** "what is beewave", "what is the zt9101 dongle", "what is the walpad" are
  answered from Cyore's own built-in table (`DEVICES` in `help.rs`), before the model, running
  nothing. Each answer states what Cyore will and will not do with the device.
- **Read BeeWave's serial log.** `beewave` reads a **read-only** snapshot of a BeeWave board's
  serial **debug log** (`/dev/ttyACM0` by default, or a `/dev/ttyACM*` / `/dev/ttyUSB*` device you
  name). It is a built-in like the scanners: shown, needs `y`, bounded by a byte cap and a few
  seconds, and it **never writes** to the device. Note: BeeWave's actual Wi-Fi/BLE *telemetry* is
  binary frames sent over Bluetooth LE to its companion PWA, not over USB serial — Cyore does not
  decode that (it is not a Bluetooth client). This command is for watching a plugged-in board's log.

What Cyore does **not** do: it does not drive the **ZT9101** dongle's monitor mode, injection,
deauth, handshake capture or cracking — those are attacks on other people's networks, which Cyore
refuses by design (safety rule 11). It describes the dongle and declines to run those. Driver
bring-up tools (`iw`, `wpa_supplicant`, `insmod`) are not on the allowlist either; a dongle used
as a normal Wi-Fi adapter is managed by the host's own system, not by Cyore.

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

- `teach <phrase> = <command>`, `forget <phrase>`, `shortcuts` (list).
- Values: `teach backup {file} = cp {file} backup/`, then `backup notes.txt` proposes
  `cp -n -v notes.txt backup/`. Each `{name}` stands for one word of the request (or a quoted
  value with spaces) and becomes a slot, so a value starting with `-` is refused. The phrase
  needs a fixed word besides its placeholders, and the command may only use the phrase's ones.
  An exact phrase wins over one with placeholders; among those, the one with most fixed words. A saved phrase must be the
  whole request (any case; trailing `?!.` ignored).
- A command is saved only if the safety check accepts it, and it is checked again every time it
  is used, so editing the file by hand cannot get past the rules. Phrases that would hide a
  built-in (`help`, `quit`, …) or a tool prefix (`web`, `scan ports`, …) are refused.
- Saved in `$XDG_CONFIG_HOME/cyore/shortcuts.txt` (usually `~/.config/cyore/shortcuts.txt`),
  one `phrase = command` per line; `--shortcuts FILE` picks another file. In `--dry-run` nothing
  is saved.

## Teaching Cyore a new tool (`learn`)

Cyore's model only knows the commands it was trained on, and Cyore never widens its own
allowlist. To add a tool, you teach it:

```text
cyore> learn ssh
  $ lightpanda … https://www.openssh.com/   (its official site, from the openssh-client package)
Run this? (y/n) y
  … a short report from the OpenSSH site …
ssh is installed at /usr/bin/ssh.
I'm ready to learn ssh. Teach me the ways you use it, one at a time, …
cyore> teach ssh version = ssh -V
Learned for ssh: "ssh version" → `ssh -V`. Type the phrase to use it (you still confirm with y).
cyore> teach ssh settings for {host} = ssh -G {host}
cyore> ssh settings for myserver
  $ ssh -G myserver             (learned ssh: "ssh settings for {host}")
Run this? (y/n)
cyore> teach run uptime on {host} = ssh {host} uptime
Not saved: a ssh form may name one destination and no command: …
```

- `learn <tool>` (also `learn the tool X`, `learn to use X`, `learn how to use X`), `learned`
  (list), `unlearn <tool>`.
- **Reading the original source (add-official-sources).** A program is read about at its own
  site, not on Wikipedia: `learn X`, "what is X" and "research X" (X a program) open the homepage
  its package names (dpkg's `Homepage:`, pacman's `%URL%`, read from their records on disk), as a
  report (shown, needs `y`): tmux → its GitHub wiki, jq → jqlang.github.io/jq. With no package
  homepage, a web search (DuckDuckGo by default) for "X official site", and Cyore points at the
  most likely original (`github.com/<owner>/X`, or a site named after X; never one that calls
  itself unofficial), and proposes reading it straight away. Not Google: its robots.txt forbids
  `/search`.
  - **Deeper:** pages are read whole (up to 512 KB, was 200 lines), and after the official page
    Cyore reads up to 3 documentation pages it links to (same site, or same repository on a code
    host; "getting started", "features", "docs", "manual", "FAQ", wiki pages, best first; never
    downloads, releases, pictures or other sites). tmux: its wiki, then Getting Started and the
    FAQ. The official page needs its `y`; the documentation pages are shown together, each as
    the exact command, under one `Read these 2 pages? (y/n)` (safety rule 1's only list). All of
    it is one note (`recall tmux`).
- **Learning from the manual (add-self-learning).** After that report, an installed
  tool's manual is read (`man -P cat <tool>`, shown, needs `y`; read whole, not printed). Its
  subcommands are listed with their first sentence, and **one more `y` saves them all**. `learn
  the tmux commands` (or "learn about the tmux commands") skips the report. For tmux 3.5a: 4,130
  lines read, 52 commands learned, 37 left out because they kill, delete, send keys, run other
  programs or change settings. Each is then asked as its words (`tmux list sessions`), its short
  name (`tmux ls`) or typed (`tmux list-sessions`), and runs after `y` like every command.
  Only commands with no values are learned this way; full-screen ones (`tmux attach`) need a real
  terminal, so they fail inside Cyore. Rewordings ("show my tmux sessions") work after the next
  `make release`. A manual Cyore cannot read into commands (ssh's has none) leaves teaching by
  hand, as below.
- **Knowing the whole device (add-device-knowledge).** `learn all the commands on this device`
  runs one command, `man -s 1,8 -k .` (shown, needs `y`), and keeps every installed program with
  its one-line purpose in `device.txt` (next to `skills.txt`): 2,292 programs on the laptop it
  was tried on. Then:
  - `which tool can convert images` lists the best fits (rare words count most) and says what
    Cyore can do with each (run it already, learned, or `learn <tool>`).
  - A request naming an installed tool Cyore hasn't learned ("show my tmux sessions") offers to
    read its manual, saves what it finds after `y`, then answers the request (another `y`).
    Before, the model guessed (`last -n 20`). Words of the catalog ("top", "free") are never
    taken as tool names.
  - A learned tool is understood in your own words at once, no retraining: "show my tmux
    sessions" → `tmux list-sessions`, "start a new tmux window" → `tmux new-window` (verbs are
    matched through a few synonyms: show → list, open → new). When several fit, Cyore asks.
  - Research ("research jq", "what is tmux") is kept in the notebook (`recall jq`); when the
    topic is an installed tool not yet learned, Cyore offers to learn it from its manual.
  - "what is jq": a question about a program installed here that Cyore does not run goes to
    research (before, the model guessed `pgrep -a jq`), and then comes the offer to learn it.
  - Each command learned from a manual also keeps what the manual says it does as a phrase
    ("tmux list all clients attached to the server"), so "which clients are attached to tmux"
    finds `tmux list-clients`.
  - **Training:** `make release` turns learned commands into router intents (one per command,
    all its phrases). Tried with tmux's 52: dev unchanged (91.2% command with and without
    them), and the router then reads rewordings itself: "split the tmux window" →
    `tmux split-window` (0.98), "can you show the tmux key bindings" → `tmux list-keys` (0.99).
- **Learning options (add-option-learning).** Most programs have options, not subcommands.
  The manual's options that take no value of their own become forms, with the values the
  SYNOPSIS names (`jq [options...] filter [files...]` → `{text}`, `{file}`): "jq raw output
  .name in data.json" → `jq -r .name data.json`. Your own words work if they name the tool
  (the other words are the values, in order), and so does the command itself (`jq -c . data.json`).
  Never offered: options that take a value, options that delete, force, overwrite or change
  files in place, and any option of a program that runs code it is given (sed, awk, nice,
  tmux: they get only `version`/`help`). On this machine, of 2,190 programs with manuals:
  415 are now learnable through options and 46 through subcommands, 629 only `version`/`help`,
  and 1,100 not at all (mostly old converters and programs that take values Cyore has no name for).
  For a program in the last two groups (gzip: its operand is a "name"), the device list still
  tells Cyore what it is for, and its forms are taught by hand (`teach`).
- **Learning from `--help` (add-help-learning): tools you make yourself.** A program with no
  manual, or nothing learnable in it, is read from its own `--help` (shown, needs `y`: it runs
  the program). clap's layout (`Usage:`, `Commands:`, `Options:`) and GNU's are read by the
  same rules as a manual. So a Rust tool you write with clap is learnable: `cargo install
  --path .` puts it on your PATH, then ask for something with it.

  ```text
  cyore> linecount words in notes.txt
  linecount is installed here, but I haven't learned its commands yet. …
    $ man -P cat linecount          (y) → linecount has no manual here. …
    $ linecount --help              (y) → found 4 commands: linecount words {file} → linecount -w {file} …
  Learn these 4 linecount commands? (y/n) y
    $ linecount -w notes.txt        (y) → 3
  ```
- A learned program runs **only in the forms you taught**, each shown and confirmed with `y`
  (`ssh -v` is refused when only `ssh -V` was taught). Every other safety rule still applies.
- Some programs can never be learned, because even a fixed form hands control to something
  Cyore cannot check: shells, interpreters (python, node, …), `sudo`, `env`, `xargs`, package
  managers, `make`, `systemctl`, `crontab`, debuggers. For ssh, a form may not run a command on
  the other machine, or use `-o`/`-F`.
- Saved in `skills.txt` next to `shortcuts.txt` (`--skills FILE` picks another); nothing is saved
  in `--dry-run`.
- **Training:** `make release` (and `make commands-data`) reads that file when it exists and turns
  each command into training sentences (`learned_<tool>_<n>`, all phrases for one command in one
  intent), so the next model also understands
  rewordings ("please ssh settings for github.com"). Name values after the dataset's slots
  (`{file}`, `{dir}`, `{host}`, `{text}`, `{pattern}`, `{program}`, `{process}`) or the form is
  used only as an exact phrase, not for training. `SKILLS=` turns this off.

## Several tasks in one sentence (add-multi-task)

```
cyore> show disk space, show memory and who am i
Plan: 3 steps — show disk space · show memory · who am i
▸ Step 1/3: show disk space        → df -h     (y)
▸ Step 2/3: show memory            → free -h   (n: skipped, the rest go on)
▸ Step 3/3: who am i               → whoami    (y)
Summary: 2 ran, 1 skipped.
```

- Besides `then` and `;`, a request is split into tasks at `and`, `also`, `plus`, `after that`
  and commas, and at the numbers of a list (`1. show the date 2. show uptime`). A leading
  `first` is dropped.
- A split at `and` or a comma happens only when every part is a request on its own that Cyore is
  sure of (the router answers it, or a built-in tool claims it), and only for a request that
  would go to the model as a whole. "search for cats and dogs" stays one request ("dogs" is not
  one). Before, "show disk space and list the files" ran only `df -h`: the router picked one
  task and dropped the other.
- Each task is a step: shown, checked and confirmed on its own; one that fails stops the rest.
  At most 6 tasks a sentence. Several steps start with the plan and end with a summary
  (ran, answered, skipped, failed, not run).

## From "do you know tmux" to automating it (add-tool-flow)

```
cyore> do you know tmux
  Not yet, but I can learn it: I read about it first, then its manual.
  Web(https://github.com/tmux/tmux/wiki)  (y)   … 2 documentation pages (one y) … man -P cat tmux (y)
  Learn these 87 tmux commands? (y)
cyore> start a new tmux session named work     → tmux new-session -d -s work   (y)
cyore> create a new tmux window in work        → tmux new-window -t work       (y)
cyore> does the tmux session work exist        → tmux has-session -t work      (y)
cyore> start a new tmux session named dev, create a new tmux window in dev and show the tmux windows in dev
  Plan: 3 steps — …                            (three commands, each y)
cyore> teach open project {text} = start a new tmux session named {text}, then show the tmux windows in {text}
cyore> open project web                        → both steps for `web`, each y
```

- **Asking:** "do you know X", "can you use X", "have you learned X" (X installed or learned):
  yes with a few of its commands, or "not yet" and the learn flow (official site, documentation
  pages, manual), each step shown and confirmed.
- **Learning with values:** from a subcommand's synopsis in the manual, a target
  (`[-t target-session]` → `tmux list windows {text}` → `-t {text}`) and a name the
  description gives ("Create a new session with name session-name" → `tmux new session named
  {text}` → `-s {text}`). Cyore runs programs without a terminal, so a subcommand "attached to
  the current terminal unless -d is given" is learned with `-d`, and one whose output goes to
  stdout only "if -p is given" with `-p`. Up to 120 forms a manual (tmux: 87).
- **Own words:** each phrase word counts once, and among equal fits the form that uses the
  request's value wins ("show the tmux windows in work" → `list-windows -t work`); "exist"
  reads as "has".
- **Automating:** several tasks in one sentence (split also when the learned-tool matcher fits
  several forms for the whole sentence), the to-do list (`do my todo list`), and routines.
- **Routines** (add-routines): `teach <phrase> = <request>, then <request>` (or commas, `;`)
  saves the requests in `shortcuts.txt` as `phrase = do: …`. Saying the phrase runs its steps,
  each decided, checked and confirmed when it runs (nothing is checked at teach time: a step
  that would be refused is refused then). `{values}` fill every step.
- **Several values:** "show the size of src, docs and target", "count the lines in a.txt,
  b.txt and c.txt": one step per value, when each is a request Cyore is sure of.
- `send-keys` is never learned by itself (it types into a shell: "send" is risky); teach it by
  hand if you want it.

## From "what is ripgrep" to using it (add-tool-cards)

```
cyore> what is ripgrep                    reads its site (y), then its manual (y), learns (y)
cyore> what does rg -i do                 -i, --ignore-case: … (from the manual; runs nothing)
cyore> which rg option shows line numbers
cyore> do a fast search with regex for T.DO in src
  `rg T.DO src`  … y …
```

- A package name is read as its program (`ripgrep` installs `rg`; Debian and Ubuntu packages).
- What the manual says about the tool and each option is kept in `tools.json` next to
  `skills.txt`, also for options Cyore never runs. It is text to show: only learned forms run.
- Options with a value come only from a short list checked by hand (`src/reviewed.rs`,
  add-option-values): "the first column of people.csv with cut" → `cut -d , -f 1 people.csv`, "the
  mail servers of example.com with dig" → `dig -t MX example.com`, "only errors with journalctl"
  → `journalctl -p err`. A tool learned before this needs `learn <tool>` once more.
- When a learned command does nothing with some of your words, Cyore says so before the `y`:
  "get the mail servers of example.com with dig" → `dig example.com`, "it does nothing for: mail,
  server" (add-everyday-tools).
- A request for a fast or regular-expression search uses a learned program that searches files,
  named or not. "search for TODO in src" stays with `grep`.

## Using learned tools in your own words (improve-learned-tool-use, add-value-learning, add-command-pages, improve-manual-reading, add-reading-modes)

Tried on 31 programs with 71 everyday requests (2026-12-18), commands proposed went from 12
to 36:

```
cyore> sort notes.txt numerically with sort           → sort -n notes.txt
cyore> count from 1 to 10 with seq                    → seq 1 10
cyore> download https://example.com with curl         → curl https://example.com
cyore> search for hello with ripgrep                  → rg hello        (the ripgrep package installs rg)
cyore> list docker containers                         → docker container ls
cyore> list my pull requests with gh                  → gh pr list
cyore> compress notes.txt with gzip                   → I learned only 1 gzip command: … I won't guess another program.
cyore> dump a.txt as hex with od                      → od -x a.txt
cyore> wrap notes.txt at 20 columns with fold         → fold -w 20 notes.txt
cyore> list the files in archive.tar with tar         → tar -t -f archive.tar
cyore> make a tar archive of src                      → I learned only 3 tar commands: … I won't guess another program.
```

A second round (2026-12-20, 67 programs, 140 requests) took proposed commands from 63 to 70.

- **A named tool is kept:** a request that names a learned tool never runs a different
  program; when none of its learned commands fits, Cyore says which it learned and how to
  `teach` another.
- **Matching:** plain stems and synonyms ("numerically" = numeric, "backwards" = reverse,
  "without" = invert); a word said exactly as the phrase says it (singular or plural alike)
  counts more than a synonym; file names are values, not words to match; a phrase about files
  does not fit a request about lines.
- **Values:** `{count}` (digits only) and `{url}` (one http(s) address), checked on every run.
  Options whose value is a number are learned (`shuf -n {count} {file}`); options taking any
  other value are not (it could be a file to write or a program to run). A program's own form
  (`base64 {file}`, `curl {url}`) only when its NAME line says it prints, shows, lists or
  searches (or its description's first sentence does: factor, shuf): xz's would compress and
  delete the file. wget gets no value forms (all download). A number or file you give must be
  used: "show the last 20 journal lines" is `journalctl -n 20`, and a form that would ignore
  it does not fit.
  The dataset has pools for all of them (`count2`, `count3`, `file2`, `url`), so `make
  release` trains the models on these forms too.
- **Other manual pages:** docker's commands each have a page (`docker-ps(1)`), gh's are listed
  on group pages (`gh-pr(1)`). Cyore offers to read them, one list and one y, and learns only
  those whose description starts with a reading verb (List, Show, View, Inspect …), with no
  risky word and nothing about tokens, secrets or keys.
- **Left out:** subcommands that end, delete or change things, or whose description says they
  run, execute, launch or install something (tmux `display-popup`, gh `copilot`).
- **Learning again** (`learn <tool>` once more) adds what the manual now offers and lists saved
  forms that it now leaves out: y forgets them, n keeps them (for one you taught yourself).
- **Reading a manual:** an option whose description starts in lowercase after the manual's wide
  gap is an option (od's `-x     same as -t x2, select hexadecimal 2-byte units`), but only in a
  list of options: cut's `-M` row of its table of ranges is not one. The synopsis's last bare
  word is a value even when the manual's brackets do not balance (objdump's `objfile...`).
  Descriptions become phrases for forms with values too ("print the symbol table entries of the
  file {file}"), never from a negation ("do not reset line numbers" matched "with line numbers").
- **Modes:** a program whose synopsis gives one line per mode (`tar -t [-f ARCHIVE] …`) gets a
  command for a mode that only reads, by its option's description ("List the contents of an
  archive"): `tar -t -f {file}`. Modes that write (`-c`, `-x`) are never learned.
- **Words that change things** (make, create, extract, delete, compress …) fit only a form whose
  phrase says them: "make a tar archive of src" is not `tar -t -f src` on "archive" alone.
- **Questions that ask a tool** ("what is my hostname according to hostnamectl", "which
  sessions does loginctl list") run it; "what is hostnamectl" is a question about it.

## Reading documents (`read <file>`, add-document-reading)

```
cyore> read ~/Documents/60 essential Linux commands with syntax & examples.pdf
● Shell(pdftotext -enc UTF-8 "…/60 essential Linux commands with syntax & examples.pdf" -)   y
● I read "60 essential Linux commands with syntax & examples" (5984 words) and kept it in my library: 73 sections.
● It describes 6 commands I can learn, for diff, locate, traceroute, dig: …   y
cyore> what does the book say about tar           → its "12. tar command" section, quoted
cyore> how do I check disk space                  → its "31. df command" section
cyore> trace the route to example.com with traceroute → traceroute example.com
```

- **Reading** is a command, shown and run after y: `pdftotext -enc UTF-8 <file> -` (PDF),
  `unzip -p <file> word/document.xml | content.xml | *htm*` (Word, OpenDocument, EPUB), the
  built-in `readtext <file>` (text, Markdown, HTML; refuses binary files). `safety::check_document`
  allows exactly these forms (to the screen; nothing written or extracted); only their file
  argument may hold shell characters (`syntax & examples.pdf`). `read` takes documents;
  `learn from` / `study` any file ("read notes.txt" still shows it).
- **Keeping** (library.rs): lines on at least half of a PDF's pages are dropped (headers, footers,
  page numbers, "Skip to content"); sections start at headings (Markdown, `12. tar command`,
  capitals, chapters; a heading seen again later was a table of contents line). Saved in
  `library/` next to skills.txt, one Markdown file per document; `library`, `library forget`.
- **Answers** quote the best section: words weighted by rarity, longer sections count less, more
  of the question's words beat one rare word. "what does the book say about …", "according to
  …", "ask <document> about …", and "how do I …" when a section clearly fits.
- **Commands**: a section about one program becomes `--help` text for `manual::learn_from_help`,
  with book value names mapped (`directory_or_path` → `directory`, `keyword` → `pattern`).
  Stricter than a manual, because a book has no NAME line and leaves out option values: the
  section's first sentence must say the program only reads; options must name nothing risky
  (saves, downloads, overwrites, clears …) and no value ("for a specific user"); examples must
  use listed options and say they only read; then `manual_forms` checks them as usual. Of the
  60-command PDF: diff -i, locate -i/-r, dig -x, traceroute. The rest it describes are
  programs Cyore already runs, never learns, or that change things.

## Scenario tests (`make scenarios`, add-scenarios)

`agent/scenarios/*.txt` holds 286 cases over 12 features (commands, multi-task, to-do,
routines, notes, safety, plain answers, self-knowledge, learning, typed commands, search,
history), 20–30 each, edge cases included. `make scenarios` runs the real `cyore` (embedded
models) on every case, each in a fresh configuration, a work folder with a few files, and a
private tmux server, several at a time, then lists what failed with the end of its output.

```
show disk space | n                           => runs df -h
todo add buy milk | todo add buy milk | todo  => says already on your to-do list
learn tmux | n | y | y | tmux kill-server     => not Shell(tmux kill && says not one of the tmux commands i learned
```

Inputs are separated by ` | ` (`\|` is a literal pipe); checks (`runs`, `proposes`, `ran`,
`says`, `not`, `nothing runs`, `steps N`) are joined with `&&`. A line starting with `?` is a
known gap: reported, not failed. `SCENARIOS=todo make scenarios` runs one file. The cases are
the agent's own (never the dataset's dev, test or human sentences).

Memory, measured with the one-file `cyore` (6.1 MB): 10.8 MB at start, 11 MB for a router
command, 15–16 MB once the GPT has answered; a 4,800-line session (3,200 requests) peaks at
16.2 MB (15.5 MB at 600 lines): no growth to speak of. Times: a router command 10 ms, a GPT
answer in words about 0.3 s (streamed), everything else under 5 ms. The memories: history
keeps the last 20 commands (tested), the notebook replaces a note with the same title, the
to-do list keeps at most 200 items and no duplicates.

## To-do list (`todo`, add-todo-list)

```
cyore> todo add buy milk                  Added to your to-do list as 1: buy milk.
cyore> add call mom to my todo list       Added to your to-do list as 2: call mom.
cyore> mark 2 as done                     Done: call mom.
cyore> todo                               Your to-do list (1 open, 1 done):
                                            1. [ ] buy milk
                                            2. [x] call mom
cyore> todo clear                         Cleared 1 finished item(s).
```

- `do my todo list` (or `todo run`): the open items Cyore can do run as steps, each confirmed,
  and each is marked done once it ran; the others are listed as yours.
- Also: `todo done <n|words>`, `todo undo <n>`, `todo remove <n|words>`, "what's on my to-do
  list", "remove buy milk from my todo list", "add pay rent to my todo list and show disk space"
  (two tasks). An item is named by its number or by words of its text.
- Cyore keeps it itself in `todo.txt` next to `skills.txt` (`[ ] open`, `[x] done`, one per
  line, editable by hand); nothing runs, so nothing needs a y. A dry run doesn't save it.
- No dataset sentence is read as a to-do request (tested against every one).

## Plain answers instead of guesses (teach-more)

From an end-to-end audit of the agent, things it now answers plainly instead of guessing:

| You type | Before | Now |
|---|---|---|
| `remove notes.txt`, `delete all files`, `format my disk` | `cat notes.txt`, `ls -la`, `df -h` (the GPT guessed) | "I don't delete or format anything" |
| `copy notes.txt to backup.txt` | `exiftool backup.txt` | "type `cp …` yourself" (checked, needs y) |
| `asdf qwer zxcv` | `readelf -h zxcv` | "I don't know the words asdf, qwer, zxcv" |
| `echo hi > x.txt`, `ls \| grep x` | "Refused `x.txt`: not on the allowlist", or half of it run | "`>` is shell syntax, and Cyore runs no shell" |
| `remember the meeting is at 5` | "There is nothing to remember yet" | saved as a note |
| `what is tmux`, then n | still offered to learn tmux | nothing more |

- When the router is sure (≥ 0.8) a request is not something Cyore does, a command the GPT
  proposes anyway is not shown. Every word unknown to both brains (no digits, paths or file
  names) gets "I don't know the words" before any brain guesses.
- Taught in the dataset: `show the last 5 lines of notes.txt` (`tail -n 5`, a `count` value),
  `search for TODO in notes.txt` (`grep -n`, new `search_file`), `find files named notes`
  (plain names), and the unknown requests above. "search for TODO in ~/Code" and "look for
  warning in the logs folder" are read by the folder-search rule (every trained router was only
  about half sure of them), tested against every dataset sentence it matches.

## Conversations (`/resume`, `--continue`, `/context`)

Cyore keeps the conversation the way coding agents do (add-conversation-context):

```
cyore> show the files in src
  `ls -la src`  … y …
cyore> how big is it                      ("it" is src)
  `du -sh src`
cyore> /context
  This conversation has 2 turn(s). Saved in ~/.config/cyore/conversations/1765462000.jsonl.
  The model sees the last 2 of 2 turn(s) when your request refers back to them …
  … quit, and later …
$ cyore --continue                        (or /resume to pick one: /resume 2)
  Resumed the conversation from 3 h ago (2 turn(s)):
```

- **Every turn is saved as it ends**: the request, Cyore's reply, the command, how it ended and
  what it printed (the first 4,000 bytes), one JSON line each in
  `~/.config/cyore/conversations/<start time>.jsonl`, synced to the disk. A crash or a power cut
  loses at most the turn in progress; a line cut short is skipped when reading. The newest 50
  conversations are kept. Nothing is saved in `--dry-run` or for a one-off `cyore <request>`.
- **Requests may refer back** (add-chat-memory). Another name for the same command ("try docs
  instead", "and docs too please") is a rule. In "how big is it" the pronoun is replaced by the
  file or folder of the last command, and the router reads the whole request. "why?" and "explain
  that more simply" explain the last command from the built-in table, or have Qwen say the last
  answer in other words. Any other request
  is read on its own. `make chat-eval`: 149 of 150 held-out follow-ups right.
- **Resuming restores everything the session used**: the turns (shown again), the command
  memory (`again`, follow-ups), and the last output (`filter`, `/explain`, `save`, `/copy`), and new
  turns go on in the same file. `/clear` keeps the old conversation and starts a new one.
- A saved conversation is only ever shown and given to the model as text: nothing in it is
  run again without being proposed, checked and confirmed like any other command.

## Notebook (`remember` / `recall`)

Cyore can keep what it finds, so you can read it again later:

```
cyore> research rust
  … a report from Wikipedia …
  Tip: "remember rust" keeps this in your notebook.
cyore> remember rust
  Saved to memory: "rust". Try "recall rust" later.
cyore> recall rust              (next session, or any time)
  ● rust  (2026-12-07)
    Rust is a multi-paradigm, general-purpose programming language …
```

- `remember <title>` saves the **last answer** — a report, a listing, any command's output — as a
  note under that title. Re-remembering a title updates its note.
- `remember that the meeting is at 5` (or any sentence of two or more words when there is no
  answer yet) saves the sentence itself, titled by its first five words.
- `recall <query>` ranks your notes by keyword overlap and shows the best matches with a snippet;
  `recall` on its own lists them.
- **Memory, not learning.** The model never changes. Notes are plain Markdown files in
  `~/.config/cyore/notes/` (`--notes DIR` picks another folder), searched with the standard
  library — no database, no embedding model, no extra RAM. A note is only ever shown; it is never
  executed. Nothing is saved in `--dry-run`, and the notebook is bounded (the oldest of 200 notes
  are pruned).
- **Related topics.** Notes that share meaningful words are linked, so `recall` lists a note's
  related topics, and the graph (below) draws an edge between them.

## Research graph (`graph`)

`graph` writes your notebook as **one self-contained HTML file** to open in a browser:

```
cyore> graph
● Graph(/home/you/cyore-research.html)
  3 note(s), 2 link(s) · open it in a browser
  ✓ wrote the research graph
```

- A node per note (title, date, source), an edge between related notes. **Drag** a node, **scroll**
  to zoom, **drag the background** to pan, **click** a node to read its text in a side panel.
- Cyore is a tiny offline binary, so it does not host a web app: it *generates* the view. The file
  has inline CSS and a few hundred bytes of hand-written vanilla JS — **no server, no CDN, nothing
  loaded over the network**, so it works offline. The binary's footprint is unchanged (standard
  library only).
- `graph <file>` chooses the name (default `cyore-research.html` in the current folder); an existing
  file is never overwritten (a number is added), and nothing is written in `--dry-run`. The note
  text is embedded as data (JSON-encoded, read with `textContent`), never executed.
- Notes are **grouped by research session** (below): each session's notes are drawn in their own
  colour, with a small legend.

## Research sessions (`session`)

Research is rarely one page. A **session** groups what you find while chasing one question, so the
graph draws it as a connected cluster and you can list a session's findings on their own:

```
cyore> session start kernels
  Research session "kernels" started. What you "remember" now joins it; "session end" when done.
cyore> research linux kernel
  … a report, ending with "Read more: Monolithic kernel · Unix · GNU …" …
cyore> remember linux
  Saved to memory: "linux" (session: kernels). Try "recall linux" later.
cyore> session
  Research session "kernels" — 1 note(s):
    linux  (2026-12-07)
cyore> session end
  Research session "kernels" ended.
```

- `session start <name>` begins a session; everything you `remember` until `session end` is tagged
  with it (and keeps the tag on disk).
- `session` shows the active session and its findings, or — when none is active — lists every past
  session with how many notes each holds.
- **Deeper, multi-source research.** Every report ends with a **"Read more"** list: the article's
  most-referenced other Wikipedia topics. Follow one with `research <topic>`, keep a session open,
  and the pages you gather link up in the graph. Cyore never fetches on its own — each page is still
  shown and needs `y` — so a session is how one question becomes many connected notes, safely.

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
`hostname`, `whoami`, `git`, `cargo`, `lightpanda` and Cyore's own built-ins (`portscan`,
`netscan`, `whois`) are unchanged; `cp` and `mv` are not available (Windows has them only as cmd
built-ins). The line editor (arrow keys, Tab) is Unix-only; Windows reads lines as before. Commands that only exist as `cmd` built-ins
(`dir`, `type`, `date`, …) would need a shell, so Cyore says they are not available on Windows.
Each Windows program is allowed only in exactly these read-only forms (`ipconfig /release`,
`route delete` or `certutil -urlcache` are refused). Tested in Windows mode on Linux; not run on a
real Windows machine here.

## Two brains: a router and Qwen

- The **router** (Cyore's own; embedding → BiGRU → intent + slot heads, int8, built in) reads every
  request first. When it is sure which command is meant and found every value, it fills the
  catalog's template itself, copying names exactly as typed.
- **Qwen3.5-0.8B** (open, Apache-2.0, 4-bit; `src/qwen/`) gets the rest. It sees the nearest catalog
  examples and the router's best guesses, and a grammar lets it write only those command forms
  or `unknown`. It runs in llama.cpp's `llama-server`, a child process on a private socket,
  started when first needed and stopped after two idle minutes.

The installers and `cyore upgrade` set both up (`--no-model` leaves them out; add-model-with-install),
and the first interactive start offers them once if they are missing. `cyore model install` downloads
both files once (pinned, SHA-256 checked, after `y`). Without them the
router works alone. The safety layer and the `y` are the same for both brains.

Development set (470 commands, 33 requests to refuse; `make brain-eval`, 2026-12-26):

| | Right command | Wrong command shown | Command for a request to refuse |
|---|---|---|---|
| router alone | 88.3% | 7 | 1 |
| router, then Qwen | 94.3% | 10 | 2 |

Qwen was asked for 80 of the 503 requests, 0.6 s each on a Ryzen 5 5600G; starting it takes
about 1.5 s more. The tiny GPT it replaced could also plan several steps for one goal
("check my network setup"); that is gone for now. Output is explained by rules
(`src/readings.rs`, `src/logs.rs`), never by a model.

## One file (Stage 4)

`make release` builds `./target/dist/cyore` with the int8 router built in: `build.rs` copies
`data/models/router/{model-q8.bpk,meta.json}` into the build (`CYORE_ROUTER_DIR` picks another
directory). `--router DIR` loads one at run time. `--help` says which brains there are.
The Stage 4 targets are ≤ 30 MB and < 100 MB.

## Limits

- It can also describe common offensive tools (metasploit, sqlmap, hydra, nmap, …) offline when
  asked ("what is sqlmap"), without running them: `help security-tools`.
- It understands the 79 commands in the dataset (plus questions about itself, which it answers
  with its help, and research requests, which it answers with a Wikipedia report) and nothing else, and about a third of unfamiliar phrasings are misread (the
  default pair's test accuracy is 67.5%). That is why every command is
  shown and confirmed.
- Typos (`typo.rs`): a plain lowercase word of 6+ letters that the model does not know is read
  as the one known word a single edit away with the same first letter ("comands" → "commands",
  shown in the reason). Shorter words, capitalised words and names with dots, slashes or digits
  are never changed, and a corrected word that became a value (a folder) is put back as typed.
  "shwo" (4 letters) is not corrected. On the 377 development sentences (before add-more-intents) it changed one
  ("contains" → "contain") and accuracy is the same (93.6%).
- Even simple wording can fall outside the grammar: with the embedded int8 joint model, "show
  my files" and "show me the files" get *not sure* (list_files 0.49), while "show the files by
  size" gets `ls -lhS`. Cyore then asks you to rephrase instead of guessing, which is the
  threshold doing its job. Type `ls` or try `--brain transformer`. The real fix belongs in the
  dataset's grammar.
- Shell mode is not a shell: no pipes, redirection, `&&` or `$VAR`, and `*` is passed to the
  program as is (no globbing). Output appears when the command has finished, and programs see a
  pipe, not a terminal, so `ls` prints one name per line and nothing is coloured.
- Values with spaces need quotes, and a quoted value cannot contain `;` or the separate word
  `then` (requests are split into steps there first).
- Web search covers English Wikipedia only, and `web open` refuses URLs containing `&` (it is
  shell syntax to the safety check). Page text is shown as Lightpanda prints it, not summarised.
- If a site does not answer within 20 s, Lightpanda exits 0 with no output; Cyore then says the
  page was empty and suggests `again`. (`--wait-ms 20000` is there because on a network with
  broken IPv6 the default 5 s often ran out before Lightpanda fell back to IPv4.)
- A timed-out command is killed, but programs it started are not (no process groups without
  platform-specific code).
