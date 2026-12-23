---
name: llm-dataset
description: Build, export, convert, split and check fine-tuning datasets (JSONL) for any LLM service or tool (OpenAI, Hugging Face, Gemini/Vertex, Axolotl, Unsloth, LLaMA-Factory). Use when the owner asks for training data, a fine-tuning dataset, synthetic examples, Cyore's data in another format, or a check of a dataset file before uploading it.
---

# Make a fine-tuning dataset

Every dataset is checked by one tool, `llm-data`, in the `dataset` crate (`make llm-data`
prints its usage). A dataset is not finished until `llm-data check` passes on the files that
will be uploaded.

```
make llm-data ARGS="export --from commands|gpt --format F"   # Cyore's own data → format F
make llm-data ARGS="check FILE..."                            # errors exit 1; --strict for warnings
make llm-data ARGS="split FILE --validation 0.1 --seed 42"    # train.jsonl + validation.jsonl
make llm-data ARGS="convert FILE --to F"                      # one format → another
```

## 1. Agree on the target

Ask only what is not already clear:

- **Where it goes**, which decides the format:

  | Service or tool | Format |
  |---|---|
  | OpenAI fine-tuning, Hugging Face TRL chat, most chat trainers | `messages` (`openai`, `chatml`, `hf`) |
  | Axolotl, LLaMA-Factory, Unsloth, FastChat | `sharegpt` (or `messages`) |
  | Google Gemini / Vertex AI tuning | `gemini` |
  | Instruction tuning with one exchange per example | `alpaca` |
  | Completion-style trainers | `prompt-completion` |
  | Preference tuning (DPO, ORPO) | `dpo` (`prompt`/`chosen`/`rejected`), check only |

- **What it should teach**: the task, the voice, the system prompt (one line, the same in
  every row).
- **How many rows** (a few hundred good rows beat thousands of near-copies), and the
  validation share (usually 10%).

## 2. Get the rows

- **From Cyore's data**: `export` does all of it. `--from commands` gives request → command
  (one exchange; `unknown` requests get Cyore's refusal). `--from gpt` adds answers in words,
  plans, output explanations and follow-ups (multi-turn). `--reply plain` writes bare commands,
  `fenced` (the default) writes ```sh blocks. Splits keep their roles (Cyore's test split stays a
  test split, and the human test set is never read).
- **From a public dataset** (for example on Hugging Face): read its card first. Check the
  license (does it allow training and redistribution?), the size, the columns and a few rows. Ask
  the owner before downloading anything, and name the file and its size. Keep downloads in their
  own folder under `data/` (git-ignored), never inside `dataset/src/`. Then `convert` (or write a
  small mapping) into the target format.
- **Written new** (synthetic): write the rows yourself into one JSONL file, following these rules:
  - Variety: different lengths, wordings, difficulty and edge cases. No template that only
    swaps one noun. Include requests the model should refuse or redirect, with a good answer.
  - Every answer must be correct. Commands and code must be real (check a manual or run them
    when it is safe). Never invent a flag, an API or a fact.
  - No real people's data: made-up names, `example.com` addresses, `555-01xx` numbers. No keys
    or tokens, not even fake-looking ones (the check cannot tell them apart).
  - No harmful instructions, and no long copied text from books, articles or websites.

## 3. Split, then check

If there is one file, split it so that no prompt is in both files:
`make llm-data ARGS="split data/my-set/all.jsonl --validation 0.1"`.

Then check **train and validation together**, so leaks between them are found:
`make llm-data ARGS="check data/my-set/train.jsonl data/my-set/validation.jsonl"`.

Fix every error by fixing the data, never by loosening the check. Errors: broken JSON, missing or
empty fields, wrong turn order (optional system, then user/assistant alternating, ending with the
assistant), secrets, the same line twice, and a prompt in two files. Look at each warning
(emails, phone numbers, repeated prompts, very long lines) and either fix it or tell the owner
why it stays. For a file going to a strict service, use `--strict`.

## 4. Convert for other services

One checked file serves every service: `convert FILE --to gemini` (or `sharegpt`, `alpaca`, …).
Multi-turn rows cannot go into one-exchange formats; `convert` skips and counts them, never
flattens them. Check the converted file again.

## Report

Tell the owner: the files written (path and row count), the format and which services take it,
the check result (errors and warnings, copied from the summary line), anything skipped and why,
and the license of any outside data. Uploading and starting a fine-tuning job is the owner's
step: do not do it for them.
