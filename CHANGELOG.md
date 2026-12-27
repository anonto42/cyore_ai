# Changelog

All notable changes to Cyore. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and versions follow [Semantic Versioning](https://semver.org/) as described in [docs/RELEASES.md](docs/RELEASES.md).

## [Unreleased]

## [0.23.0] - 2026-12-27

### Removed (Breaking)
- Removed the allowlist, blocklist, per-program argument rules, shell-syntax tripwire,
  option-injection check, value-shape check, `cp`/`mv -n -v` auto-flags, and the private-field
  `CheckedCommand` type-state wrapper from `agent/src/safety.rs` and `agent/src/runner.rs`.
  `Runner` now accepts `program: &str, args: &[String]` directly and `safety::check_with` emits a
  one-time stderr warning. Explicit `y` confirmation and shell-free `Command::new` execution remain
  in place.

### Changed
- Updated `.agents/shared/rules/safety.md`, `AGENTS.md`, and `agent` tests to reflect the new
  execution model.

## [0.22.0] - 2026-12-27

### Fixed
- "check the md5sum of X" and the one-word "md5sum" are understood: the MD5 intent now also covers
  the verbs check/verify and "md5sum" written as one word, so these no longer misroute.

### Removed
- The offline "security-tools" descriptions: Cyore no longer answers "what is sqlmap" / "how does
  hydra work" from a built-in table, and `help security-tools` is gone. The allowlist is unchanged,
  so attack tools are still refused — only the describe/decline layer was taken out. Such questions
  now fall through to web research like any other "what is X".

## [0.21.0] - 2026-12-26

### Changed
- The language model works out of the box: the installers and `cyore upgrade` download it with
  Cyore (about 560 MB, once, checksum checked). `--no-model` leaves it out, and it is not brought
  back after you removed it or said no. Started without it, Cyore offers it once.
- Uninstalling removes the language model too.

## [0.20.0] - 2026-12-26

### Added
- An optional language model, Qwen3.5-0.8B, for requests the router is not sure of: `cyore model
  install` downloads it and its engine (checksums pinned, asked first), `cyore model status` and
  `remove`. It runs on your computer, only while it answers, and stops after two idle minutes.
  Without it Cyore works with the router alone.
- Requests that refer to the conversation: "show docs", then "now music", "what is inside it",
  "no, todo.txt".
- From "what is ripgrep" to using it: a package name is read as its program (`rg`), Cyore reads its
  site and its manual, and then answers "what does rg -i do" or "which rg option shows line
  numbers" from the manual. "Do a fast search with regex for T.DO in src" uses a learned `rg`.
- Options with a value, from a short list checked by hand: a column with `cut` or `sort`, a kind of
  DNS record with `dig`, network connections with `lsof`, errors or one service with `journalctl`.
  Run `learn <tool>` again to get them for a tool learned before.

### Changed
- The tiny GPT is no longer in `cyore`; the binary is smaller. It stays in the repository as a
  learning milestone.
- Learned tools understand many more everyday requests, and say before the `y` which of your words
  a command does nothing with. `fdfind` and `ffmpeg` can be learned.
- "Stop", "kill", "disconnect" or "clean up" never propose a learned command that only lists.
- `diff` finding a difference, or `grep` finding nothing, is an answer, not a failure.

### Fixed
- Windows: the built-in security knowledge was read with the wrong line endings.
- `teach` accepts a lone comma (`cut -d , …`) and commands with `{count}` or `{url}`.

## [0.19.0] - 2026-12-24

Tagged, but never published: a Windows test failed. Its changes are in 0.20.0.

### Added
- Security knowledge, offline: "what is phishing", "how do I prevent sql injection", an ID such as
  `T1566` or `PR.DS`, or "what does nist say about backups" quotes MITRE ATT&CK 20.1, NIST CSF 2.0
  or a guide to the OWASP Top 10 (2021), and names the source. `knowledge` lists them with their
  licenses.
- Logs read by rules: after a log was shown, "what does this mean?" or "anything suspicious here?"
  reports failed and unexpected logins, refused sudo, blocked connections, failed services, web
  errors, full or failing disks and lack of memory, the most urgent first.
- `llm-data`: Cyore's training data in the formats other models are fine-tuned with.

### Changed
- "What does this mean?" is answered by rules for df, du, lsblk, free, ps, uptime, uname, nproc,
  ip addr, ss, ls -l, wc, git status, whoami and id. The GPT no longer explains output: most of
  its explanations named the wrong thing. For other commands Cyore says it cannot explain them.
- The router learned wordings from six public request/command datasets, so it understands more
  ways of asking, and hands back more requests to change users, permissions, disks and services.

### Fixed
- Plain-word requests from a Kali tablet session are read as meant.

## [0.18.0] - 2026-12-21

### Added
- Findings: `finding <description>` binds a claim to the last command, its outcome, the folder
  and its captured output. `findings` lists them, `findings <n>` shows one with its evidence,
  `findings forget <n>` removes one. Saved in `~/.config/cyore/findings/` (`--findings`).
- Retest: `retest <n>` re-runs a finding's command (shown, after y) and sets its status from the
  new output against the saved evidence — reproducible if unchanged, cannot-confirm if not. Cyore
  never marks a finding fixed itself; you do, with `findings resolve <n>` (or `reopen <n>`).
- Command rules: `rule deny <prefix>` holds a command back before it is shown and `rule warn
  <prefix>` flags it before the y, matched on the command's argv prefix (`git push` covers `git
  push --force`). `rules` lists them, `rule forget <n>` removes one. Saved in `rules.txt`
  (`--rules`). A rule only ever restricts; nothing skips the confirmation.
- Scope gate: `scope add <host/domain/IP/CIDR>` confines `scan`, `whois` and `shodan` to the
  targets you declared — a domain covers its subdomains, a CIDR its range. `scope` lists them,
  `scope remove <n>`, `scope clear`. An empty scope confines nothing; reading a page and web or
  Wikipedia search are not gated. Saved in `scope.txt` (`--scope`).

### Fixed
- First run on a Kali NetHunter tablet (fish shell, aarch64): install.sh now writes the PATH line
  to the login shell (not the chroot's `sh`) with fish-correct syntax; "which os i'm using" and
  "wich os i'm using" are read as English (contractions, and short common typos like wich→which);
  "how many tools i have" reports installed software; "get the ip address of my current device"
  shows the address instead of a DNS lookup that hung.

## [0.17.0] - 2026-12-20

### Added
- Reading documents: `read ~/Documents/guide.pdf` (also .docx, .odt, .epub, .html) and
  `learn from notes.md` (any text file). The reading command is shown and runs after y
  (`pdftotext` for PDFs, from poppler-utils; `unzip` for Word, OpenDocument and EPUB). The file
  name may have spaces and `&`, without quotes.
- The library: what a document says is kept (headers, footers and page numbers removed, split
  into sections at its headings). Ask "what does the book say about tar", "according to the pdf,
  how do I …", "ask the linux guide about ssh", or "how do I check disk space" when a section
  clearly fits: the answer quotes the document. `library` lists what you have read; `library
  forget <name>` removes one. `help read` explains it.
- Commands a document describes for programs Cyore can learn are offered as learned commands
  (one y), only when the document says they only read. From a 60-command Linux book: `diff -i`,
  `locate -i`, `locate -r`, `dig -x`, `traceroute`.

### Fixed
- A GPT plan whose steps were garbled ("file vim/ steps: <|cmd|>…") is no longer shown.

## [0.16.0] - 2026-12-20

### Added
- Learning reads a program's modes that only read: after `learn tar`, "list the files in
  archive.tar with tar" → `tar -t -f archive.tar` (also "show what is inside archive.tar").
  Modes that write (`tar -c`, `tar -x`) are still never learned. Learn tar again to add it.

### Changed
- A command the GPT is less than 0.9 sure of is no longer proposed; Cyore says it is not sure.
  On the development set most of those were wrong ("open the pod bay doors" → `ip route`).
- An explanation of output ("what does this mean?") is shown only when every number in it is in
  the output; otherwise Cyore says it can't explain it reliably.

### Fixed
- A request to make, extract, delete or change something no longer matches a learned command
  that only reads: "make a tar archive of src" is not `tar -t -f src`.

## [0.15.1] - 2026-12-20

### Fixed
- Learning reads more of each manual correctly: od learns its formats ("dump a.txt as hex with
  od" → `od -x a.txt`), objdump's commands take the file they read (`objdump --disassemble-all
  /bin/ls`), rev learns `rev {file}`, comm and uniq learn their remaining options.
- Learned tools in your own words: "wrap notes.txt at 20 columns with fold" → `fold -w 20
  notes.txt`, "reformat notes.txt to 40 columns with fmt" → `fmt -w 40 notes.txt`, "dedupe
  notes.txt with sort" → `sort -u notes.txt`. A description that starts with "do not" is no
  longer a phrase (it matched the opposite request).
- Not learned any more: cut's and numfmt's `-M`, which is a row of a table, not an option.
  Learn cut or numfmt again to drop it.

## [0.15.0] - 2026-12-20

### Added
- "count the words in notes.txt" → `wc -w notes.txt` (it was `wc -l`, the lines).
- "ping example.com 3 times" → `ping -c 3 example.com`; without a number, 4 pings as before.
- `make router-seeds`: the router's development scores over several training seeds and their
  mean. One training run is one draw, so router changes are compared on the mean.

### Fixed
- "print notes.txt" proposed `sha256sum notes.txt` in v0.14.0 and v0.14.1; it is `cat` again.
  The router tested before those releases was older than the one they shipped: the router now
  records which data it learned from, and `make scenarios` stops when it is out of date.
- "search for hello in notes.txt" keeps the word (`grep -n hello notes.txt`); short requests
  such as "list the files" and "find files named notes" are steadier; "shutdown the computer"
  is refused, not read as a security audit.
- "search for cats and dogs" is one search: a request is spread over several values only when
  they are files or folders ("count the lines in a.txt, b.txt and src/main.rs").

## [0.14.1] - 2026-12-20

### Fixed
- A built-in program named without "with" is the one that runs: "check the md5sum of a.txt"
  proposed `readelf -h a.txt`. Names that are English words (free, file, find …) still need
  "with", "using" or "according to"; "what is grep" is still answered in words, and "where is
  nproc installed" is still `which nproc`.
- "ping example.com 3 times" is a request, not a typed command run word for word.

## [0.14.0] - 2026-12-18

### Added
- CI lints and tests on Windows and macOS too (`other-systems`), not only Linux: Windows-only
  breaks used to show first in a release (v0.12.0 never published).
- Learned tools in your own words (improve-learned-tool-use). Tried on 67 programs and 143
  everyday requests. A request that names a learned tool never runs another program: when none
  of its learned commands fits, Cyore says which it learned and how to `teach` one. Matching
  reads word forms and synonyms ("numerically", "backwards", "without"), counts a word said
  exactly over a synonym, treats file names as values, uses every number and file you give
  ("show the last 20 journal lines" → `journalctl -n 20`), and ignores a match on "show" alone.
  "search with ripgrep" is `rg` (the package that installs it), "according to hostnamectl"
  asks hostnamectl. Learning a tool again offers to forget saved forms now left out.
- A request that names a built-in program ("count the words in notes.txt with wc", "according
  to nproc") gets that program's command, from the router's intents for it, or says it has
  none; before, `grep -c`, `ps aux` or `readelf` could be proposed.
- Values learned from manuals (add-value-learning): numbers (`{count}`, digits only) and web
  addresses (`{url}`, http(s) only), checked on every run; a program's own form (`curl {url}`,
  `seq {count} {count2}`, `shuf {file}`, `comm {file} {file2}`) when its manual says it only
  prints; number options (`shuf -n {count} {file}`). The dataset has pools for them, so `make
  release` trains on these forms too.
- Commands from a program's other manual pages (add-command-pages): docker's `docker-*` pages
  and gh's group pages, read after one y; only commands that list, show or view.

### Changed
- Stricter about what is learned: options that send your logins (`curl -n`,
  `--location-trusted`), turn off TLS checks (`-k`) or make files (`--create-dirs`); downloads
  (wget's value forms); subcommands that run something (tmux `display-popup`, gh `copilot`);
  anything about secrets or tokens; journalctl's maintenance options. tmux learns 87 commands.
- `what is <tool>` offers the manual even after its site is declined.

### Fixed
- Learning no longer turns ordinary words into file names (`paste join a.txt`) or a mode's
  values into every option's (tar learned `tar -x {file}`).

## [0.13.0] - 2026-12-18

### Added
- Releases no longer train the GPT (5 hours on GitHub's runner): they embed the int8 GPT trained
  and measured locally, uploaded once with `make gpt-publish` to its own pre-release and pinned
  by SHA-256 in `release/gpt-model.txt`; a release takes about 15 minutes
  (reuse-gpt-in-releases).
- Cyore knows the tools on its device (add-device-knowledge). `learn all the commands on this
  device` reads every installed manual's one-line purpose with one command (`man -s 1,8 -k .`)
  into `device.txt`; `which tool can convert images` searches it. A request naming an installed
  tool Cyore hasn't learned ("show my tmux sessions") offers to learn it from its manual, then
  answers the request. Learned tools are understood in your own words right away ("start a new
  tmux window" → `tmux new-window`). Research is kept in the notebook (`recall <topic>`), and
  research on an installed tool offers to learn it. Every step is shown and needs y.
  "what is jq" about an installed program is research (it proposed `pgrep -a jq`). A command
  learned from a manual keeps its description as a phrase ("which clients are attached to tmux"
  → `tmux list-clients`).

- Programs are read about at their original source, not Wikipedia (add-official-sources):
  `learn X`, "what is X" and "research X" open the homepage X's package names (dpkg, pacman), as
  a report; with none, a DuckDuckGo search for its official site, pointing at the most likely
  original (its repository, never an "unofficial" page) and reads it next. Then up to 3
  documentation pages the official site links to ("getting started", FAQ, wiki), shown together
  as their exact commands and read after one y, kept together as one note. Pages are read whole
  (up to 512 KB; before, 20 KB and 200 lines); `web open` still prints 200 lines. Reports from other sites get a clean title, repeated sentences
  once, no footnotes and no browser log lines.

- Learning a program's options from its manual (add-option-learning): options that take no
  value become forms with the values its SYNOPSIS names (`jq raw output {text} in {file}` →
  `jq -r {text} {file}`), asked in its phrase, in your own words or as the command typed.
  Options that delete, force, overwrite or take values, and programs that run code they are
  given (sed, awk, nice), are never offered. 461 of 2,190 programs here are now learnable by
  themselves (46 before, through subcommands only).

- Learning a program from its `--help` when it has no manual, or nothing learnable in it
  (add-help-learning): clap's and GNU's layouts, the same rules as a manual. A Rust tool you
  write with clap is learnable once it is on your PATH. `<program> --help` is shown and needs y.

- Several tasks in one sentence (add-multi-task): "show disk space, show memory and who am i",
  "first show the date, after that show memory", "1. … 2. …" become steps, each shown and
  confirmed. Split at and/also/plus/after that/commas only when every part is a request Cyore is
  sure of on its own ("search for cats and dogs" stays one request).
  Several steps start with the plan and end with a summary ("2 ran, 1 skipped").
- A to-do list (add-todo-list): `todo add buy milk`, `todo`, `todo done 2`, `todo remove 2`,
  `todo clear`, and in plain words ("add call mom to my todo list", "mark 2 as done", "what's
  on my to-do list"). Kept in `todo.txt`; nothing runs.
- Scenario tests (add-scenarios): `make scenarios` runs the real `cyore` on 286 cases over 12
  features (20–30 each, edge cases included), each in a fresh configuration. All pass.
- From "do you know tmux" to automating it (add-tool-flow): "do you know X" answers yes (its
  commands) or "not yet" and learns it (official site, documentation, manual). Manual
  subcommands are learned with their target and name values (`tmux new session named
  {text}` → `tmux new-session -d -s {text}`), with `-d` when they would attach to a terminal
  and `-p` when their output goes to stdout only with it; up to 120 forms. Own words prefer the
  form that uses the request's value. Routines: `teach open project {text} = start a new tmux
  session named {text}, then …` runs its steps, each confirmed. `do my todo list` runs the
  items Cyore can do and marks them done. "show the size of src, docs and target": one step per
  value.
- "who made you" / "who created you" answer what Cyore is and how it was made (help maker).
- `remember that the meeting is at 5` saves the sentence as a note (teach-more).

### Changed
- The GPT was fine-tuned on the current corpus (`train-gpt --from`, 2 epochs, 34 min): dev loss
  1.327 → 1.238; dev (494, int8) intent 78.1% → 78.5%, command 72.5% → 73.1%, explanations
  using only their output's numbers 25.3% → 27.5%; router + GPT unchanged at 90.3% command.
  One scenario became a known gap ("open the pod bay doors" → `ip route`, shown, needs y).

### Fixed
- The Windows build compiles again: streaming a GPT answer used the full-screen frame, which
  exists only on Unix (this stopped the v0.12.0 release).
- Only a real program counts as installed: an executable file on Unix, a `.exe`/`.cmd`/… on
  Windows. Any file in a PATH folder counted, so a `README.md` there made "what's README.md" a
  question about a program (found by the Windows release tests).
- Found by the scenario tests (add-scenarios): typed commands of programs Cyore doesn't run
  were guessed at by the model (`shutdown now` → `touch shutdown`, `mkfs.ext4 /dev/sda1` →
  `lynis audit system`, `python3 -c print(1)` → `tail -n 20 print(1`): they are refused by the
  safety check now. A routine named among other tasks was dropped ("morning and who am i").
  The to-do list took duplicates (240 copies of one item in a long session), empty items, and
  had no size limit (now 200). `tmux send-keys -t work ls` was matched to `tmux ls`; a typed
  form a learned tool was not taught gets "not one of the tmux commands I learned"; "named a"
  keeps the one-letter name.
- `teach X = a, then b` was split at `then` before it was taught. The "ready to learn" hint
  suggested `--version` and `--info`, which tmux does not have: it suggests `--help` and the
  manual. "do you know tmux" offered the manual before answering.
- Found by an end-to-end audit of the agent (teach-more): `remove notes.txt`, `delete all
  files`, `format my disk` were answered with an unrelated command the GPT guessed (`cat`, `ls`,
  `df`), `copy a to b` with `exiftool`, nonsense words with `readelf`: Cyore now says what it
  doesn't do, or which words it doesn't know. When the router is sure (≥ 0.8) a request is not
  a command, the GPT's guess is not shown. `echo hi > x.txt` and pipes get "Cyore runs no
  shell" instead of a confusing allowlist refusal or half a pipeline. No learn offer after
  declining to read about a tool. Dataset: head/tail take a line count (`tail -n 5`), new
  `search_file` (`grep -n TODO notes.txt`), plain file names for `find -name`, more unknown
  requests; "search for X in <folder>" read by the folder-search rule. Router retrained (four
  seeds, dev command accuracy 91.3–92.7%, mean 92.0%, before 90.9% on the dev set without this change's 5 new sentences; shipped seed 1: 93.9%
  intent / 92.7% command). The GPT is not retrained.
- "show the top processes" is the CPU list, not `pgrep -a top`. The router was retrained; dev
  mean command accuracy over four seeds 91.6% → 90.9% (spread over 13 intents, none to the
  changed ones: data reshuffling); shipped router 93.5% intent / 91.2% command.
- `cyore` itself can never be learned (it runs other programs).
- Cyore learns a tool's commands from its own manual (add-self-learning). `learn tmux` reads about
  it on Wikipedia, then reads `man -P cat tmux` (shown, needs y), lists the commands found with
  their first sentence, and saves them all after one more y. `learn the tmux commands` (or "learn
  about the tmux commands") skips Wikipedia. tmux 3.5a: 52 commands learned, 37 left out because
  they kill, delete, send keys, run other programs or change settings. Each is asked as its words
  (`tmux list sessions`), its short name (`tmux ls`) or typed (`tmux list-sessions`), and still
  needs y every time. `man` is allowed only as `man -P cat <program>`.
- Cyore answers questions about itself with the right help topic (improve-self-knowledge):
  "which models do you use", "are you safe", "how much ram do you use", "what version are you",
  "what can't you do", "can you learn new tools". New help topics: `learn`, `version`,
  `resources` (measured size and memory), `limits`. `help <unknown word>` says there is no such
  topic instead of guessing a command.

### Changed
- `make release` trains one router intent per learned command, with all its phrases (a name and
  a short name no longer split the router's confidence).
- The router copies values that are also known words ("in Pictures", "in archive"): in training
  a slot value is sometimes shown as a random known word (slot word swap 0.3,
  improve-router-slot-copying; `intent train-router --slot-swap P`). Dev: router 92.8% → 94.8%
  intent, 89.0% → 93.2% command; routed pair 91.1% → 92.3% / 88.4% → 91.1%; the router now
  answers 88% of requests itself. Training takes about a minute (more epochs before early stop).

### Added
- A router in front of the GPT (add-router-brains). The joint intent + slot model is back as the
  **router**: it reads every request first and, when it is sure and found every value, writes
  the command from the catalog's template itself, so the GPT is not asked. Everything else
  (unsure, unsupported, a missing value, words, plans, explanations) still goes to the GPT.
  Dev (int8): router 92.8% intent / 89.0% command, GPT 78.5% / 73.7%, routed pair 91.1% / 88.4%;
  the router answers 84% of requests itself. The router trains in about 30 seconds, against
  hours for the GPT, and adds 132 KB to `cyore`.
- `intent train-router|eval-router|predict-router|quantize-router|eval-routed`;
  `make router-train|router-eval|router-quantize|router-routed`.
- `cyore --brain auto|router|gpt` (default `auto`, routed) and `--router DIR`.
- `make release GPT=0` with no GPT builds a router-only `cyore` (3.6 MiB) without GPT training.

### Changed
- `make release` and the release workflow train the router (once per release) next to the GPT;
  every platform build embeds both.
- `intent train|eval|predict|quantize` now point to the `*-router` commands.

## [0.12.0] - 2026-12-12

### Added
- Find files by type: "find all pdf files in Downloads" → `find Downloads -name *.pdf` (new
  `find_by_type` intent; templates allow a slot after fixed text, `*.{ext}`). Compressing or
  extracting folders and deleting everything in a folder are now learned as out of scope
  (add-find-by-type).
- Research and everyday requests that work as typed (improve-research-and-basics): a web address
  in a request is read as a page report instead of searched for; `open 2` / `read the first
  result` read a search result; `make a note about X after a web search` and `research X and
  make a note` research, then save the note; misspelled verbs (`serch`, `reserch`) and filler
  ("the tmux tool that you have to use …") no longer reach the query; `learn about X` researches
  (or learns the tool when Cyore should operate it); comparisons, site searches (`search tmux on
  github`) and news; two read-only built-ins, `folders` (the folder structure as a tree) and
  `packages` (installed software per package manager and the programs on `PATH`).
- Conversations (add-conversation-context): every turn is saved as it ends
  (`~/.config/cyore/conversations/`, one JSON line per turn, safe across a power cut);
  `cyore --continue` reopens the last conversation and `/resume` lists and opens any of the
  newest 50, restoring the command memory and the last output; `/context` shows how much of the
  conversation the model sees. The GPT is given the newest earlier turns that fit half its
  context, and its corpus now holds 10,000 conversations (follow-ups that change one value, and
  chains of unrelated requests) so it learns to use them; a model trained before this sees the
  request alone.
- Rust knowledge (add-rust-knowledge): a new `rust-kb` crate of small, verified Rust examples,
  the language (`src/lang/`) and data structures and algorithms with their costs (`src/dsa/`).
  Each one compiles, passes clippy and has tests (`make check` runs them all); `make gpt-data`
  turns their questions into training transcripts answered with an explanation and the code.
  The GPT's context grew from 512 to 1,024 tokens and a reply may be 960 tokens long, so an
  example fits.
- GPT training survives a power cut: it saves its progress after every epoch, and
  `make gpt-resume` (`intent train-gpt --resume`) continues from the last finished epoch.
- Teaching Cyore a tool reaches its model: `make gpt-data` passes your skills file, the corpus
  accepts a learned tool in exactly its taught forms, and `make release` fine-tunes the GPT
  (`intent train-gpt --from`) instead of retraining it from scratch when its corpus changed.
- A third brain: a tiny GPT trained from scratch (add-tiny-gpt). `cyore --brain gpt` (or
  `/brain gpt`) uses a ≈2.3M-weight decoder-only transformer with its own byte-level BPE
  tokenizer (written from scratch, standard library only), trained on Cyore's own chat-format
  corpus (`make gpt-data`, `make gpt-train`). Besides writing commands, it answers questions in
  words ("what is grep"), plans a goal as several steps ("check my network setup": the whole plan
  is shown, then every step is checked and confirmed on its own, and a no, a refusal or a failure
  ends it), and explains the last output ("what does this mean?" or `/explain`, labelled as the
  model's reading; the output never leaves the machine). Only text the GPT writes inside its
  command markers can ever become a command, and it passes the same safety check and `y` as every
  proposal. The default brain is unchanged; the GPT joins the fallback chain after the other two.
  `intent train-gpt | eval-gpt | predict-gpt | chat-gpt | quantize-gpt`; training uses Burn's
  multi-threaded kernels through the opt-in `intent` feature `fast-train` (the shipped binary
  leaves them off). `make release` trains the GPT only when it has no model yet, or with `GPT=1`.

### Removed
- The `xor` crate, the first Stage 1 exercise (remove-xor). Nothing used it; its lessons live on
  in `mnist`. Releases no longer ship an `xor` binary, and `make`/Docker default to `CRATE=mnist`.
  The `cyore` binary is unchanged.

### Fixed
- Conversation context is off in code (`CONVERSATION_CONTEXT`), not only in one model's
  meta.json, so a release's freshly trained model does not get earlier turns either.
- A plural is no longer "corrected" as a typo: "make a folder called projects" was read as
  "project", so the name was not copied and the command became `mkdir -p pro`.
- Names are copied as typed: the GPT wrote `cat thevo.csv` for "dump the contents of
  invoice.csv". A copy guide in decoding makes the request's names more likely inside a command
  and, once one is started, finishes it to the letter (improve-name-copying). Development
  command accuracy 55.2% → 73.8%.
- One model: Cyore's GPT is the Rust + conversations model (dev intent 59.4% → 78.3%), with
  conversation context off until it stops hurting; `intent eval-gpt` now scores conversations.
- The GPT no longer rambles in loops ("… -n -n -n -n 1000000…"): generation stops when the
  reply repeats one short piece, and the answer is cut back to its last whole sentence. Answers
  in words the model is unsure of (sureness below 0.65, the geometric mean of their token
  probabilities) are not shown; a question about the world goes to the web lookup instead.
- Web search showed `zt — https://duck.co/user/zt` (DuckDuckGo's developer credits) when its
  instant answer was empty; now it reads DuckDuckGo's plain results page for real results, adds
  direct answers, definitions and the official site, and drops links back into DuckDuckGo.
- "how many tools are installed on my system" showed Cyore's own help.
- A page report on a site other than Wikipedia no longer says it came from Wikipedia or uses a
  whole sentence as its title.
- The `/` command menu can be driven with the keyboard: ↑ ↓ choose, Enter runs the highlighted
  command, Tab fills it in. While scrolled back, clicking "newer: PgDn/click" jumps to the
  newest output.
- Text in the conversation can be selected and copied again: drag over it with the mouse (it is
  highlighted, and copied when you let go), or `/copy` for the last output. Copying goes through
  the terminal (OSC 52); no clipboard program is run.
- While the model works, "✻ Thinking… (2s · esc to stop)" shows, and its answer appears word by
  word as it is written instead of all at once; Esc stops it. Answers keep their line breaks and
  indentation (code stays readable).
- Typing while scrolled back to older replies brings the view back to the newest output.

## [0.11.0] - 2026-12-10

### Added
- Connected-device support for running Cyore on a small host with other hardware plugged in
  (add-device-tools). Cyore describes the sibling devices from built-in knowledge — "what is
  beewave", "what is the zt9101 dongle", "what is the walpad" — before the model, running nothing.
  A new read-only `beewave` built-in reads a bounded snapshot of a BeeWave board's serial debug log
  (`/dev/ttyACM0` by default, or a `/dev/ttyACM*` / `/dev/ttyUSB*` device you name); shown, needs
  `y`, and never writes to the device. (BeeWave's own Wi-Fi/BLE telemetry is binary-over-Bluetooth
  to its PWA, which Cyore does not decode.) The ZT9101 dongle's offensive capabilities
  (monitor mode, injection, deauth, handshake capture, cracking) remain refused by design.
- Web search that works out of the box, with no setup and no browser. `web <words>`, `search the
  web for <words>` and `research <topic>` now call a search API with `curl` and show the top results
  (or a report built from them). The built-in default is DuckDuckGo's Instant Answer API — free, no
  key, nothing to install — so searching just works; it answers well-known (encyclopedic) topics.
  For whole-internet results (general, current or person queries), set `CYORE_SEARCH_URL` (a
  template with `{query}`, optionally `{key}`) and `CYORE_SEARCH_KEY` (plus an optional
  `CYORE_SEARCH_HEADER` for header-key providers like Brave) to a search API you have a key for, or
  a self-hosted SearXNG (no key); search then queries that instead. Provider-agnostic (SerpAPI,
  SearXNG, Brave, …); no key ships in the binary; the key is masked everywhere shown or saved; every
  search is shown and asks `y` first, and your query and key go to that provider. `web wikipedia
  <words>` searches Wikipedia (via Lightpanda) as before; `/status` and `help web` show where search
  points. Free, no-paid-engine routes are documented in `help web`: the DuckDuckGo default, a
  self-hosted SearXNG, or Marginalia with a free key. (A robots-obeying browser can reach none of
  the general engines directly — DuckDuckGo and SearXNG bot-CAPTCHA; Mojeek, Marginalia and the
  search-API endpoints `Disallow` crawlers — hence an API client fetched with `curl`.)
- Full-screen viewport at a terminal (Unix). Cyore now runs on the alternate screen laid out like
  a terminal coding agent, with no outer border: a welcome header (a small `>_` logo beside the
  name, version, brain and folder) at the top, the scrollable conversation under it, and at the
  bottom the `❯` input line between two rules with the status line (`? for shortcuts`, folder and
  git branch) under it — so the conversation no longer flows into the terminal's scrollback and
  the real terminal is restored untouched on quit. The conversation is kept in an in-memory buffer;
  PageUp/PageDown, Ctrl-Up/Ctrl-Down and the mouse wheel scroll it, and new output snaps back to the
  newest line; resizing redraws at once. Typing `/` lists the matching commands under the input
  (Tab's choices and the Ctrl-R search show there too); a long request wraps onto more rows; the
  permission menu takes the input's place; `✻ Working…` sits above the input while a command runs,
  and Esc stops it (a mouse-wheel scroll no longer counts as Esc); long output folds, and Ctrl-O
  (on an empty line, in either mode) shows it all, like `/output`; the frame fits any window down
  to two rows, the input always the last row left (a window too short for the permission box asks
  on one line; ← → move its highlight too). Piped or scripted
  use is unchanged (plain streamed lines, no alternate screen, no network call).
- Update indicator and command. At startup a background thread checks GitHub once for a newer
  release (silent on failure, no personal data, never for a source build); when one is available it
  shows as `v<version> ⬆ /update` just above the input line, at the right. The word `update` (or `/update`) runs the
  same checked, confirmed upgrade as `cyore upgrade`.

## [0.10.1] - 2026-12-07

### Fixed
- Windows release build: two tests asserted Unix-only behaviour unconditionally — the
  system-folder save refusal (which targets Unix paths like `/etc`) and that a typed command keeps
  its exact program (Windows deliberately translates commands, e.g. `getent hosts` → `nslookup`).
  Both are now scoped to Unix, so the per-OS release build (which runs the tests on Windows) passes.
  (v0.10.0 was tagged but its release did not publish for this reason.)

## [0.10.0] - 2026-12-07

### Security
- The safety check now refuses allowed programs used to start other programs or delete files:
  `env` with arguments (`env rm -r x` got around the blocklist), `find -delete/-exec/-ok/-fprint`,
  and git's settings, aliases and helper programs (`-c`, `--upload-pack`, `--output`, `config`
  writes, `bisect run`, `submodule foreach`, `rebase --exec`, `difftool`). Each needed a `y`
  before; now they are refused outright.

### Changed
- Better research recognition. The `{topic}` training vocabulary was all brands (facebook,
  instagram, …), so the model had memorised `web_research` = those tokens and misread every unseen
  topic — it got 0 of its 6 development sentences right on both brains. Widening the pool to a broad
  spread of real subjects (science, places, history, hobbies, ideas) forces it to route by the
  wording instead: development intent accuracy rises to 94.2% on both brains (from 93.8% / 92.7%),
  `web_research` now classifies all its dev sentences correctly, and the transformer's out-of-scope
  recall jumps from 77% to 94%. Held-out topics stay unseen; no new dependency.

### Added
- Deeper research — follow a trail across pages, and group it into sessions. Reports now end with a
  "Read more" list of the article's most-referenced other Wikipedia topics, so one report leads to
  the next (`research <topic>`); navigation sections ("See also", "References", …) are no longer
  listed as content. `session start <name>` begins a research session: what you `remember` while it
  is active is tagged with it, `session` shows the session (or lists past ones), `session end`
  finishes it, and the graph draws each session in its own colour. Standard library only; the brain
  and the binary are unchanged.
- See your research as a graph. `graph` writes the notebook as one self-contained, interactive
  HTML file you open in any browser — a node per note, an edge between notes that share a subject,
  drag to move, scroll to zoom, drag the background to pan, click a node to read it. No server, no
  CDN, nothing loaded over the network; the binary stays tiny (the view is just a generated file,
  standard library only). Notes are now linked by shared words, so `recall` also lists a note's
  related topics. An existing file is never overwritten (a number is added); nothing in `--dry-run`.
- A richer terminal UI, closer to Claude Code / Codex. Proposed commands are colour-highlighted by
  part (program, options, values); research reports render light Markdown (headings, bullets,
  `**bold**`, `` `code` ``). Typing `/` shows the matching commands under the box and Tab completes
  them. `/brain joint|transformer` switches the model without restarting and `/theme <name>` changes
  the accent colour. Ctrl-R searches earlier requests. (A spinner already showed while a command
  runs.) Plain text is unchanged when colour is off or output is piped; standard library only.
- A notebook so Cyore remembers what it finds. `remember <title>` saves the last answer (a
  Wikipedia report, a listing, any command's output) to a small file in `~/.config/cyore/notes/`;
  `recall <query>` searches those notes by keyword and shows the matches, and `recall` alone lists
  them. This is memory, not learning: the brain never changes — the notes are plain local text,
  searched with the standard library (no database, no extra RAM), shown and never run. Bounded to
  200 notes (oldest pruned); nothing is saved in `--dry-run`; `--notes DIR` chooses the folder.
- One-line install and easy updates. Linux and macOS:
  `curl -fsSL https://github.com/anonto42/cyore_ai/releases/latest/download/install.sh | sh`;
  Windows: `irm https://github.com/anonto42/cyore_ai/releases/latest/download/install.ps1 | iex`.
  The script downloads the latest release, refuses to install if its SHA-256 does not match the
  release's `SHA256SUMS.txt`, installs `cyore` in `~/.cyore/bin` and adds it to your PATH, and says
  "already up to date" when nothing changed. `cyore upgrade` updates in place (asks `y` first),
  `cyore --version` prints the version, `--uninstall` removes it and keeps your settings, and
  `make install` installs a build from source the same way.
- Teach Cyore a new tool: `learn ssh` reads about it on Wikipedia and says whether it is
  installed; then `teach ssh version = ssh -V` saves a form, and "ssh version" proposes `ssh -V`
  (shown, needs `y`). A learned program runs only in the forms you taught. Shells, interpreters,
  sudo, package managers and other programs that can run code Cyore cannot check can never be
  learned, and an ssh form may not run a command on the other machine. `learned` lists them,
  `unlearn` forgets one. Forms are saved in `skills.txt`, and `make release` trains the next
  model on them.
- Research requests in plain English: "research about facebook", "find out about instagram",
  "how can I use facebook to get good captions". A new dataset intent (`web_research`, with a
  one-word topic) teaches the model these requests once it is retrained; the agent answers with
  the Wikipedia report on the topic (Lightpanda, shown, needs `y`). For a how-to question it says
  plainly that it can only read about the topic and cannot write tips or captions.
  `research about X` now searches for X instead of "about X".
- Cyore can now describe the common offensive tools from its own built-in knowledge, offline:
  "what is sqlmap", "how does hydra work", "what is nmap" and the like get a short factual
  explanation of what the tool is and how it works (`help security-tools`). It still refuses to
  run any of them.
- Cyore now recognises common offensive tools by name (metasploit/msfconsole, sqlmap, hydra,
  hashcat, john, ophcrack, responder, netexec, aircrack-ng, wifite, fern-wifi-cracker, nikto,
  gobuster, ffuf, dirbuster, wpscan, nmap, masscan) and attack phrasings (brute force, crack the
  wifi, poison the network, sql inject, mass scan the internet) and answers "not supported"
  instead of guessing a nearby command. Cyore does not drive attacks on other systems.
- Searching a local, offline Exploit-DB with SearchSploit: "find exploits for apache"
  (`searchsploit apache`), "find exploits for CVE-2021-44228" (`searchsploit --cve …`, a CVE term
  is switched to the indexed field automatically). Only searching: the flags that open, copy,
  download or update an exploit are refused. `help searchsploit` explains it.
- Thirteen inspection and defence tools found on Kali Linux (78 kinds of requests): readable text
  in a file (`strings`), hex view (`hexdump -C -n 512`), MD5 (`md5sum`), photo metadata
  (`exiftool`), program headers (`readelf -h`), what is packed inside firmware (`binwalk`), a
  security audit (`lynis audit system`), a virus scan (`clamscan -r`), recent logins
  (`last -n 20`), your groups (`id`), setuid and world-writable files (`find -perm`), and active
  connections (`ss -tunp`). Each runs only in a read-only form; attack requests ("crack this
  password") are taught as not supported. `help inspect` lists them. Development: default pair
  94.4% / 92.2% (was 93.6 / 91.7); test (250): 65.2% / 61.6%.
- A Claude Code-style screen: named tool calls (`● Shell(df -h)`), a permission box with a menu
  (arrow keys, numbers, Esc = No), a spinner with Esc to stop a running command, long output
  folded (`/output` shows all), slash commands (`/help /status /clear /history /output
  /shortcuts /exit`), `?` for shortcuts, and a rounded input box with a footer.
- Six more kinds of requests (65 in all): network adapters and link status (`ip link`), DNS
  servers, the current shell, the time zone (`date +%Z`), counting matches in a file
  (`grep -c`), and finding folders by name (`find -type d -name`). Test (211 sentences): default
  pair 64.9% / 62.1%.
- Follow-ups that change options: "sort it by size", "show more", "show 50 lines", "only the big
  ones", "with hidden files", "reverse it", "do it recursively".
- Report sizes: "a short report" (3 sentences), "a detailed report" (9 sentences, more facts and
  sections). Reports now skip the captions and map notes before an article's opening.
- `save it to report.txt` (or "… and save it to x.txt"): the last output, such as a report, goes
  to a new file after `y`; never overwrites, never into system folders. Reports also skip the
  notes above an article ("… redirect here") and pronunciation brackets.
- Reports: "give me a report about black holes", "search about 'rust' and give me a report",
  "research X" fetch the Wikipedia article and present a report (summary, key facts, sections,
  source), made by Cyore's own extractive summary, no AI.
- Follow-ups: "now the same for docs" or "what about src?" proposes the last command again with
  the new folder, file or word. Cyore's own memory of the conversation, no AI.
- Greetings and thanks ("hi there", "thanks!") get a short answer instead of being guessed as a
  command ("hi there" was once read as `git branch`).
- Mistakes: `gti status` is read as `git status` (and says so); after a command fails on a
  wrong file name, `fix` proposes it with the name that exists (`Cargo.tml` → `Cargo.toml`).
- Ctrl+G in your own zsh or bash: `eval "$(cyore --shell-init zsh)"`, type a request at your
  prompt, press Ctrl+G, and it becomes the checked command, ready to edit or run with Enter
  (`cyore --suggest <request>` prints it; nothing runs).
- Nine new kinds of requests: folder sizes (`du -h -d 1`), big files (`find -size +100M`), files
  changed today (`find -mtime -1`), empty files, the last commit (`git show --stat HEAD`), a
  file's git history, tags, contributors (`git shortlog -sn`) and stashes. 59 kinds in all.
  Development 94.8% intent for the default pair; test (193 sentences, 27 new) 67.4% / 61.7%.
- Answer `?` at "Run this?" (or type `explain ls -la`) to see what each part of a command does.
- `filter <word>` (or `| grep <word>`, `filter -v <word>`) shows the lines of the last output
  with that word, without running anything.
- The status line shows the git branch of the current folder (`on main`).

## [0.9.0] - 2026-12-01

Cyore understands more of what people actually type: web searches and questions about the
world in plain English go to Wikipedia, "grep src for TODO" keeps its folder, the two brains
back each other up, shortcuts take values, and ↑/↓ remember earlier sessions. `make human-add`
makes writing the human test set easy. Honest note: with twice the training data the default
brain pair scores 67.5% on the test set, below the 70% target it met in 0.8.0 (71.1%); the
human-written test set will decide (see project-status).

### Added
- Shortcuts with values: `teach backup {file} = cp {file} backup/`, then `backup notes.txt`.
  Values are checked like the model's (none may start with `-`).
- ↑/↓ reach requests from earlier sessions: the last 500 are kept in `~/.config/cyore/history`
  (created readable only by you).
- "grep src for TODO" (and "search/look in <folder> for <word>") keeps the folder: an exact rule
  reads that shape, tested to agree with every dataset sentence it matches.
- Questions about the world ("who was Napoleon", "tell me about black holes") are looked up on
  Wikipedia instead of being guessed as commands (`uptime`, `lscpu` before).
- Web search in plain English: "search rust on the web", "look up Alan Turing online", "search
  wikipedia for X", "google X" use Lightpanda; before, they became `grep` or even `ping`.
- `make human-add`: write the human test set one request at a time (sentence, kind, value words);
  each line is checked with the same parser before it is appended, and the file is never shown.
- Two brains as one: when the chosen brain cannot make a command (unsure, or a value missing),
  the other one answers, and the reason says so. "search for TODO in src" now gives
  `grep -rn TODO src`. A clear "not supported" is never overruled.

### Changed
- 300 training examples per intent (was 150), and "grep/look in <folder> for <word>" phrasings.
  Development: transformer 94.7% intent (was 93.9%), joint 93.9%, the pair 95.2%. "show me the
  files", "list everything you can do" and "how many friends do I have" now come out right.
- Test (one look): joint 68.7% / 66.3% (was 64.5% / 60.2%), transformer 65.7% / 66.9% (was
  71.1% / 67.5%), the default pair 67.5% / 67.5%: the 70% test intent target is missed again.
- `cargo check`/`clippy` for Windows pass (x86_64-pc-windows-gnu).

## [0.8.0] - 2026-12-01

Cyore becomes a small shell-like agent: an agent-style screen with live output, line editing
and Tab completion; commands you type run as typed (now including `cp`, `mv` and `cargo`, with
safety rules); `cd`; help topics for every feature; typo correction; smarter scans, whois, web
and Shodan answers. The tiny transformer is the default brain and meets the 70% test intent
target (71.1%), which closes Stage 2.

### Added
- An agent-style screen for `cyore`, like Claude Code / Codex: a welcome box, an input box
  with a status line (folder, `took 4s` after slow commands), `● command`, output under `⎿`, and
  `✓ done` / `✗ failed`. `cd` (`..`, `~`, `-`, quoted names) changes the folder commands run in, with
  no `y` because it runs nothing. A typed command such as `ls -la` or `git log --oneline -5` skips
  the model and is proposed exactly as typed, still checked and confirmed. A typed blocked
  program (`rm …`) or a program path (`./x`) is refused by name instead of being guessed at.
- `git clone|fetch|pull|push` get at least 300 s instead of the 10 s default.

- Cyore answers questions about itself: "what can you do?", "how many tools do you have?" or
  "who are you?" show its help, which now starts with "I have 16 tools and understand 50 kinds
  of requests" and lists them. New dataset intent `about_cyore`.
- The out-of-scope set has look-alikes of real commands ("how many friends do I have", "make a
  website", "copy this file") and twice as many training examples.

- `help <topic>` (tools, requests, commands, scan, shodan, web, whois, map, dork, shortcuts,
  history, brains, safety) explains each feature: what it does, how it works, which program does
  the work, examples, limits and what to do when it fails. Questions such as "how do I scan
  ports?" open the topic. `help` is now a short overview.
- Scan: port lists (`scan ports 192.168.1.10 22,80,8000-8100`, `scan 192.168.1.10:22`, up to
  1,024 ports), more forms (`scan port`, `scan localhost`, `portscan`, `netscan`), and `scan
  network` / "scan my network" find your own /24 automatically. `nmap …` explains the built-in.
- `whois` takes IP addresses (`whois 8.8.8.8`) and links or `www.` names.
- Shodan answers are shown as a summary; web pages as clean text without link targets.
- The screen wraps text to the terminal width (measured before every request).
- `cp`, `mv` and `cargo` are allowed when typed: cp/mv always get `-n -v` (nothing is
  overwritten, what was done is listed), only safe options, never `/` or system folders;
  cargo only builds, checks, tests, runs and formats (no install, publish, clean or update).
- Typo correction before the model reads a request: "how many comands i have" is read as
  "commands" (shown in the reason) and answers with the help instead of `nproc`. Only plain
  lowercase words of 6+ letters, one edit away, same first letter; names are never changed.
- Line editing in the input box: ↑/↓ history, ←/→, Home/End, Tab completion of file and folder
  names, Ctrl-A/E/U/K/W, Ctrl-C clears the line.
- Live output: a command's lines appear as it writes them (`git clone`, `ping`), not only when
  it ends; a progress line is shown in its final state.

### Changed
- The tiny transformer is now the default brain: it passes the 70% test intent target (71.1%)
  and is confident on everyday phrasings. `--brain joint` selects the BiGRU model, which refuses
  out-of-scope requests a little more often. The open `add-intent-model` change is closed with
  this (owner's decision: the target applies to the default brain).
- Models retrained (seed 42). "list files", "show files" and "show my files" now mean `ls -la`
  (the default brain is still unsure about "show me the files"; `--brain transformer` is not).
  Test: joint 64.5% intent / 60.2% command, transformer 71.1% / 67.5% (166 sentences, 4 new).

### Fixed
- On Windows, the built-in port scan, device scan and whois (and `cargo`) were reported as "not
  available on Windows"; they now run, since they need no Windows program.
- `whois` for domains whose registry IANA does not name (e.g. `.uk`) showed IANA's record for
  the top-level domain instead of the domain; the registry's terms of use are now cut.
- Shodan "no information" was reported as a failure (exit status 22).
- `web open example.com` needed `https://`; URLs with `&` between parameters were refused.
- One-shot requests keep their own options: `cyore git log --oneline` and `cyore ls -h` no longer
  stop at `--oneline` or show the help.

## [0.7.0] - 2026-11-30

A second brain (the tiny seq2seq transformer, `--brain transformer`), user shortcuts, values
with spaces, a passive Shodan lookup, and Windows command translation. Also everything listed
under 0.6.0, which was tagged but never published because its Windows tests failed (fixed
below). The joint model's 70% test intent target is still open (63.6%); the transformer
reaches 71.6% on test in one look, to be confirmed.

### Added
- `cyore --brain transformer` uses the tiny seq2seq transformer instead of the default joint
  model. Both are built into the single file (now 2.96 MiB); `make release` and the release
  workflow train and embed the transformer too.
- A tiny seq2seq transformer in `intent` (`intent train-seq2seq`, `eval-seq2seq`,
  `predict-seq2seq`, `quantize-seq2seq`): an encoder–decoder (64-wide, 4 heads, 2+2 layers) that
  writes the command template token by token, with slot values filled by a tagging head. On the
  test set (one look) it reaches intent 71.6% and command 68.5%, against the joint model's
  63.6% / 59.9%; development scores are level. `cyore` uses it with `--brain transformer`.
- `teach <phrase> = <command>`, `forget` and `shortcuts`: your own shortcuts, saved in
  `~/.config/cyore/shortcuts.txt`, accepted only if the safety check passes and re-checked on
  every use.
- Values with spaces in quotes (`how big is "Project X"` → `du -sh "Project X"`), passed as one
  argument; a quoted value the command does not use stops the proposal.
- `shodan <public ip>`: a passive lookup in Shodan's free InternetDB (open ports, hostnames,
  known vulnerabilities), through the checked Lightpanda fetch.
- Windows: Unix commands are translated to Windows programs (`ipconfig /all`, `tasklist`,
  `route print`, `netstat -an`, `nslookup`, `where`, `systeminfo`, `certutil`, `findstr`), each
  allowed only in its read-only form; commands without an equivalent say so.

### Fixed
- The built-in port scanner's tests failed on Windows, where a closed port is refused only after
  about 2 s and so shows as "filtered"; this stopped the v0.6.0 release from publishing.

## [0.6.0] - 2026-11-30

Tagged but not published: the release build's Windows tests failed. Its contents ship in 0.7.0.

New agent tools, port scanning and whois built into `cyore`, and three rounds of model work.
The model's 70% test intent target is still open (63.6%).

### Added
- Recon tools in `cyore`: `scan ports <address>` and `scan network <range>` (limited to
  localhost and private IPv4 networks, at most 256 addresses), `whois <domain>`, and link-only
  `map <place>` (OpenStreetMap) and `dork <query>` (Google search operators).
- Port scanning, device discovery and whois are built into `cyore` (standard library only,
  about 29 KB), so no `nmap` or `whois` program is needed; `nmap` is no longer allowed.
- `web` tool in `cyore`: `web <words>` searches Wikipedia and `web open <url>` reads a page,
  through the optional Lightpanda headless browser. It obeys robots.txt and blocks private
  networks, and the safety check only accepts `lightpanda` with a fixed flag set.
- Optional character n-gram features in the intent model (`intent train --ngram-buckets B`),
  fastText-style: hashed 3- to 5-character pieces of each word added to its embedding. Off by
  default: on development data they did not help reliably and lowered out-of-scope recall.

### Changed
- Training data: synonym swaps at sampling time (folder / directory / dir, biggest / largest,
  computer / machine / pc, …), a third batch of 105 development sentences, and general grammar
  lines for weak intents. Development accuracy on the new batch rose (intent 91.0% → 93.3%,
  mean of 4 seeds); test intent stayed at 63.6% and test command went from 61.1% to 59.9%.

### Fixed
- "search src for TODO" dropped the folder and searched the current directory. The dataset now
  covers the verb-folder-target order; test intent 62.3% → 63.6%, command 59.9% → 61.1%.
- A command that succeeds but prints nothing now says `[done: no output]`.

## [0.5.1] - 2026-11-28

The first published release. It contains everything listed under 0.5.0.

### Fixed
- The release workflow's ARM64 job failed while compiling tests: Burn's `gemm-f16` matrix
  kernels only assemble for ARM64 when optimised. They are now always optimised, including in
  debug and test builds. `v0.5.0` was tagged but never published because of this.

## [0.5.0] - 2026-11-28

The first release: all four stages of the learning plan, from a hand-written XOR network to
a single-file agent.

### Stage 1: how models are built (`xor/`, `mnist/`, standard library only)
- XOR network: 2 → 4 → 1 sigmoid network with hand-written backpropagation. It converges to an
  MSE of about 3e-5. Tests cover seeding, the backward pass, a numerical gradient check, and
  convergence.
- MNIST digit classifier: 784 → 128 → 10 with softmax, cross-entropy and mini-batch SGD, read
  straight from the IDX files. 97.96% test accuracy in 10 epochs. `make mnist-data`, `make mnist`.

### Stage 2: our own model (`dataset/`, `intent/`)
- Command dataset generator: a catalog of 50 safe command intents plus `unknown`, a phrasing
  grammar, everyday variants, command-name phrasings, and validation. It writes 7,650 training,
  267 development and 162 test examples (`make commands-data`).
- Joint intent and slot model on Burn 0.22 (`flex` CPU backend): embedding → BiGRU → intent
  and slot-tag heads, with a bag-of-words baseline. Test results: intent 62.3%, command 59.9%,
  slot tags 97.8%. **Known limitation:** the 70% test intent-accuracy target is not met (see
  `intent/README.md`).
- Human-written test set format (`dataset/human_test.txt`) with report-only scoring
  (`make intent-eval-human`), plus evaluation integrity rules for contributors and assistants.

### Stage 3: the agent (`agent/`, binary `cyore`)
- Perceive → decide → act → observe loop. Every command is shown and runs only after an
  explicit `y`.
- A single safety choke point: allowlist, blocklist, option-injection check, no shell, `~`
  expansion, timeouts, output caps.
- Multi-step requests, memory of the last 20 commands, a `Tool` trait with `help`, `history`,
  `again` and `quit`, and interactive, one-shot and dry-run modes.

### Stage 4: one small binary (`make release`, `make cross-arm64`)
- int8 weights with one scale per row: 99 KB, matching f32 accuracy on the test set.
- The model is embedded in `cyore` with `include_bytes!`. The 2.46 MiB single file peaks at
  10.7 MiB of RAM and answers a request in about 6 ms.
- Static musl builds for x86_64 and ARM64 (1.98 MiB, Raspberry Pi), and a release workflow for
  Linux x86_64/ARM64, Windows and macOS that trains, quantizes and ships `cyore`.

### Known limitations
- `cyore` understands only the 50 commands in the catalog, and misreads about a third of
  unfamiliar phrasings. That is why every command needs confirmation.
- Slot values are single words (no paths with spaces).
- On Windows the build runs, but its commands are Unix tools.

[Unreleased]: https://github.com/anonto42/cyore_ai/compare/v0.23.0...HEAD
[0.23.0]: https://github.com/anonto42/cyore_ai/compare/v0.22.0...v0.23.0
[0.22.0]: https://github.com/anonto42/cyore_ai/compare/v0.21.0...v0.22.0
[0.21.0]: https://github.com/anonto42/cyore_ai/compare/v0.20.0...v0.21.0
[0.20.0]: https://github.com/anonto42/cyore_ai/compare/v0.19.0...v0.20.0
[0.19.0]: https://github.com/anonto42/cyore_ai/compare/v0.18.0...v0.19.0
[0.18.0]: https://github.com/anonto42/cyore_ai/compare/v0.17.0...v0.18.0
[0.17.0]: https://github.com/anonto42/cyore_ai/compare/v0.16.0...v0.17.0
[0.16.0]: https://github.com/anonto42/cyore_ai/compare/v0.15.1...v0.16.0
[0.15.1]: https://github.com/anonto42/cyore_ai/compare/v0.15.0...v0.15.1
[0.15.0]: https://github.com/anonto42/cyore_ai/compare/v0.14.1...v0.15.0
[0.14.1]: https://github.com/anonto42/cyore_ai/compare/v0.14.0...v0.14.1
[0.14.0]: https://github.com/anonto42/cyore_ai/compare/v0.13.0...v0.14.0
[0.13.0]: https://github.com/anonto42/cyore_ai/compare/v0.12.0...v0.13.0
[0.12.0]: https://github.com/anonto42/cyore_ai/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/anonto42/cyore_ai/compare/v0.10.1...v0.11.0
[0.10.1]: https://github.com/anonto42/cyore_ai/compare/v0.10.0...v0.10.1
[0.10.0]: https://github.com/anonto42/cyore_ai/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/anonto42/cyore_ai/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/anonto42/cyore_ai/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/anonto42/cyore_ai/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/anonto42/cyore_ai/compare/v0.5.1...v0.6.0
[0.5.1]: https://github.com/anonto42/cyore_ai/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/anonto42/cyore_ai/releases/tag/v0.5.0
