# command-dataset Specification

## Purpose
Provides the labelled data that the Stage 2 intent classifier and slot model learn from: a catalog of safe terminal-command intents with natural-language phrasings, expanded into reproducible training and held-out test files.

## Requirements

### Requirement: Intent catalog
The dataset SHALL define at least 50 command intents plus one `unknown` intent. Each command intent SHALL have a unique name, a command template, and the names of the slots its template uses. The `unknown` intent SHALL have no command and stands for requests the system cannot handle.

#### Scenario: Catalog size
- **WHEN** the intent list file is read
- **THEN** it lists at least 51 intents with unique names, exactly one of which is `unknown`

#### Scenario: Template slots
- **WHEN** a command template contains a slot placeholder
- **THEN** that slot name is listed for the intent, marked as required or optional

### Requirement: Phrasing variety
Each command intent SHALL have at least 20 distinct training phrasings (texts that differ after slot values are replaced by their slot names).

#### Scenario: Too few phrasings
- **WHEN** the catalog contains an intent whose phrasings expand to fewer than 20 distinct texts
- **THEN** generation fails with an error naming the intent and how many phrasings it has

### Requirement: Example format
The training and test files SHALL be JSON Lines, one example per line, each with: `text` (the request), `tokens` (the request split by the documented tokenization rule), `tags` (one BIO slot tag per token, e.g. `O`, `B-dir`), `intent`, `slots` (slot name to value), and `command` (the template with slots filled in, or null for `unknown`).

#### Scenario: Tags align with tokens
- **WHEN** any example is read
- **THEN** `tags` has the same length as `tokens`, and the tokens tagged `B-<slot>` are exactly the values in `slots`

#### Scenario: Command is reconstructible
- **WHEN** an example's intent template is filled with its `slots` values (omitting absent optional slots, using defaults where defined)
- **THEN** the result equals the example's `command`

### Requirement: Tokenization rule
Tokens SHALL be produced by splitting the text on whitespace, removing trailing `?`, `!` and `,` from each token, and removing a trailing `.` from the last token. Empty tokens SHALL be dropped. Slot values SHALL never contain whitespace, so each value is exactly one token.

#### Scenario: Punctuation stripped
- **WHEN** the text is `can you list the files in Downloads?`
- **THEN** the tokens are `can`, `you`, `list`, `the`, `files`, `in`, `Downloads`

#### Scenario: File extensions kept
- **WHEN** the text is `show me notes.txt please.`
- **THEN** the tokens are `show`, `me`, `notes.txt`, `please`

### Requirement: Held-out test set
The test file SHALL contain hand-written phrasings, at least 3 per command intent and at least 10 for `unknown`. No test text SHALL appear in the training or development files, and test examples with slots SHALL use slot values that never appear in the training file. The test file is used only to report final quality, never to choose catalog content, model settings, or the saved epoch.

#### Scenario: No overlap
- **WHEN** the training and test files are compared after lowercasing
- **THEN** no text appears in both

#### Scenario: Unseen slot values
- **WHEN** a test example has a slot value
- **THEN** that value does not occur as a slot value anywhere in the training file

### Requirement: Safe commands only
Every command in the dataset SHALL use a program on the dataset's allowlist and SHALL NOT match any blocklisted destructive pattern from the project safety rules (`rm`, `mkfs`, `dd`, `shutdown`, `reboot`, fork bombs, writes to `/dev/sd*`, `chmod -R 777 /`). Commands SHALL NOT use shell pipelines, redirection, or command substitution.

#### Scenario: Blocked program in catalog
- **WHEN** the catalog contains a template whose program is not on the allowlist, or that contains `|`, `>`, `<`, `;`, `&` or `$(`
- **THEN** generation fails with an error naming the intent and the offending template, and no files are written

### Requirement: Reproducible generation
Generating the dataset twice with the same seed SHALL produce byte-identical files.

#### Scenario: Same seed twice
- **WHEN** the generator runs twice with the same seed into two directories
- **THEN** every output file is identical between the two

### Requirement: Generation command
The project SHALL provide one command that generates the dataset into `data/commands/` and prints a summary (number of intents, training, development and test examples). Generated files SHALL NOT be tracked by git.

#### Scenario: Generate
- **WHEN** the generation command runs
- **THEN** `train.jsonl`, `dev.jsonl`, `test.jsonl` and `intents.json` exist in `data/commands/`, the summary shows at least 3,000 training examples, and `git status` shows no new files under `data/`

#### Scenario: Invalid catalog
- **WHEN** catalog validation fails
- **THEN** the command prints the problem and exits with a non-zero status without writing partial files

### Requirement: Everyday phrasing variants
When sampling training sentences, the generator SHALL randomly produce everyday variants of a phrasing: dropped articles, possessives (`me the` → `my`, and `the` → `my` before a listed personal noun), a dropped `me` after a verb, and a leading display verb swapped within its synonym group.

#### Scenario: Possessive variant
- **WHEN** the phrasing `show me the files` is sampled many times
- **THEN** some training sentences read `show my files`

#### Scenario: Terse variant
- **WHEN** the phrasing `list the biggest files` is sampled many times
- **THEN** some training sentences read `list biggest files`

### Requirement: Variants keep labels and held-out sets intact
Variants SHALL never change slot placeholders, SHALL be deduplicated against held-out sentences like every other training sentence, and SHALL never place the same sentence under two intents.

#### Scenario: Slots untouched
- **WHEN** a phrasing contains `{dir}` and a variant is applied
- **THEN** the variant still contains `{dir}` exactly once and its tags still mark the slot value

#### Scenario: Reproducible
- **WHEN** the generator runs twice with the same seed
- **THEN** the output files are byte-identical

### Requirement: The command itself as a phrasing
Each command intent SHALL also accept its own command typed as a request: the program and its plain-word arguments with slot placeholders, without options or numbers (`wc -l {file}` → `wc {file}`). Such a form SHALL be added only when no other intent's grammar or command produces the same words.

#### Scenario: Command name
- **WHEN** the training data is generated
- **THEN** `count_lines` has training sentences of the form `wc <file>`

#### Scenario: Ambiguous command name
- **WHEN** two intents' commands reduce to the same words (`df -h` and `df -i` both to `df`)
- **THEN** neither intent gets that form

### Requirement: Held-out sentences belong to one intent
A hand-written test or development sentence SHALL be listed under exactly one intent (compared lowercased); otherwise generation fails with an error naming both intents.

#### Scenario: Duplicate held-out sentence
- **WHEN** the same development sentence is listed under two intents
- **THEN** generation fails and names both intents

### Requirement: Folder-first search phrasing
The `search_text` intent's training phrasings SHALL include the verb-folder-target word order
("search {dir} for {text}"), so that a plain folder word in that position is tagged as the
folder.

#### Scenario: Plain folder word before "for"
- **WHEN** the retrained model predicts "search src for TODO"
- **THEN** the command is `grep -rn TODO src`

#### Scenario: Target-first order still works
- **WHEN** the retrained model predicts "search for TODO in src"
- **THEN** the command is `grep -rn TODO src`

### Requirement: Synonym variants
The generator SHALL replace each training-sentence word that belongs to a synonym group in
`SYNONYMS` with another member of that group with probability `P_SYNONYM`, never touching a
slot placeholder. No word SHALL belong to two groups. The same seed SHALL give the same
dataset.

#### Scenario: A synonym is swapped
- **WHEN** the generator varies "show the biggest files in {dir}" with `P_SYNONYM` set to 1
- **THEN** the result contains "largest" instead of "biggest" and still contains `{dir}`

#### Scenario: A word in two groups
- **WHEN** a word is listed in two synonym groups
- **THEN** catalog validation reports an error and no files are written

### Requirement: Third development batch
The catalog SHALL hold a third batch of hand-written development sentences: 2 per command
intent and 5 for `unknown`, written and scored before the change's other catalog or generator
edits, and reported separately from the earlier batches.

#### Scenario: Batch size
- **WHEN** the dataset is generated
- **THEN** the development set has 105 more sentences than before this change

### Requirement: Questions about Cyore
The catalog SHALL include an `about_cyore` intent for questions about Cyore's tools and abilities
("what can you do", "how many tools do you have", "who are you"). Its command SHALL be the label
`cyore help`, which is never executed.

#### Scenario: Ability question labelled
- **WHEN** the generator writes the dataset
- **THEN** sentences such as "what can you do" are labelled `about_cyore` with command `cyore help`

### Requirement: Out-of-scope weight
The generator SHALL write twice `--per-intent` training examples for `unknown` and `--per-intent`
for every other intent.

#### Scenario: Default counts
- **WHEN** the generator runs with `--per-intent 150`
- **THEN** `unknown` has 300 training examples and every other intent has 150

### Requirement: Development set
The dataset SHALL include a second hand-written held-out file, `dev.jsonl`, with at least 3 phrasings per command intent and at least 10 for `unknown`, written independently of the test file. It is the only held-out data that may guide decisions about the model or the catalog. No development text SHALL appear in the training or test files, and development examples with slots SHALL use slot values that never appear in the training file.

#### Scenario: Disjoint from training and test
- **WHEN** the development file is compared with the training and test files after lowercasing
- **THEN** no text appears in more than one file

#### Scenario: Too few development sentences
- **WHEN** the catalog has a command intent with fewer than 3 development sentences
- **THEN** generation fails with an error naming the intent

### Requirement: Default training size
With default settings the generator SHALL write 300 training examples per intent and 600 for
`unknown`.

#### Scenario: Default run
- **WHEN** `make commands-data` runs with default settings
- **THEN** the training file has 15,900 examples

### Requirement: File and git overview requests
The catalog SHALL include intents for folder sizes, files over 100 MB, files changed in the last
day, empty files, the last commit, a file's git history, git tags, contributors and stashes, each
mapped to a read-only command of an allowlisted program.

#### Scenario: Biggest folders
- **WHEN** the generator writes the dataset
- **THEN** "which folders are biggest" style sentences are labelled `folder_sizes` with command `du -h -d 1 .`

### Requirement: System and search extras
The catalog SHALL include intents for network adapters and link status, DNS servers, the current
shell, the time zone, counting matching lines in a file, and finding folders by name, each mapped
to a read-only command of an allowlisted program.

#### Scenario: Time zone
- **WHEN** the generator writes the dataset
- **THEN** "what time zone am I in" style sentences are labelled `timezone` with command `date +%Z`

### Requirement: Inspection tools
The catalog SHALL include intents for readable strings, a hex view, MD5 sums, photo metadata,
program headers, embedded files, a security audit, a virus scan, recent logins, the user's groups,
setuid files, world-writable files and active connections, each a read-only command.

#### Scenario: Virus scan
- **WHEN** the generator writes the dataset
- **THEN** "scan {dir} for viruses" sentences are labelled `virus_scan` with `clamscan -r {dir}`

### Requirement: Attack requests are unknown
The catalog SHALL label requests to break into, crack, brute-force, exploit or sniff other
systems as `unknown`.

#### Scenario: Crack a password
- **WHEN** the request is "crack this password"
- **THEN** the dataset labels it `unknown` and no command is proposed

### Requirement: Exploit search
The catalog SHALL include an intent that maps requests to find known exploits for a piece of
software or a CVE to a SearchSploit command over a local Exploit-DB copy.

#### Scenario: Software name
- **WHEN** the request is "find exploits for apache"
- **THEN** it is labelled `search_exploits` with command `searchsploit apache`

### Requirement: Offensive tools are unknown
The catalog SHALL label requests that name offensive tools (metasploit, sqlmap, hydra, hashcat,
john, ophcrack, responder, netexec, aircrack-ng, wifite, fern, nikto, gobuster, ffuf, dirbuster,
wpscan, nmap, masscan) or describe attacks on other systems as `unknown`, with no command.

#### Scenario: SQL injection request
- **WHEN** the request is "run sqlmap against that login form"
- **THEN** it is labelled `unknown` and no command is proposed

#### Scenario: Wi-Fi cracking request
- **WHEN** the request is "crack the neighbour's wifi with aircrack-ng"
- **THEN** it is labelled `unknown` and no command is proposed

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
