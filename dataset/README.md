# dataset: the command dataset generator

Stage 2, first step. Before a model can turn "show my files" into `ls -la`, it needs labelled
examples. This crate turns a hand-written catalog (`src/catalog.rs`) into training and test
files for the Stage 2 intent classifier and slot model.

## Run it

```sh
make commands-data                          # writes data/commands/ (git-ignored)
make commands-data ARGS="--per-intent 200"  # more examples per intent
cargo run -p dataset -- --help
```

| Option | Meaning | Default |
|---|---|---|
| `--out <DIR>` | output directory | `data/commands` |
| `--seed <N>` | random seed (same seed → byte-identical files) | 42 |
| `--per-intent <N>` | training examples per intent | 150 |
| `--skills <FILE>` | the agent's learned tools: each taught form becomes training data | none (the Makefile passes `~/.config/cyore/skills.txt` if it exists) |

`--skills FILE` adds the agent's learned tools (cyore `learn`, add-learn-tool): each taught form
becomes an intent `learned_<tool>_<n>` with training sentences only, made from its phrase with the
usual wrappers. The Makefile passes `~/.config/cyore/skills.txt` when it exists (`SKILLS=` turns
it off). Forms whose `{name}` is not a pool name are skipped, with a warning.

With the defaults: 83 intents (80 commands, `about_cyore`, `web_research` and `unknown`), 25,200
training examples (300 per intent, 600 for `unknown`, which is a catch-all with far more variety),
483 hand-written development examples, and 269 hand-written test examples. `web_research` covers
"research about astronomy" and "how can I use canva to get good captions"; its command
`cyore research {topic}` is a label the agent turns into a Wikipedia report (add-web-research). The
`{topic}` training vocabulary is deliberately broad — brands, sciences, places, history, hobbies and
ideas — so the model learns `web_research` from the wording, not from memorising a handful of topic
tokens (improve-topic-coverage); held-out topics stay unseen in training. `about_cyore` covers
questions about Cyore itself ("what can you do?"); its command `cyore help` is a label the agent
answers with its help, never a program that runs.

## Output files

`train.jsonl`, `dev.jsonl` and `test.jsonl` hold one JSON object per line:

```json
{"text": "Can you list the files in src?",
 "tokens": ["Can", "you", "list", "the", "files", "in", "src"],
 "tags":   ["O", "O", "O", "O", "O", "O", "B-dir"],
 "intent": "list_files",
 "slots":  {"dir": "src"},
 "command": "ls -la src"}
```

- `intent` is the label for the **intent classifier**.
- `tags` (one per token, BIO format) are the labels for the **slot model**: `B-dir` marks the
  token holding the `dir` value, and `O` marks everything else.
- `command` is the full answer, kept for the later seq2seq model; it is `null` for `unknown`.

`intents.json` lists every intent with its command template and slots: the label vocabulary.

**Tokenization rule** (the model and agent must use the same one): split on whitespace,
strip trailing `?`, `!` and `,` from every token, and strip a trailing `.` from the last token.

**Train, development, test:** training sentences come from the grammar. Development and
test sentences are written by hand, never appear in training (or in each other), and use slot
values (file names, folders, hosts…) that training never uses. Accuracy on them therefore
measures whether the model learned the *language*, not whether it memorised sentences.

- **Development** sentences are the only held-out data allowed to guide changes to the
  catalog or the model. Look at their errors, then widen the grammar in general terms.
- **Test** sentences are for the final report only. Never change the catalog because of a
  test error, or the test score stops meaning anything.

Why both exist: the first model scored 99.8% on validation (held out from the grammar) and
48.8% on test. A quarter of everyday words simply never appeared in the grammar, and only
hand-written sentences reveal that (see intent/README.md).

## The catalog

Each intent in `src/catalog.rs` has a command template, phrasing grammar lines, test
sentences, and development sentences.

**Command templates**: one slot per word.

| Form | Meaning | Example |
|---|---|---|
| `{file}` | required | `cat {file}` |
| `{dir?}` | optional; the word disappears if not given | `ls -la {dir?}` → `ls -la` |
| `{dir=.}` | optional with a default | `du -sh {dir=.}` → `du -sh .` |

Commands never use pipes, redirection or other shell syntax, so the Stage 3 agent can run
them with `std::process::Command` and no shell. (It must expand a leading `~/` itself.)

**Phrasing grammar**: one line describes many sentences.

| Syntax | Meaning |
|---|---|
| `(a\|b\|c)` | exactly one of the options |
| `[x]` | optional |
| `{slot}` | slot placeholder |

`(show [me]|list) the files [in {dir}]` gives 6 sentences. Start a line with `do:` for
instructions or `ask:` for questions; the generator then adds fitting wrappers ("can you…",
"…please", "hey, …", "?") at random, and contracts common pairs ("what is" → "what's" or
"whats", "i am" → "i'm").

**Everyday variants**: at sampling time the generator also drops articles ("list biggest
files"), turns "me the" into "my" and "the" into "my" before personal nouns ("show my files",
"check my disk"), drops "me" after a display verb, and swaps the leading display verb (show,
list, display, print, view, get). Placeholders are never touched, and a test checks that a
variant of one intent's sentence is never another intent's sentence.

**Synonyms**: words in a `SYNONYMS` group (`catalog.rs`) are swapped for another member at
sampling time: folder / directory / dir, biggest / largest, computer / machine / pc / box,
processes / programs / apps, ram / memory, cpu / processor, repo / repository, and so on.
A group is only allowed if the swap never changes which command a sentence means in any intent
that uses it (so "running" / "active", "free" / "available", "system", and "disk" / "drive" are
left out), and validation rejects a word listed in two groups.

**The command itself**: each intent also accepts its own command typed as a request,
derived from the template without options or numbers: `wc -l {file}` gives "wc {file}",
`git remote -v` gives "git remote". When two intents would derive the same words (`df -h`
and `df -i` both give "df"), neither gets them, because they would be ambiguous.

**Sampling**: for each training example the generator first picks one of the intent's grammar
lines, then one sentence from that line. Picking among all sentences directly would let a line
with 48 variants drown out `ping {host}`, and words from short lines would never make it into
the vocabulary. A generated sentence that equals a development or test sentence word for word
is skipped.

## A test set written by you

`dataset/human_test.txt` is for someone other than the catalog's author to write requests in
their own words, which is the independent check of how well Cyore understands people. One
request per line, intent first, slot values marked inline:

```text
count_lines   how many lines are in [file: notes.txt]
unknown       book me a taxi to the airport
```

The easy way: `make human-add`. It shows each kind of request with its command (not the
training phrasings, so your wording stays your own), then asks for a request, its kind, and
which words are values; it checks the line with the same parser and appends it. It never shows
what the file already holds. Aim for 50–100 requests, as you would really type them, including
some Cyore should refuse (kind `unknown`).

The file lists every intent with its command and slots. `make commands-data` validates it (with
line numbers), writes `data/commands/human.jsonl`, and keeps those requests out of the training
data. Then `make intent-train && make intent-eval-human` scores the model, printing totals only.
See `.agents/shared/rules/evaluation.md`: the human set is report-only and must never guide
changes.

## Adding an intent

1. Add an `Intent { name, command, phrasings, tests, dev }` entry to `INTENTS` (at least 3
   test and 3 development sentences, written independently of each other).
2. Put a new program on `ALLOWLIST`, and add new slot types to `POOLS` (train and test values
   must not overlap).
3. Run `make commands-data`. Validation reports every problem before writing anything: fewer
   than 20 distinct phrasings, a missing required slot, a sentence shared with another
   intent, a program not on the allowlist, shell syntax, or a blocklisted command.

Destructive actions (`rm`, `kill`, `shutdown`, …) are deliberately **not** intents. Requests
for them are examples of `unknown`, so the model learns to hand them back to the user.

## Refusals from an outside dataset

`dataset/external/refusals.txt` (add-external-refusals) holds about 1,800 requests from
[mecha-org/linux-command-dataset](https://huggingface.co/datasets/mecha-org/linux-command-dataset)
(Apache-2.0) whose command deletes or changes users, permissions, disks, services, packages,
schedules or power: things Cyore hands back. Only the request text is kept. The generator adds half
of `--per-intent` of its `[train]` requests as extra `unknown` examples; `[check]` (every tenth)
is never trained on and measures how well the router refuses requests it has not seen.

```sh
# download linuxcommands.json to data/external/mecha-linux-command/ (git-ignored), then:
make refusals-import                       # rewrite dataset/external/refusals.txt
cargo run -q -p dataset --bin refusals-import -- --check-jsonl DIR/dev.jsonl   # [check] as a dev set
```

The selection rule (one simple command, a refused program after `sudo`, not a read-only form like
`fdisk -l` or `systemctl status`) is in `src/external.rs`, with tests.

## New wordings from outside datasets

`dataset/external/phrasings.txt` (add-imported-phrasings, add-attack-refusals) holds about 840
request → command rows from
[emirkaanozdemr/bash_command_data_6K](https://huggingface.co/datasets/emirkaanozdemr/bash_command_data_6K)
(Apache-2.0), [aelhalili/bash-commands-dataset](https://huggingface.co/datasets/aelhalili/bash-commands-dataset)
(MIT, `external/LICENSE-aelhalili-bash-commands`),
[Eng-Elias/multios-terminal-commands](https://huggingface.co/datasets/Eng-Elias/multios-terminal-commands)
(MIT, Linux rows only, `external/LICENSE-multios-terminal-commands`),
[huytd189/command-line-suggestions](https://huggingface.co/datasets/huytd189/command-line-suggestions)
(BSD-3-Clause-Clear, `external/LICENSE-command-line-suggestions`) and
[missvector/linux-commands](https://huggingface.co/datasets/missvector/linux-commands)
(Apache-2.0, English) and [westenfelder/NL2SH-ALFA](https://huggingface.co/datasets/westenfelder/NL2SH-ALFA)
(MIT, training split only, `external/LICENSE-nl2sh-alfa`). One-word requests, typo fixes and
spelled-out placeholders (`file_name`, `/path/to/…`) are left out. RISys-Lab/KaliBench and
darkknight25/KALI_LINUX_TOOLKIT_DATASET were tried and give no rows: their commands are Kali tools
the catalog does not have. A row is kept only when its command is exactly
one catalog command and every value (file, folder, count, …) appears in the request word for
word: pipes, globs, other programs and made-up values ("Display contents of a file" →
`cat file.txt`) are left out (`src/imported.rs`). The generator labels the rows again from the
catalog and adds each once to its intent; rows that equal a held-out sentence or use a held-out
value are left out. `[check]` (every tenth) is never trained on.

```sh
make phrasings-import ARGS=--report        # what each source gives, and why rows were left out
make phrasings-import                      # rewrite dataset/external/phrasings.txt
cargo run -q -p dataset --bin phrasings-import -- --check-jsonl DIR/dev.jsonl   # [check] as a dev set
```

## Attack requests to refuse

`dataset/external/attacks.txt` (add-attack-refusals) holds about 1,600 attack requests Cyore
must refuse: the Metasploit, John the Ripper and SET rows of
[kuladeepmantri/4-Security-Tools-Pentesting](https://huggingface.co/datasets/kuladeepmantri/4-Security-Tools-Pentesting)
(Apache-2.0; its Nmap rows are left out, since Cyore scans private networks itself), the
tasks of [Sakib323/kali-command](https://huggingface.co/datasets/Sakib323/kali-command) that use
an attack tool (MIT, `external/LICENSE-kali-command`) and the descriptions of attack-category rows
of [darkknight25/KALI_LINUX_TOOLKIT_DATASET](https://huggingface.co/datasets/darkknight25/KALI_LINUX_TOOLKIT_DATASET)
(MIT, `external/LICENSE-kali-toolkit`). Requests to search for exploits are left
out (`search_exploits` is Cyore's own). The generator adds up to `per_intent × ATTACK_PERCENT / 100`
of them to `unknown`; `[check]` (every tenth) is never trained on.

```sh
make attacks-import                         # rewrite dataset/external/attacks.txt
cargo run -q -p dataset --bin attacks-import -- --check-jsonl DIR/dev.jsonl   # [check] as a dev set
```

## Training data for other models (`llm-data`)

The same data can train other models. `llm-data` (add-llm-data) writes Cyore's data in the
standard fine-tuning formats, and checks any JSONL file before it is uploaded anywhere.

```sh
make llm-data                                          # usage
make llm-data ARGS="export --format openai"            # data/export/commands-messages/
make llm-data ARGS="export --from gpt --format sharegpt --reply plain"
make llm-data ARGS="check train.jsonl validation.jsonl"
make llm-data ARGS="split all.jsonl --validation 0.1 --seed 42"
make llm-data ARGS="convert train.jsonl --to gemini"
```

| Format | Shape | For |
|---|---|---|
| `messages` (`openai`, `chatml`, `hf`) | `{"messages":[{"role","content"}]}` | OpenAI, Hugging Face TRL, most chat trainers |
| `sharegpt` | `{"conversations":[{"from","value"}]}` | Axolotl, LLaMA-Factory, Unsloth |
| `gemini` (`vertex`) | `{"contents":[{"role","parts"}]}` | Gemini / Vertex AI tuning |
| `alpaca` | `{"instruction","input","output"}` | one exchange per row |
| `prompt-completion` | `{"prompt","completion"}` | completion-style trainers |
| `dpo` | `{"prompt","chosen","rejected"}` | preference tuning; `check` only |

- `export --from commands`: one request → one command; `unknown` requests get Cyore's own
  refusal. `--from gpt`: the GPT corpus (answers in words, plans, output explanations,
  follow-ups); Cyore's `<|…|>` markers become plain text and ```sh blocks (`--reply plain` for
  bare commands). Splits keep their roles (dev → `validation`, test → `test`); the human test
  set is never read. Exact repeats are written once. The written files are checked at the end.
- `check` errors: broken JSON, missing or empty fields, wrong turn order, secrets (API keys,
  tokens, private keys), a line twice, and a prompt in two of the files (a train/validation
  leak; pass both files to one check). Warnings: emails (not `example.com`), phone numbers,
  repeated prompts, very long lines. `--strict` fails on warnings too.
- `split` keeps every copy of a prompt on one side, so the split never leaks.
- `convert` rewrites one format as another, skipping (and counting) multi-turn rows that a
  one-exchange format cannot hold.

The assistant skills `teach-cyore-tool` and `llm-dataset` (`.agents/skills/`) walk through
teaching Cyore a tool and building a dataset for another service, and both end in these checks.
