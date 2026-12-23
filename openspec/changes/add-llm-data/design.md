# Design: add-llm-data

## 1. One conversation type in the middle

Every format is read into, and written from, one type:

```
Conversation { system: Option<String>, turns: Vec<Turn { user, assistant }> }
```

`export` = Cyore source → Conversation → format. `convert` = format → Conversation → format.
`check` = format → Conversation (the schema check is the reading itself) plus text checks.
So N formats need N readers and N writers, not N×N converters.

DPO (`prompt`/`chosen`/`rejected`) does not fit one conversation: it is two answers to one
prompt. It is checked by its own reader and is never converted.

## 2. Formats

| name (aliases) | line shape | multi-turn |
|---|---|---|
| `messages` (`openai`, `chatml`, `hf`) | `{"messages":[{"role":"system"|"user"|"assistant","content":…}]}` | yes |
| `sharegpt` | `{"conversations":[{"from":"system"|"human"|"gpt","value":…}]}` | yes |
| `gemini` (`vertex`) | `{"systemInstruction":{"role":"system","parts":[{"text":…}]},"contents":[{"role":"user"|"model","parts":[{"text":…}]}]}` | yes |
| `alpaca` | `{"instruction":…,"input":"","output":…}` | no |
| `prompt-completion` | `{"prompt":…,"completion":…}` | no |
| `dpo` (check only) | `{"prompt":…,"chosen":…,"rejected":…}` | no |

A multi-turn conversation written to a single-turn format is skipped and counted, never
flattened silently. `alpaca` and `prompt-completion` have no system field; the system prompt is
dropped for them (and the CLI says so).

`check --format auto` detects the format from the first line's keys.

## 3. From Cyore's data to a conversation

- Command dataset line → one turn: user = `text`; assistant = the command, written as a fenced
  `sh` block (`--reply fenced`, default) or the bare command (`--reply plain`). An `unknown`
  example (command `null`) gets Cyore's own first out-of-domain reply
  (`cards::OUT_OF_DOMAIN_REPLIES[0]`), so the exported data teaches the same refusal.
- GPT transcript line → unescape (`\n`, `\\`, the rule of `corpus::escape_line`), then split on
  the markers: each `<|user|>…<|cyore|>…<|end|>` is a turn. A leading `<|output|>X` becomes part
  of the next user message ("Output of the last command:" + fenced X + the question). In a
  reply, `<|cmd|>c<|/cmd|>` becomes the command in the chosen reply style, and `<|step|>`s become
  a numbered list of steps.
- System prompt: `--system TEXT`, default a one-line description of Cyore; `--system ""` for none.

Splits: commands `train/dev/test.jsonl` → `train/validation/test.jsonl`; GPT `train/dev.txt` →
`train/validation.jsonl`. Output goes to `data/export/<source>-<format>/` (git-ignored with
`data/`). Files are written atomically (tmp + rename), like the generator.

## 4. Checks

Errors (exit 1):
- a line that is not JSON, or not an object;
- missing or empty required fields, wrong types, bad roles or turn order (optional system
  first, then user/assistant alternating, starting with user, ending with assistant);
- a secret: `sk-` / `sk-ant-` keys, `ghp_`/`gho_`/`github_pat_`, `AKIA` + 16 capitals/digits,
  `xoxb-`/`xoxp-`, `AIza` + 35, `-----BEGIN … PRIVATE KEY-----`;
- the exact same line twice in a file;
- the same first prompt in two different files given to one `check` (a leak between splits).

Warnings (exit 1 only with `--strict`):
- an email address, or a phone number in a common written shape (`555-123-4567`,
  `(555) 123-4567`, `+44 20 7946 0958`);
- the same first prompt twice in one file (sometimes intended, as in DPO);
- a line longer than `--max-chars` (default 32 000).

No regex crate: the matchers are small hand-written scanners, each with tests, and they choose
precision over recall (a check that cries wolf on every `ps` output gets ignored). Shapes like
dates (`2024-01-15`), IPs and process tables must not match the phone rule.

## 5. Split

`split FILE --validation 0.1 --seed 42`: group lines by their normalised first prompt, shuffle
the groups with `random::Rng`, and fill validation with whole groups until it holds the
requested share. Every copy of a prompt lands on one side, so `check train.jsonl
validation.jsonl` finds no leak.

## 6. Skills

Skills are instructions for an assistant, so they live with the other tool-neutral agent files
in `.agents/skills/<name>/SKILL.md`. Claude Code reads `.claude/skills/`, so a relative link
(`.claude/skills/<name>` → `../../.agents/skills/<name>`) points there; it is one file, not a copy.
The skills hold steps and refer to `.agents/shared/rules/` for the rules, so no rule is
written twice.
