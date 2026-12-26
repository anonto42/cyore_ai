# Project Status & Design Decisions

Last updated: 2026-12-23

## add-option-values (2026-12-26)

- `agent/src/reviewed.rs`: 8 hand-checked forms for cut, sort, dig, lsof and journalctl. Read by
  their own strict reader, never by likeness ("the first 2 columns" is not column 2).
- 27 new requests over 5 tools, written before the run: 20 right. Four of the misses were the web
  reader taking "example.com" before dig, or small words; fixed.
- The values `{record}` and `{unit}` have slot pools for `make release`; the generated dataset is
  byte for byte the same, so the router is not stale.

## improve-manual-coverage (2026-12-26)

- `fdfind` 3 → 26 learned commands, `ffmpeg` 1 → 19 (only those that show something).
- 71 new requests written before their run: 60 right (85%; the last fresh set was 77%).
- Tried: Qwen choosing among a tool's learned commands. 1 of 23 right, "none" for nearly all.
  Left out; do not try again with a model this small.
- Known gaps: "newest first" (`journalctl -r`), "whole words" (`rg -w`), "raw" (jq), list-seats
  against show-seat. systemctl is never learned, on purpose (NEVER_LEARN).

## add-everyday-tools (2026-12-26)

- 29 everyday tools learned from their manuals and used as a person would: 77/106 right, 91 after
  fixing the shared causes. 25 tools' worth of new requests written before their run: 53/69 (the
  fair number), 59 after. All commands were proposed only; the ones that read sample files ran.
- No tool that writes, deletes or sends was ever proposed with a command that does so.
- Known gaps: words the manual does not use ("raw", "once", "details"), values inside an option
  (`cut -f1 -d,`, `dig X MX`, `lsof -i`), tools whose manual has another shape (ffmpeg, openssl,
  systemctl, fdfind learn nothing useful), "unified diff of a and b" (split in two requests).
- "it does nothing for: mail, server" is shown before the y when a learned command drops words.
- Lesson: a phrase's number option matched "shuffle the lines" as `shuf -n shuffle`; the safety
  check refused it, the scenarios caught it.
- The dev set is 443/470 with 2/33 unsupported ("open firefox" → `pgrep -a firefox`), on the
  commit before this change too.

## add-tool-cards (2026-12-26)

- "what is ripgrep" → learn `rg` → "do a fast search with regex for T.DO in src" → `rg T.DO src`.
  Package name → program (dpkg), a card per tool (`tools.json`), `SkillStore::pattern_search`.
- Sweep over 60+ installed tools before and after: only rg's forms changed (7 wrong or deprecated
  ones gone, 3 right ones new).
- 30 new requests over 6 tools, written before the run: 19 right, then 23 after general fixes.
  Known gaps: `jq` has no plain form (its manual does not say it only prints), "showing only file
  names" → `-l`, values with spaces (one word each: safety rule), a tool used without its name for
  anything but searching ("shuffle the lines").
- Lesson: skipping SYNOPSIS lines that start with an option hid awk's `-f progfile` (runs code).
  Such lines are still read for that, only no form comes from them.

## add-chat-memory (2026-12-26)

- Follow-ups with a new name: a rule (`FollowUpTool`, looser forms); "it"/"that": replaced by the
  last command's file or folder (`brain.rs`), then an ordinary request; "why?"/"explain that":
  the explain table for a command, Qwen for an answer in words.
- `make chat-eval` (150 held-out follow-ups): giving Qwen the earlier turns to write the command
  got 68 right and 30 wrong commands; the rule gets 149 right, 0 wrong. The rule was adjusted after
  seeing these failures, so 149 is not a blind score. 0 of 503 development requests changed.
- New conversations in the real program, written before each run: 28/32; after rules for exact
  phrases, a second set got 20/32, so the rule is now general (one word that names something that
  exists, among connecting words): third set 24/32, first two 32 and 30.
- Known gaps: "now logs" (a word requests are made of), "which of them changed today" (the catalog
  command has no folder). Answers in words are not scored, only looked at.
- Qwen repeated its paragraph, which raised its sureness: it now stops after one. Sureness does not
  tell true from invented (a made-up battle 0.62, the blue sky 0.58), so 0.65 stays for questions.
- Scenarios now have a work folder each (one case's saved file changed another's listing).

## add-pretrained-brain (2026-12-26)

- Qwen3.5-0.8B (Q4_K_M, llama.cpp b13718 as a child process) replaced the tiny GPT behind the router.
  Nearest catalog examples + the router's guesses + a grammar; no fine-tuning.
- Dev (470 commands, 33 to refuse): router alone 88.3% / 1 wrongly answered refusal; Qwen alone 85.5% /
  4; router then Qwen 94.3% / 2. Lesson: a 120-request sample said 92.5% for Qwen alone and
  full dev said 86%: decide on the full set only.
- LFM2.5-230M/350M and Granite-4.0-H-350M were clearly worse on the first sample.
- Gone with the GPT: multi-step plans for one goal. Follow-ups: see add-chat-memory.
- Not measured: ARM64 speed, macOS, Windows, the test set.

## add-output-reading (2026-12-24)

- "What does this mean?" is answered by rules only (`agent/src/readings.rs`, 15 programs, plus
  `logs.rs`); the GPT no longer explains output. A reader returns None for a shape it does not
  know, and the runner keeps 200 lines, so `du` and an unsorted `ps` that long are not read.
- The GPT corpus still trains output explanations (outputs.rs); drop them if it is ever retrained.

## add-log-reading (2026-12-24)

- Logs are explained by rules (`agent/src/logs.rs`), 14 kinds, no model. A GPT trained on 3,500
  explained logs (data/models/gpt-logs) was turned down: right numbers, wrong names and
  conclusions (disk sdb for sdc, "none" for a login that worked).
- The installed GPT's explanations were mostly wrong as well: 80 of 320 shown on dev, 2 equal to
  the true answer. `outputs::grounded` (names must be in the output, reply finished) leaves 7, of
  which 2 are right; replaced by rules the same day (add-output-reading). Read replies with `intent eval-gpt --replies FILE`; do not trust the count.
- Fine-tuning this GPT further has not paid off in nine tries (2026-12-23/24). Dev command
  accuracy int8: installed 71.6, clean 71.8 (f32), logs 72.4.

## add-security-knowledge (2026-12-23)

- `agent/src/knowledge.rs` quotes built-in references (`agent/knowledge/*.md`, `make
  knowledge-import`): MITRE ATT&CK 20.1 (721 sections, official), NIST CSF 2.0 (28, official),
  OWASP Top 10 2021 (70, AYI-NEDJIMI, Apache-2.0). Quoted, never generated; nothing runs. Topics
  are claimed only by exact name; no catalog sentence is. Scenarios 427/427; 8-37 ms per answer.
- AYI-NEDJIMI/nist-csf-en was turned down: it lists 43 categories (CSF 2.0 has 22), some invented.
  Check that publisher's other sets (ISO 27001, SOC, threat hunting, IR) against the standard
  before using them.
- Teaching the GPT these facts failed (2026-12-24, `gpt-corpus --knowledge`): 1,995 one- or
  two-sentence answers, 2 epochs: 0/30 topics recalled in a new wording, and broken text in the
  trained wording ("what is phishing" -> "shises and may acises"). Command accuracy 72.0 vs 72.2.
  The model is too small; add references to `agent/knowledge/`, not to the corpus.
- The six GPT fine-tunes (data/models/gpt-new*) are not installed: about level with the current
  one on dev, and trained while the attack refusals were still in the corpus.

## Attack-refusal layer removed for now (2026-12-23)

The owner asked to take the attack-request refusals back out while the core agent is being built
("no stopper on the agent for now; we'll add it back more smoothly when the agent is stable").
This is NOT the execution safety: showing every command and the rm/sudo/dd blocklist stay. Only
the layer that taught the router to refuse attack requests (exploit/crack/phishing) was removed.

Removed in this commit (all recoverable from commit e35067e, which added them):
- dataset/src/attacks.rs, dataset/src/bin/attacks-import.rs
- dataset/external/attacks.txt, LICENSE-kali-command, LICENSE-kali-toolkit
- generate.rs ATTACK_PERCENT and the `attacks` field of `Outside`; main.rs attack loading;
  lib.rs `pub mod attacks`; the Makefile `attacks-import` target; the README attack section.
Kept: all the new wordings (add-imported-phrasings + the multios/suggestions/missvector/nl2sh
sources), the mecha destructive-sysadmin refusals (add-external-refusals), and the import cap.

TODO (do later, more smoothly): reintroduce attack refusals as a cleaner, optional layer — e.g.
a build/config switch so the agent can be trained with or without them, rather than always-on.
WHEN: not during this build phase; bring them back once the agent is judged ready for public use,
around a public release/publication (the owner's call). Baseline before removal: held-out attacks
refused ~95.5% (seed mean). The attack data sources and the labelling rule are in git at e35067e.
Related: [[add-external-refusals]].

After removal: seed means dev intent 94.2, command 91.3, unknown recall 90.9. The router's default
seed is now 1 (dev int8 93.4 / 91.1), which passes 415/415 scenarios; seed 2 failed three. The GPT
fine-tunes in data/models/gpt-new* were trained before the removal, so their corpus still held
attack refusals; none is installed.

## add-attack-refusals (2026-12-23)

- Attack requests to refuse (`dataset/external/attacks.txt`, `make attacks-import`): kuladeepmantri
  (Metasploit/John/SET rows), Sakib323/kali-command (attack-tool tasks), darkknight25 Kali toolkit
  (attack categories): 1,455 train + 161 check. Held-out attacks refused 82.6 → 95.5% (seed mean).
- More wordings: Eng-Elias multios (Linux), huytd189 suggestions, missvector (English),
  westenfelder/NL2SH-ALFA (train split): phrasings.txt now 754 train + 83 check. One-word requests,
  typo fixes and spelled-out placeholders are left out; imported examples capped at 25% of
  per_intent (IMPORT_PERCENT) after NL2SH `find … in DIR` rows broke "search for X in FILE".
- Dev means 93.5/91.9 → 93.4/91.5 (within seed spread), unknown recall 91.9 → 90.9; outside
  wordings command 73.1 → 79.9. Shipped seed 2: 93.0/91.1, scenarios 415/415.
- Not usable (see the proposal's table): KaliBench and the Kali toolkit as wordings (no catalog
  commands), sqlmap (Indonesian), ghidra, burpwn (AGPL), radare2 binaries, tmax (401), payload and
  tactic corpora, unlicensed sets.

## add-imported-phrasings (2026-12-23)

- emirkaanozdemr/bash_command_data_6K (Apache-2.0, 6,153 rows) and aelhalili/bash-commands-dataset
  (MIT, 840): 445 rows pass the labelling rule (`dataset/src/imported.rs`: the command is exactly
  one catalog command, every value in the request). Most rows need a shell (~3,100) or use other
  programs (~3,300). 399 train after held-out values are dropped; 44 in `[check]`.
- Router, mean of seeds 1/2/42, before → after: outside wordings (`[check]`) intent 64.4 → 91.7,
  command 62.1 → 90.1; dev intent 94.2 → 93.5, command 92.2 → 91.9, unknown recall 95.0 → 91.9
  (1–2 of 33 sentences per seed), answered 91.4 → 91.9 (right 97.5 → 97.0); refusal `[check]`
  90.4 → 92.2. Scenarios: seeds 1 and 2 pass 415/415; the default seed 42 fails "who created you"
  (→ file_info) and the 3-file "count the lines in notes.txt, data.json and src/main.rs" split.
  The router's default seed is now 2 (owner's choice): dev int8 94.0 / 92.0, scenarios 415/415.
- darkknight25/Networking_Commands_Dataset was rejected: 98% Cisco IOS, no requests, and its card
  restricts redistribution despite an MIT tag.

## add-external-refusals (2026-12-23)

- First outside dataset: mecha-org/linux-command-dataset (Apache-2.0, 8,669 rows, revision
  d3883ec). Only 19% of its commands are allowlisted without shell syntax, 2.7% match a catalog
  intent, some mislabelled; its commands are not trained on. Its requests to change the system
  became `dataset/external/refusals.txt` (1,902 train, 211 `[check]`), half of `--per-intent`
  of them extra `unknown` examples.
- Router, mean of seeds 1/2/42, before → after: intent 93.5 → 94.2, command 91.7 → 92.2,
  unknown recall 86.9 → 95.0, answered 92.4 → 91.4 (right 97.5 → 97.5). Unseen `[check]`
  refusals 46.3% → 90.4%. Scenarios 415/415 (findings:15 can fail once when `df` changes between
  its two runs; it passed alone). With all 300 refusals, seed 42 sent "how much ram do you use"
  to `memory`: more `unknown` weight pulls questions about Cyore away from `about_cyore`.
- The GPT was not retrained; its corpus gets the new `unknown` examples at the next `make gpt-data`.

## add-llm-data (2026-12-23)

- `llm-data` (dataset crate): export Cyore's data to messages/sharegpt/gemini/alpaca/
  prompt-completion, and check/split/convert any JSONL. Skills `teach-cyore-tool` and
  `llm-dataset` in `.agents/skills/` (linked from `.claude/skills/`).
- First check of the real data: the command dataset exports clean (0 errors, 0 warnings). The GPT
  corpus repeats 2,699 transcripts word for word (weighting; export writes each once), and has 2
  dev transcripts that are also in train (`whoami` → root and `id` → root explanations, "is this
  ok?"): a small train/dev leak in the explain transcripts. Fixed: the corpus drops any
  training transcript equal to a dev one (`corpus::build_with`); the GPT export now checks clean.

## teach-more, add-multi-task, add-help-learning (2026-12-17)

- End-to-end audit (~60 scripted sessions; driver: one fresh `XDG_CONFIG_HOME` per case,
  inputs piped). The wrong answers were almost all the GPT guessing after the router passed:
  sure-unknown (0.85–0.99) or unsure. Lesson: the router's "unknown" is reliable; trust it
  (`SURE_UNKNOWN` 0.8) and answer words, not the GPT's command. Fixed rules beat data for
  copy/move/delete and shell syntax.
- "search for X in <folder>": every seed only ~0.5 sure even after adding phrasings (it
  competes with search_file/virus_scan); read by `folder_search`'s word-first shape instead.
- Router seed variance on single sentences is large ("list the files": seed 42 0.50 in one
  round, 0.90 after removing one phrasing alternative) though dev means are close; final
  seeds 42/1/2/3 dev command 91.5/92.7/92.5/91.3 (494 sentences, mean 92.0). Shipped seed 1
  (best dev command): 93.9 intent / 92.7 command.
- Multi-task splitting relies on `Interpreter::sure` = router alone (cheap). It depends on the
  router being sure of each part, so seed weakness shows up as "not split".
- `--help` learning: a clap tool is learnable once on PATH. The GPT was not retrained.

## add-device-knowledge (2026-12-16)

- Only ~7 of 1,806 installed manuals list subcommands the parser can read; most tools have
  options. So "learn every command" became: `man -s 1,8 -k .` (one confirmed command) →
  `device.txt` (2,292 installed programs and their purpose here), `which tool can …` (IDF
  search), an offer to learn a named unlearned tool (then the request is answered),
  `SkillStore::closest` for own words, and research kept in the notebook.
- Guard against English words read as programs: router words + every catalog word are skipped
  ("top", "free"); questions ("what is X") stay research. Off in Windows mode.
- Fixed: "what is jq" (installed program → research), "show the top processes" (top_cpu
  phrasing). Router dev mean command (4 seeds, original 483): 92.6 → 91.6 (self-knowledge) →
  90.9 (top processes); per-sentence diffs are scattered, i.e. the router is sensitive to any
  data reshuffle. Worth a look: more stable training (seed averaging, longer patience).
- Training on 52 learned tmux intents: dev 91.2% command, same as without; rewordings learned.

## add-self-learning (2026-12-16)

- `learn <tool>` reads the tool's manual (`man -P cat <tool>`, the only form of `man` allowed)
  after the Wikipedia report, finds its subcommands (`agent/src/manual.rs`: entries with flags
  or an alias, or `tool-sub(1)` pages; `RISKY` names left out; at most 80), lists them and saves
  them all after one `y`. tmux 3.5a: 4,130 lines, 52 learned, 37 left out. ssh's manual has none,
  so ssh is still taught by hand.
- Safety rule 13 reworded: forms may now come from a manual, but only after the owner's `y` on
  the full list; Cyore still never starts learning a tool by itself.
- Known limits: fixed commands only (no `{values}`), full-screen subcommands need a terminal,
  rewordings need `make release`, and the release then adds one router intent per learned
  command (52 for tmux) whose effect on dev is untested.

## improve-self-knowledge (2026-12-16)

- Questions about Cyore get their help topic (`help::about_topic`, `ABOUT_WORDS`, only for the
  `about_cyore` intent); new topics `learn`, `version`, `resources`, `limits`; 11 about_cyore
  phrasings, 5 dev sentences written first. 3 GPT cards that the catalog now owns were removed.
- Cost on dev: router command accuracy, mean of seeds 1/2/3/42 on the original 483 sentences,
  92.6% → 91.6% (with "disk space" in the memory phrasing: 91.9%, within noise; kept out because
  it overlaps `disk_space`). Wins and losses were spread over all intents, none to about_cyore.
  Shipped router (seed 42, int8): 94.7% intent / 92.2% command on the 488 dev sentences; routed
  pair 90.3% on the 483 (was 91.1%).

## improve-router-slot-copying (2026-12-16)

- Dev errors of the router: 19 requests with the right intent but a wrong value. Cause: slot
  values are never in the vocabulary, so a held-out value that is a context word elsewhere
  (`pictures`/`downloads` in the unknown zip/wipe phrasings, `archive`, `go` in "go ahead") got
  a word id and was read as context.
- Fix: slot word swap in training (`batch::Augment`, default 0.3). Dev mean over seeds 1/2/3/42,
  command: 0 → 90.1, 0.1 → 91.9, 0.2 → 92.3, 0.3 → 92.6, 0.4 → 91.7, 0.5 → 91.3 (the 0 row
  predates the no-draw-at-0 fix). Shipped router (seed 42, no fast-train): 94.8% intent / 93.2%
  command / 98.8% slots, 53 s, kept epoch 16; int8 identical. Value errors 19 → 9 (4 new).
- Routed pair: 92.3% / 91.1%, router answers 424/483 (87.8%). The pair is now 2.1 points under
  the router alone on commands (was 0.6): on what the router passes on, its unsure guess beats the
  GPT. Open question for the owner: let the router's guess stand when the GPT writes no command?
- Note: building `intent` with `--features fast-train` changes float summation order, so a router
  trained that way differs slightly (93.0% vs 93.2%); `make router-train` builds without it.
- NO test or human look taken.

## add-router-brains (2026-12-15)

- Owner's decision (2026-12-15): back to several models with a routing layer, partly reversing
  use-gpt-only's "one brain". The joint BiGRU model is restored as the **router**
  (`intent/src/router/`); the GPT stays as the specialist for words, plans, explanations and
  whatever the router passes on. Rule: the router answers when it made a command
  (`router_answers`: not `unknown`, confidence ≥ threshold, every required slot found).
- Router training: 30.8 s on a laptop CPU (25,200 examples, 83 intents, vocabulary 867, kept
  epoch 6 of 14, early stop). GPT for comparison: 198 min for 12 epochs.
- Dev (483, int8, threshold 0.7, `make router-routed`): router 92.8% intent / 89.0% command /
  98.4% slots, 2.1 ms; GPT 78.5% / 73.7% / 95.9%, 11.2 ms; routed pair 91.1% / 88.4% / 98.3%,
  3.9 ms; the router answered 405/483 (83.9%). Miss recorded: the pair is below the router alone
  on commands (the router's unsure guesses beat the GPT on the 16% passed on); kept as default
  because only the GPT answers in words, plans and explains.
- Found: the router is unsure of "list the files in src" (list_files 0.54 / list_by_time 0.20);
  routed to the GPT, which gets it right. Data fix left for a dev-guided change.
- int8 router 134 KB (28% of f32), identical dev scores. `cyore` dist: 5.88 MiB with both
  brains (≤ 13.3 MiB peak RSS, 17 ms router / 48 ms GPT per request incl. start-up); 3.57 MiB
  router-only.
- NO test or human look taken (owner present for that).

## improve-topic-coverage (2026-12-07)

- Diagnosis: `web_research` scored 0 of 6 dev sentences on BOTH brains (joint → file_info / unknown
  / about_cyore / dir_size; transformer → cpu_info / virus_scan / which_program / git_status …),
  though overall dev was ~93%. Cause: the `{topic}` train pool was 24 brand tokens only, so the
  model memorised the intent as those tokens and failed on the unseen dev/test topic tokens
  (mastodon, figma, ethereum …). A general memorisation-vs-generalisation failure.
- Fix (dev-guided, rule-clean): widened the `{topic}` train pool to ~52 single-word subjects across
  science/places/history/hobbies/ideas; none an allowlist program (so the which_program boundary is
  unchanged), none in the held-out pool. Guard test `test_topic_pool_is_broad_and_not_programs`.
- Dev after retrain (seed 42): joint 93.8→94.2 intent / 89.8→91.0 command; transformer 92.7→94.2 /
  89.4→91.0, unknown P/R 92.3/77.4 → 93.5/93.5. All 6 web_research dev sentences now correct at
  0.99–1.00 on both brains. NO test look taken — owner's call to rebuild and look once, recorded here.

## Milestones (see README.md for the full plan)

| Stage | Milestone | Status |
|---|---|---|
| 1 | XOR network in pure Rust (`xor/`) | Removed 2026-12-11 (remove-xor): its lessons live on in `mnist`; nothing depended on it |
| 1 | MNIST digit recogniser (`mnist/`) | Done — 97.96% test accuracy after 10 epochs (defaults, seed 42), ≈6 s/epoch release on a 12-thread laptop, peak RAM ≈430 MB |
| 1 | Survey architectures (dense, CNN, RNN, transformer) | Next (study, no code) |
| 2 | Command dataset generator (`dataset/`) | Done — 52 intents (50 commands + `about_cyore` + `unknown`), 7,950 train / 377 dev / 166 test examples (hand-written held-out sets), seed 42 |
| 2 | Burn intent + slot model (`intent/`) | Done (closed 2026-12-01); joint test intent 64.5% / command 60.2% (miss, `--brain joint`); the 70% target is met by the default transformer brain. ~18 s training, 4.8 MB binary, 356 KB weights |
| 2 | Tiny seq2seq transformer (`add-seq2seq-transformer`) | Built — test intent 71.1% / command 67.5% (seed 42, add-model-knowledge), dev level with joint; `cyore --brain transformer` |
| 3 | Rust agent `cyore` (`agent/`) | Done — confirm-before-run loop, safety choke point, tools, memory, multi-step; 4.1 MiB binary, 10.7 MiB peak RSS (one-shot dry run, getrusage) |
| 3 | Recon tools (`add-recon-tools`, `native-recon-tools`) | Done — `scan ports|network` and `whois` built in (std only, +30,008 bytes `dist`: 2,600,512 → 2,630,520), loopback/private IPv4 only; link-only `map`/`dork` |
| 3 | Web tool (`add-web-tool`) | Done — `web <words>` (Wikipedia) and `web open <url>` via Lightpanda 1.0.3; +7 KB to `dist` cyore (2,583,576 → 2,590,920 bytes); Wikipedia search ~1.3 s |
| 4 | int8 quantisation, `include_bytes!` weights, cross-compile | Done — int8 97 KB (28% of f32, identical dev/test metrics); one-file `cyore` 2.46 MiB (`dist`, opt-level z), 10.2 MiB peak RSS, ~6 ms per request; static musl x86_64 4.31 MiB (release) and ARM64 1.98 MiB (dist) |

## `mnist` design

- 784 → 128 (sigmoid) → 10 (softmax), cross-entropy, mini-batch SGD (B = 10, η = 0.5), 10 epochs.
- `Network` holds only parameters; `forward_into` fills `Activations`, `backward` *adds* into
  `Gradients`, `apply` steps and zeroes them. `predict(&self)` has no side effects.
- Weights uniform in ±1/√fan_in, biases 0 (a ±1 range would saturate 784-input sigmoids).
- Flat row-major `Matrix` (`matvec`, `matvec_transposed`, `add_outer`).
- Same seed → byte-identical per-epoch loss and accuracy (verified with two `--epochs 2` runs).
- Dataset: `make mnist-data` downloads from `storage.googleapis.com/cvdf-datasets/mnist` into
  git-ignored `data/mnist/`; the loader validates magic, length, 28×28 shape, counts, labels.

## `dataset` design

- Catalog in `dataset/src/catalog.rs`: 50 read-only/harmless command intents + `unknown` (which
  also absorbs destructive requests like "delete all my files"). No `rm`/`mv`/`kill`/`sudo`/pipes.
- Phrasing grammar `(a|b) [x] {slot}`; lines tagged `do:`/`ask:` get matching wrappers at
  sampling time. Each intent ≥ 20 distinct expansions (3,386 total).
- Slot pools split train/test; test sentences are hand-written with unseen values, so test
  accuracy measures generalisation. Validation runs before any file is written.
- Tokenization rule (shared with the future model and agent): whitespace split, strip trailing
  `?!,` from each token and `.` from the last.
- Hard cases on purpose: `list_by_size`/`dir_size`, `processes`/`top_cpu`, `whoami`/`logged_in_users`,
  `git_status`/`git_diff`, `os_info`/`kernel_version`.

## `intent` results and lessons (seed 42)

| Run | validation intent | dev intent / command | test intent / command |
|---|---|---|---|
| 1. first run (4,080 train, no dev set) | 99.8% | – | 48.8% / 45.7% |
| 2. + dev set for epoch selection | 99.3% | 76.5% / 71.6% | not looked at |
| 3. + line-first sampling, contractions, 150/intent | 99.9% | 77.8% / 75.9% | not looked at |
| 4. + widened grammar (general synonyms, from dev errors) | 99.6% | 96.9% / 95.7% | **62.3% / 60.5%** |

- Bag-of-words baseline on test: 47.5% (run 1) → 67.9% (run 4), better than the joint model's
  62.3%. With this little data, vocabulary coverage matters more than architecture.
- Validation (same grammar as training) is ~99% throughout and useless for selection. The dev
  set is now optimistic, because the grammar was widened to fix its errors. Test was looked at
  only in runs 1 and 4.
- Caveat: the same author wrote the dev and test sentences, so the test is not fully
  independent. A test set written by someone else is the stronger check.
- At threshold 0.7: 71% of test requests are answered, 77% of those correctly. 10/12
  out-of-scope test requests get no command; the 2 that slip through map to harmless `pwd`/`lsblk`.
- `add-agent` and `add-packaging` archived 2026-11-28. `add-intent-model` stays open by the
  owner's decision: the 70% test-intent target is kept, not lowered. Test command accuracy is
  now 59.9%, just under its 60% target too.
- `add-intent-model` is still open: its 70% test-intent target was missed, and lowering it needs
  the owner's explicit decision.
- Next lever: more varied *human-written* training sentences (or paraphrase augmentation), not
  a bigger network. Do not edit the catalog based on test errors.

## improve-phrasing-coverage (2026-11-28)

Second dev batch (105 everyday sentences) written and scored before any change. Dev "new" =
that batch, "old" = the original 162.

| Model | full dev int / cmd | old batch int | new batch int / cmd |
|---|---|---|---|
| before (old data, dropout 0.05) | 92.9% / 92.5% | 97.5% | 85.7% / 84.8% |
| variants + command names, dropout 0.05 | 93.6% / 92.1% | 96.9% | 88.6% / 85.7% |
| same, dropout 0.1 (**kept**) | 94.4% / 92.5% | 96.9% | 90.5% / 87.6% |
| same, dropout 0.2 | 93.6% / 92.5% | 96.9% | 88.6% / 85.7% |

- Final test (third look ever): intent 62.3% (unchanged), command 59.9% (was 60.5%), unknown
  recall 50% (was 16.7%), precision 54.5% (was 25%). Dev gains did not carry over to test intent.
- Found and fixed: a dev batch pasted into the wrong intent (`date` sentences under `calendar`);
  validation now rejects a held-out sentence listed under two intents.
- int8 now uses one scale per row: per tensor fell 1.2 points below f32 on test (spec: ≤ 1);
  per row matches f32 at 29% of the size (spec: ≤ 30%). Block 16/32 did not fit the size budget.

## fix-search-folder-phrasing (2026-11-29)

Found while testing the web tool: "search src for TODO" → `grep -rn TODO .` (folder dropped)
for every plain folder word; the one dev sentence of that shape passed only because its folder
`~/work` is path-shaped. Added `do: (search|scan) [the] {dir} [folder] for [the
(word|text|string)] {text}` to `search_text`. `grep {dir} for …` deliberately not added (a test
sentence has that form).

| Seed | old dev intent / cmd | new dev intent / cmd |
|---|---|---|
| 1 | 94.4% / 93.3% | 95.1% / 94.0% |
| 2 | 94.4% / 92.5% | 93.6% / 91.4% |
| 3 | 95.1% / 92.9% | 94.8% / 94.4% |
| 42 (shipped) | 94.4% / 92.5% | 92.9% / 92.1% |

- The change's invariant was "dev must not drop"; seed 42 dropped. The owner chose to keep the
  fix (2026-11-29): same average command accuracy, and the target phrasing works.
- Probes: 4/5 fixed ("search src/docs/notes for …", "scan vendor for …"); "search the scripts
  folder for the word main" still drops the folder; "grep src for TODO" still fails (not added).
- New dev errors that lean to `search_text`: "files in ~/notes?", "remove all files from my
  desktop" (→ grep, harmless). Side effect seen in `cyore`: "show me the files here" now 0.67
  (just under 0.7, asks to rephrase); "delete all my files" now asks instead of `ls -la`.
- int8: dev 92.5% / 91.8%, test identical to f32; 101,388 bytes (29%).
- Final test (fourth look ever, at the end only): intent 63.6% (was 62.3%), command 61.1%
  (was 59.9%), unknown precision / recall 58.3% / 58.3%; at 0.7: 62.3% answered, 80.2% right.

## improve-vocabulary-coverage (2026-11-29)

Dev batch 3 (105, written first; 2 collided with test sentences and were replaced by validation:
"what folder is this", "change my password" are test sentences). Means over seeds 1/2/3/42:

| Setting | all dev intent / cmd | batch 3 intent / cmd |
|---|---|---|
| baseline (batch 3 added, nothing else) | 94.0 / 91.1 | 91.0 / 86.9 |
| + grammar lines, synonyms 0 | 93.8 / 90.9 | 92.4 / 89.5 |
| synonyms 0.2 | 93.8 / 90.5 | 92.4 / 89.5 |
| synonyms 0.4 (**kept**) | 94.2 / 90.8 | 93.3 / 90.2 |

- Shipped seed 42: dev 93.5% / 90.3% (372 sentences); int8 identical to f32; 102,924 bytes.
- Final test (fifth look ever, at the end only): intent 63.6% (unchanged), command 59.9% (was
  61.1%, −2 sentences; just under the 60% target again). Unknown/human: human set still empty.
- Lesson: batch 3 scored 91% *before* any change, against 64% on test. The author's own
  sentences share the grammar's style and cannot reveal the test gap; further catalog work
  by the same author has diminishing returns. Next lever: sentences from other people
  (`dataset/human_test.txt` for measuring; a separate, owner-approved source for training).
- Process slip, fixed: a `sed` replacing a duplicate dev sentence also rewrote the identical
  test lines twice; caught by the repeated validation error, restored from git (diff showed
  only additions afterwards). Use section-aware edits for catalog sentences.
- `cyore` spot check: "show me the files here" back to `ls -la` (0.76); "delete all my files"
  now refused as unsupported.

## add-char-ngrams (2026-11-30): negative result, shipped off

fastText-style n-grams (3–5 chars of `<word>`, FNV-1a into B buckets, mean added to the word
embedding; only `<word>`-shaped tokens). Means over seeds 1/2/3/42 on dev (372):

| Setting | dev intent / cmd | batch 3 intent / cmd | unknown recall |
|---|---|---|---|
| off | 94.2 / 90.8 | 93.3 / 90.2 | 88.7 |
| 2048 | 93.5 / 87.3 | 92.9 / 86.9 | |
| 4096 | 94.0 / 86.7 | 92.4 / 85.0 | |
| 2048, slot pieces hidden in training | 94.0 / 88.9 | 93.3 / 89.0 | |
| 4096, slot pieces hidden in training | 94.7 / 90.2 | 93.6 / 88.8 | 80.7 (seed 42: 68.2) |

- Command drop came from word-shaped slot values getting pieces (model learned training
  spellings); hiding slot pieces in training (tags only used in training batches) recovered
  most of it. Remaining differences are within seed noise; unknown recall clearly worse.
- Owner chose **off by default** (`NGRAM_BUCKETS = 0`); code kept, `--ngram-buckets` to try.
- Default training reproduces the shipped model: dev metrics and every prediction/confidence
  identical. Note: `model.bpk` bytes differ between two identical trainings (file metadata),
  but outputs are identical; compare predictions, not file hashes.
- No test look taken (model unchanged). Test stays 63.6% / 59.9%.
- Lesson: with this data, tricks for unseen words cost out-of-scope detection. The development
  set is written in the grammar's style and has few unseen words, so it cannot show an OOV gain
  even if there is one; sentences from other people are still the missing measurement.

## add-seq2seq-transformer (2026-11-30)

- Built in a separate git worktree by a parallel session, merged into the main tree; dev
  numbers reproduced exactly in the main tree (seed 42: 93.5 / 90.6, unknown recall 86.4), so
  the test result below belongs to this exact model (no second test look).
- Burn TransformerEncoder/Decoder (d 64, 4 heads, 2+2 layers, norm_first, d_ff 128),
  sinusoidal PositionalEncoding, generate_autoregressive_mask (Burn: true = masked; causal
  mask verified numerically in a test). Output = template with {slot} placeholders or <none>;
  slots filled by an encoder tag head (first-best B-slot token). 56 templates, output vocab 82.
- Dev search (means over seeds 1/2/3/42, intent/command/unknown recall): lr 5e-4 d0.1
  92.9/90.0/79.6; 5e-4 d0.2 92.5/89.5/73.9; 1e-3 d0.1 93.7/90.3/85.2; 1e-3 d0.2
  93.8/90.5/75.0; 2e-3 d0.1 93.4/90.2/85.2; **2e-3 d0.2 93.9/90.7/85.3 (kept)**.
- Shipped seed 42: dev 93.5/90.6, epoch 21, about 70 s. int8 per tensor 242,444 B vs f32
  846,368 B, identical dev scores.
- Final test (sixth look ever; transformer's only look): intent 71.6%, command 68.5%, slots
  97.3%, unknown P/R 60.0/50.0 (joint seed 42: 63.6/59.9). Passes the 70% intent target on
  test, but one seed and one look; dev showed no difference. Next: an owner-approved change to
  use it in cyore (and confirm on the human test set).
- Known miss: "search src for TODO" → template grep -rn {text} {dir} but the slot head does
  not tag "src" ("missing a value for dir"). The joint model gets it right.

## add-transformer-brain (2026-11-30)

- Owner chose Cyore's own small models over an outside LLM. `cyore --brain transformer` uses
  the seq2seq transformer (`Seq2SeqPredictor::from_static`, embedded by `agent/build.rs` from
  `data/models/seq2seq/`, `$CYORE_SEQ2SEQ_DIR`); default stays `joint` (better out-of-scope
  recall; transformer gain is one seed / one look).
- `dist` cyore with both brains: 3,102,232 bytes (2.96 MiB); peak RSS 10.8 (joint) / 10.9 MiB
  (transformer); a dry-run request in 7–12 ms including process start.
- `make release` and the release workflow now also run train-seq2seq + quantize-seq2seq.

## Describe offensive tools (add-security-tool-info, 2026-12-07)

- Owner clarified they want the model to *know how these tools work*, not run them. Added a
  built-in table `SECURITY_TOOLS` (help.rs) with a short factual description of all 18 tools and
  `security_tool_info(step)`: a definitional question ("what is X", "how does X work") or a bare
  tool name returns the description; an action request ("run sqlmap against…") returns None and
  stays `unknown`. New `SecurityToolInfoTool` + `help security-tools` topic.
- Agent-only, no retrain. Gotcha: HelpTool is `insert(0,..)` (front of the tool list) and claims
  "what is nmap" via the scan topic's `nmap` keyword; so SecurityToolInfoTool is also inserted at
  0 (before HelpTool). Tests: definitional → described, action → None, unrelated → None.
- Descriptions are reference knowledge (what/how at a high level), no target-by-target steps.

## Offensive tools → unknown (add-offensive-tools-unknown, 2026-12-07)

- Owner asked to add data for metasploit/msfconsole, sqlmap, hydra, hashcat, john, ophcrack,
  responder, netexec, aircrack-ng, wifite, fern, nikto, gobuster, ffuf, dirbuster, wpscan, nmap,
  masscan. Declined to add them as request→attack-command mappings (they act on other systems;
  inverts Cyore's allowlist/private-only model; low-accuracy target selection is dangerous;
  mass-scan/credential/wifi attacks out of scope). Owner chose "teach as unknown" (asked).
- Added 23 named-tool/attack phrasing lines + 8 dev + 8 test sentences to `unknown`. Dropped the
  "port scan …" phrasing (ScanTool owns that prefix) and reworded dev "nmap a public server" →
  "run nmap against a public server" (nmap is a ScanTool alias); guard test caught both.
- 81 intents (unchanged), 24,600 train, 474 dev, 261 test.
- Dev default pair (transformer→joint): 94.3/91.4 (was 95.1/92.1; more cautious, "proposes a
  command for" 91.4→90.5 as unknown grew). Live: 14/14 offensive probes declined; legit intact.
- Test (fourteenth look, report only, 261): transformer→joint 70.1/62.5 (intent crosses 70 for
  the first time, from better unknown recall), transformer 69.3/57.9, joint→transformer 66.3/61.7.
  Not a target change; report-only look, no tuning on it.
- dist cyore 3,622,632 bytes.

## SearchSploit (add-searchsploit, 2026-12-07)

- Owner pasted SearchSploit docs, asked to add it. It is passive: searches a local offline
  Exploit-DB copy and prints titles/paths (like whois/shodan recon already present). Added as one
  intent `search_exploits` → `searchsploit {exploit_term}` (pool = software names + CVE ids).
- The `--cve` vs plain-search choice is not learnable: "find exploits for apache" and "find
  exploits for CVE-..." are worded identically. So one intent/template, and the agent rewrites a
  CVE-shaped term to `searchsploit --cve <id>` (`searchsploit_cve`/`is_cve` in tools.rs). First
  try with two intents gave `searchsploit --cve apache`; the merge fixed it.
- Safety `check_searchsploit`: search/output flags only; `-x -m -p -u` (open, copy, download,
  update) refused. explain + `help searchsploit`; detector learned "exploits"/"exploit".
- 81 intents, 24,600 train, 466 dev, 253 test.
- Dev default pair (transformer→joint): 95.1/92.1 (was 94.4/92.2 intent after inspection batch);
  joint→transformer 95.9/91.8. Live: all 7 probes right (software → plain, CVE → --cve).
- Test (thirteenth look, report only, 253): transformer→joint 66.4/63.2, joint→transformer
  68.0/61.7, transformer 64.8/60.5. Target 70% still missed; best command 63.2%.
- dist cyore 3,608,024 bytes.

## Inspection tools (add-inspection-tools, 2026-12-07)

- Owner asked for Kali Linux tools. Added 13 read-only inspection/defence intents: file_strings,
  file_hexdump (hexdump, not xxd: installed and no write option), file_md5, file_exif, elf_header,
  firmware_scan, security_audit, virus_scan, login_history, user_groups, suid_files
  (`find {dir=/usr} …`), world_writable, network_connections. Attack tools refused by design;
  five attack phrasing lines + 2 dev sentences added to `unknown`. `file` pool: 4 binary train
  values. exiftool/binwalk/lynis/clamscan have exact-form rules (`check_inspection`).
- Found while adding them: env/find/git could start programs (close-program-launch-gaps, fixed).
- Guard tests caught collisions: folder search claimed "scan X for viruses" (NOT_SEARCH_TEXT);
  typed-command detector claimed "which camera took x", "last commit details", "list every
  *.txt under x" (`last` is now a program; "list" never corrected to it).
- 80 intents, 24,300 train, 463 dev, 250 test. Training ~7.5 min for both brains.
- Dev, default pair (transformer→joint): 93.6/91.7 (422) → 94.4/92.2 (463); joint→transformer
  95.0/91.7 → 95.9/92.7. New-intent dev: 38/41 (misses: "is syslog a 64 bit binary" below
  threshold; "scan build for viruses" (known `build` word); "find setuid files" → `find .`).
- Probe: file values with slashes ("strings in target/dist/cyore") often miss (→ `ls -la`, or
  below threshold): the `file` train pool has no path-like values. Next fix if wanted.
- Test (twelfth look, report only, 250): transformer→joint 65.2/61.6, joint→transformer
  64.8/60.0, transformer 65.2/57.2, joint 63.6/51.2. Target 70% still missed.
- dist cyore 3,595,976 bytes (3.43 MiB).

## Six more intents (add-more-intents-2, 2026-12-02)

- network_interfaces (ip link; "network interfaces" stays ip_addresses: validator overlap, own
  dev sentence reworded before use), dns_servers, current_shell, timezone, count_matches,
  find_dirs_by_name (new `dirname` pool: file globs taught it wrong; "build"/"vendor" are dir
  test values, so not trainable). os_release not added: overlaps os_info test "which linux is
  installed on this box".
- Dev (422): first build (pattern pool) default pair 94.8/91.0; with dirname pool 93.6/91.7
  (kept: fixes "find folders named X"); joint→transformer 95.0/91.7.
- Test: tenth look after the first build: pair 66.4/63.0; eleventh look after the dirname fix
  (the fix came from a probe, not the test): pair 64.9/62.1, joint 65.4/63.0. 211 sentences.
- Known: "find folders named build" → missing value (build is a known word); quotes work.

## Owner's decision: everything Cyore's own (2026-12-02)

- No outside providers or models of any kind: no cloud AI, no Ollama/llama.cpp local LLM, no
  AI-written training data (paraphrases). Everything is Cyore's own code and its own small
  models, for low resource use. The optional local-AI client (add-local-ai, c590ad5) was removed.
- Conversation is Cyore's own: greetings (GreetingTool), follow-ups that reuse the last command
  with a new value (FollowUpTool), help topics, explain, fix, filter.

## NL2Bash phrasings experiment (2026-12-02, not kept)

- NL2Bash data (github.com/TellinaTool/nl2bash, `data/bash` MIT-licensed since 2020; code GPL-3)
  12,607 pairs: 507 commands match a Cyore template (409 find_by_name), 162 have every value in
  the sentence, 99 after dropping shell syntax/quotes/grammar symbols (59 find_by_name, 17
  intents). Added as one grammar line per intent; guard tests passed.
- Dev (retrained, seed 42): default pair 94.8/89.9 → 93.6/90.8, transformer 94.1/90.1 →
  93.6/88.9 (unknown precision 100 → 79.2), joint 94.6/90.1 → 94.3/90.8. Not a clear gain:
  reverted (catalog and models restored). No test look taken.
- Lesson: NL2Bash is mostly multi-command pipelines in a formal register; little of it fits 59
  simple templates. A better source of human wording is the owner's human test set or
  paraphrases (needs the owner's decision on using an outside AI at training time).

## Nine new intents (add-more-intents, 2026-12-02)

- folder_sizes, find_large_files, files_changed_today, empty_files, git_last_commit,
  git_file_history, git_tags, git_contributors, git_stashes (tests + dev written first; one
  phrasing removed by validation: "when was {file} changed" belongs to file_info). Typed-command
  detector learned commits/edited/modified/touched/versions/tagged/released as English words.
- 61 intents, 18,600 train, 404 dev, 193 test. Dev: joint 94.6/90.1, transformer 94.1/90.1;
  agent pairs (exact command): transformer→joint 94.8/89.9, joint→transformer 95.3/90.1 (dev now
  favours joint first by ~2 sentences: the owner's default stays; asked).
- Final test (ninth look): joint 63.2/61.7 (int8 62.7), transformer→joint 67.4/61.7,
  joint→transformer 65.8/62.7, transformer alone 67.4/58.5. Not comparable 1:1 (27 new, harder
  test sentences). Target 70% still missed.

## Release v0.9.0 (2026-12-01)

- Since v0.8.0: brain fallback + 300/intent data, natural web search, world questions, folder
  search rule, saved history, shortcut values, make human-add, Windows built-ins fix.
- Footprint: dist 3,369,184 bytes (3.21 MiB), ARM64 2,756,904 (2.63 MiB), release 5.21 MiB;
  peak RSS 10.8 / 10.6 MiB; 8–12 ms per request. Test target: default pair 67.5% (missed).
- Tag v0.9.0 created locally; the owner pushes it.

## More data + brain fallback (add-brain-fallback, 2026-12-01, after the v0.8.0 tag)

- Windows: `cargo check` and `clippy -D warnings` for x86_64-pc-windows-gnu pass (target added
  with rustup); no Wine/MinGW here, so Windows tests only run in the release workflow.
- Probe "search for TODO in src": transformer wrote the right template but tagged no text; only
  8/150 search_text training rows had "search for X". General fixes: grep/look folder-first
  phrasings; --per-intent 150 → 300 (unknown 600). 15,900 training examples.
- Dev: joint 93.9/90.7 (was 93.9/91.0), transformer 94.7/91.5 (was 93.9/89.9), unknown P/R
  transformer 85.7/85.7 (was 94.4/81.0). Agent-level dev (brain_dev_measurement, exact
  command): transformer 94.7/91.0, joint 93.9/88.9, transformer→joint 95.2/92.3 (chosen),
  joint→transformer 94.4/91.0.
- Final test (eighth look, once, at the end): joint 68.7/66.3 (int8 same), unknown P/R 50.0/66.7;
  transformer 65.7/66.9, unknown P/R 66.7/50.0; pairs: transformer→joint 67.5/67.5,
  joint→transformer 71.7/70.5. NOT switched to joint→transformer: that would be choosing by
  test. The 70% target (default brain) is MISSED again (67.5%); it was met at the v0.8.0 tag
  (150 per intent, 71.1%). Owner's decision (2026-12-01): keep these models; the owner writes
  the human test set (`make human-add`, 50+ requests) and `make intent-eval-human` decides.

## Release v0.8.0 (2026-12-01)

- Footprint: `dist` cyore 3,331,608 bytes (3.18 MiB), ARM64 2,733,824 (2.61 MiB), `release`
  5.17 MiB; peak RSS 10.5 MiB (transformer) / 10.8 MiB (joint); one dry-run request 7–11 ms.
- Tag v0.8.0 created locally; pushing it starts the release workflow (owner pushes).

## Terminal and tools round (2026-12-01)

- add-live-output (streamed lines), add-line-editor (raw mode, history, Tab), add-copy-move-cargo
  (cp/mv with -n -v forced, cargo subcommand list), add-typo-correction (agent-side, typo.rs).
- Typo correction on dev (377): joint and transformer both 93.6% → 93.6%; 1 sentence changed
  ("contains" → "contain"). First rules (5+ letters, any first letter) changed 4, incl. wrong
  "ending" → "pending" and "movie" → "move": tightened to 6+ letters and same first letter.
  "how many comands i have" now → about_cyore (help). No test look.

## Default brain (default-transformer-brain, 2026-12-01)

- Owner's decision: the transformer is the default brain; `--brain joint` keeps the BiGRU.
- `add-intent-model` closed: its quality target now applies to the default brain (transformer
  71.1% / 67.5% ✓); the joint model's 64.5% / 60.2% stays recorded as a miss. No new test look.

## Tool help and edge cases (add-tool-help, 2026-11-30)

- Owner asked how scan/shodan/web work and for them to handle every edge, plus a responsive UI.
- Sweep found: scan forms/port lists/auto network missing; `.uk` whois wrong (IANA names no
  server); IP whois refused; Shodan raw JSON and 404 = failure; raw Markdown pages; `web open`
  needed https, `&` refused. All fixed (see the proposal), live-checked against 1.1.1.1,
  1.2.3.4, 8.8.8.8, bbc.co.uk, Wikipedia, localhost.
- `help <topic>` (13 topics) + question detection, guarded by a test over dataset phrasings + dev.
- Text wraps to the terminal width (per request); piped output never wraps. 142 agent tests.

## Model knowledge (add-model-knowledge, 2026-11-30)

- Owner asked for: questions about Cyore, easy phrasings it missed, more "I don't know".
- `about_cyore` intent (label `cyore help`, agent shows help with counts); its 4 test + 6 dev
  sentences written before its phrasings; "who are you" moved from `unknown` (grammar + dev).
- `list_files`: optional `the`, `my`, separate bare line (dev: "show my files"; probe: "list
  files" was read as list_by_time because the bare form only began list_by_time sentences).
- `unknown`: 9 look-alike lines; generator gives it 2× `--per-intent` (`UNKNOWN_FACTOR`).
- Dev (joint f32): intent 93.5 → 93.9, command 90.3 → 91.0, unknown P/R 100/86.4 → 89.5/81.0
  (set changed: one unknown sentence moved). Coverage at 0.7: 87.9% → 84.1% (less confident).
  Dev (transformer): 93.5 → 93.9 / 90.6 → 89.9, unknown 100/86.4 → 94.4/81.0.
- Dev misses kept as misses (no near-copies): "list everything you can do" (transformer →
  list_files 0.96), "open firefox" (transformer → find_process 0.73), "hi there" → about_cyore.
  Probes still wrong: "how many comands i have" (typo, OOV → cpu_count; joint 0.61 not sure,
  transformer 0.99), "how many friends do i have" (transformer → cpu_count 0.97).
- Final test (seventh look; one look per model, at the end, 166 sentences incl. 4 new): joint f32
  64.5% / 60.2% (int8 63.9 / 59.6), unknown P/R 46.7/58.3; transformer 71.1% / 67.5%, unknown
  P/R 60.0/50.0. Not comparable 1:1 with 63.6/59.9 and 71.6/68.5 (set grew from 162).
- `dist` cyore 3,215,840 bytes.

## Shell mode (add-shell-mode, 2026-11-30)

- Agent-style screen (`ui.rs`, owner chose inline Claude Code/Codex look over full-screen TUI:
  banner, input box + status line, `●`/`⎿`/`✓`/`✗`; width via `libc` TIOCGWINSZ), `cd` (agent keeps
  `cwd`, `Runner::run` takes it), typed commands (`CommandTool`: first word allowlisted/blocked,
  no English words; catalog test: never a different program than the dataset's). Owner chose:
  typed commands still need `y`; git network commands allowed (300 s timeout). 117 agent tests.

## Agent features round (2026-11-30)

- `add-teach-shortcuts`, `add-quoted-values`, `add-shodan-internetdb`, `add-windows-commands`:
  see agent/README.md. 103 agent tests. Windows path tested in Windows mode on Linux only.
- v0.6.0 tag pushed but the release did not publish: the built-in port scanner's tests failed
  on Windows (closed ports refused only after ~2 s, so "filtered"); tests now accept that.
- Hunter.io deliberately not added (finds people's e-mail addresses: personal data).

## Human test set tooling (add-human-test-set)

- `dataset/human_test.txt` (tracked; template only, no sentences yet): `intent  request` per line
  with `[slot: value]`. Validated by `dataset::human` with line numbers; converted to
  `human.jsonl` (written only when its content changes, so its mtime dates the set) and held out
  from training. `make intent-eval-human` prints totals only, plus a stale-model warning and
  dev/test overlap counts. Rules in `.agents/shared/rules/evaluation.md`.
- Next measurement for `add-intent-model`: the owner writes the sentences, then
  `make commands-data && make intent-train && make intent-eval-human`.

## `agent` design

- `safety::check` is the only constructor of `CheckedCommand`; `Runner::run` only takes that type.
- Order: blocklist → allowlist → shell metacharacters → option injection (slot value starting
  with `-`) → `~` expansion. Allowlist is owned by the agent and tested against every catalog
  command filled with real slot values.
- `ProcessRunner`: stdin closed, stdout/stderr drained on threads, `try_wait` polling, kill at
  timeout, 200 lines / 64 KB per stream.
- A failed, timed-out, unstartable or refused step stops the rest of a multi-step request; a
  declined step does not.
- Tests inject a fake `Interpreter` and a recording `Runner`; "nothing runs without y" is tested
  with seven non-yes answers plus end of input.

## Web tool (add-web-tool, 2026-11-29)

- Search source survey: DuckDuckGo (html + lite) and Mojeek answer Lightpanda with captchas;
  Brave and Bing work but `robots.txt` has `Disallow: /search` (Lightpanda `--obey-robots`
  refuses them with `RobotsBlocked`). Wikipedia `Special:Search` is allowed and redirects to the
  best article. Owner chose Wikipedia + page reader, robots.txt obeyed.
- `WebTool` claims `web …` / `search the web for …` only; bare "search …" stays with the model
  (`search_text`, `find_by_name`). Query: hand-written percent-encoding (letters/digits kept,
  space → `+`).
- `safety.rs`: `lightpanda` allowlisted with an argument rule: args must equal `WEB_FLAGS`
  + one `http(s)://` URL. The tool imports `WEB_FLAGS`, so they cannot drift.
- Timeout chosen by program (`timeout_for`): `lightpanda` gets max(--timeout, 30 s), which also
  covers `again`.
- Empty pages (4/10 runs on lightpanda.io, `http_status: 0`, exit 0): this machine's IPv6 is
  broken (`curl -6` fails) and Lightpanda's default `--wait-ms` 5 s < its 8 s connect timeout,
  so it stopped before falling back to IPv4. Fixed with `--wait-ms 20000` in `WEB_FLAGS`
  (12/12 ok). A still-empty page prints `[done: no output]` + a retry hint.
- `--wait-until domcontentloaded` gave empty pages for JS-rendered results; default `load` kept.
- Owner wants OSINT/recon tools (maps, dorks, Shodan, Hunter.io, nmap) later: separate proposal
  with new safety rules (they reach other people's machines/data).

## Recon tools (add-recon-tools, 2026-11-29)

- Owner asked for tools like OpenStreetMap, DorkSearch, OSINT Framework, Hunter.io, Shodan,
  nmap. Survey: Nominatim answers Lightpanda "Access denied", Photon robots.txt `Disallow: /`,
  Google forbids bots → `map`/`dork` print links only. Shodan/Hunter.io need API keys (Hunter
  returns personal e-mails) → later change. OSINT Framework is a link directory → not a tool.
- `dns <host>` already maps to `getent hosts` (catalog intent), so no DNS tool. A bare `scan …`
  is a catalog phrasing ("scan {dir} for {text}"), so only `scan ports` / `scan network`.
- `safety.rs`: `private_target_problem` (std `Ipv4Addr::is_loopback/is_private`, prefix 24–32,
  host names refused against DNS rebinding), `is_domain`, per-program `match` for `lightpanda`,
  `nmap`, `whois`. `SCAN_FLAGS` = `-sT --top-ports 100 -T3 --host-timeout 60s` (no root).
- `dataset::grammar` is now public so an agent test expands every catalog phrasing (plus test
  and dev sentences) and proves no prefix tool claims one (>3,000 sentences).
- `timeout_for`: nmap ≥ 120 s. `install_hint` table for lightpanda, nmap, whois.
- Link encoding reuses `encode_query` (strict: `.` → `%2E`); links stay valid.

## Native recon tools (native-recon-tools, 2026-11-29)

- Owner asked to merge nmap/whois into the agent. Bundling rejected: nmap 7.95 is 4.5 MB + 9
  shared libs and NPSL-licensed (Cyore is Apache-2.0). Reimplemented the part Cyore uses.
- `agent/src/builtin/`: `portscan` (connect scan, 100 ports in `ports::COMMON`, 32 threads,
  1 s/try), `netscan` (8 probe ports, 0.5 s, 64 threads; up = connected or refused), `whois`
  (RFC 3912 via `whois.iana.org` → `refer:`, referral must pass `is_domain`). Runner calls
  `builtin::run` before spawning; output capped like process output.
- `is_domain` now requires a letter in the TLD (so `10.0.0.1` is not a domain: a `refer:` line
  cannot point at a raw IP).
- Measured here (nmap/whois not installed): `scan ports localhost` 4 ms, found 631/ipp
  (matches `ss -tln` against the list); `scan network 192.168.0.0/24` 16.0 s, 7 devices;
  `whois github.com` 0.9 s via Verisign, `wikipedia.org` 1.2 s via PIR; `example.com` is
  answered by IANA directly (no referral).

## Stage 4 packaging

- `intent quantize`: Burn `Quantizer` (MinMax, `QuantValue::Q8S`, per tensor) → `model-q8.bpk`;
  deterministic (byte-identical on re-run).
- `agent/build.rs` copies `model-q8.bpk` + `meta.json` into OUT_DIR (empty placeholders if
  missing); `embedded.rs` uses `include_bytes!`/`include_str!` and `Predictor::from_static`.
  Selection: `--model DIR` > embedded > `data/models/intent`.
- `[profile.dist]` (inherits release, opt-level "z"): cyore 4.20 → 2.46 MiB, same speed (5.5 vs
  5.7 ms) and output. Training keeps opt-level 3.
- Cross: `rust-lld` links static musl for aarch64 and x86_64 without a C cross toolchain. The
  ARM64 binary is verified by `file` only (no emulator here); CI's ARM runner runs its tests.
- Release workflow: tests (no model) → dataset → train → quantize → build `BINS`
  (`package:binary:profile`).
- `make release` from scratch takes ~83 s.

## Router values and fair comparisons (improve-router-values, 2026-12-20)

- The local `data/models/router` was older than what releases train: it passed the scenarios
  while v0.14.0/v0.14.1 shipped a router that proposed `sha256sum notes.txt` for "print
  notes.txt". `meta.json` now records a fingerprint of the data (`training.data`) and `make
  scenarios` stops when it differs (and when `model-q8.bpk` is older than `model.bpk`).
- One training run is one draw: with the same data, seeds 1/2/42 give 91.5–92.7% dev command
  accuracy and 84.8–97.0% unknown recall. `make router-seeds` prints the mean; changes were
  judged on it. Baseline mean (v0.14.1): intent 93.8, command 92.2, unknown recall 89.9,
  answered at ≥0.7 93.9% of which right 96.8. Final: 94.1 / 92.0 / 88.9 / 93.0 / 97.4.
- Kept: `count_words` (`wc -w`), `ping -c {count=4}`, 12 everyday search words, more plain
  file-name patterns, short forms as their own first line (list_files, find_by_name,
  show_file; a phrasing goes to the first line that makes it), "shutdown" in one word in
  `unknown`. Dropped (worse on the mean): every short phrasing forced into training (all of
  them: unknown recall 54.5% on one seed, `unknown` has ~700; capped or without `unknown`:
  command 91.1–91.8).
- Agent: a request spreads over several values only when they are files or folders, so
  "search for cats and dogs" stays one search.
- Test set (one look, at the end, report only): v0.14.1 router intent 55.9 / command 52.2 /
  unknown P/R 40.6/65.0 (272 sentences); new router 55.6 / 51.6 / 42.3/55.0 (275). Human set:
  still empty.

## Known follow-ups

- `mnist` keeps all pixels as `f64` (≈430 MB). Storing `u8` and normalising per example would cut
  that to ≈60 MB if memory ever matters for training.

## GPT fine-tune and trusted answers (gate-unsure-gpt, 2026-12-20)

- Fine-tune of the published GPT on the current corpus (`train-gpt --from data/models/gpt`, 2
  epochs, 34 min, kept in data/models/gpt-ft, not adopted). Dev, int8, current → fine-tuned:
  intent 76.0 → 77.0, command 71.7 → 71.7, routed pair command 90.0 → 89.8, follow-ups 48.7 → 53.3,
  explanations shown (faithful and sure) 76 → 70 of 320, dev loss 1.237 → 1.169. A tie: the
  published GPT (gpt-20261218-2c206a5d) stays.
- The GPT's commands for requests the router passed on (dev, current GPT): right 17/29 at ≥ 0.9,
  5/22 at 0.7–0.9, 0/5 below. Agent gate `GPT_COMMAND_SURE` = 0.9; explanations shown only when
  `faithful`. Scenarios 352/352 (the pod bay doors gap is closed by the gate).

