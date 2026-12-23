---
name: teach-cyore-tool
description: Teach Cyore a new command-line tool or service by making its training data, either as a quick learned tool (skills.txt) or as catalog intents for the shipped models. Use when the owner asks to add, teach or support a tool, program or service in Cyore ("teach cyore docker", "make cyore know ffmpeg", "add training data for jq").
---

# Teach Cyore a tool

Cyore learns a tool from *forms*: a plain-English request paired with the exact command it means.
There are two ways in. Pick one with the owner before writing anything.

| | A. Learned tool (`skills.txt`) | B. Catalog intent (`dataset/src/catalog.rs`) |
|---|---|---|
| Who gets it | This machine (the owner's own Cyore) | Everyone, in the next release |
| Effort | Minutes: a few `phrase = command` lines | An OpenSpec change, phrasings, held-out sentences, retraining |
| Safety | The program runs only in its learned forms (`safety::check_with`) | Program goes on both allowlists; the agent's rules apply |
| Pick it when | One person's tool, or a first try | A common tool most users would ask about |

When unsure, start with A: it can be promoted to B later.

## Read first

- `.agents/shared/rules/safety.md`: what may never run. Tools that reach other people's machines
  or data (scanners, OSINT) need their own OpenSpec proposal and rules first.
- `.agents/shared/rules/evaluation.md` before touching the catalog (path B).
- `dataset/README.md`, sections "The catalog" and "Adding an intent".

## Never teach

- Programs in `NEVER_LEARN` (`agent/src/safety.rs`): shells, interpreters, `sudo`, package
  managers, anything that runs other code. Check the list; do not guess.
- Destructive or state-changing forms (`rm`, `kill`, `docker rm`, `git push --force`, writes to
  devices). Requests like these are `unknown` examples on purpose.
- Shell syntax in a command: no `|`, `>`, `<`, `;`, `&`, `$(`, or backticks. Cyore runs
  commands without a shell.

## Steps

1. **Find the real forms.** Read the tool's own manual (`man -P cat <tool>` or `<tool> --help`)
   and pick 5–15 read-only, everyday commands. Never invent a flag: every command must be one the
   manual documents. Prefer the forms a person would actually ask for.

2. **Write a request for each form**, the way the owner would type it. Placeholders must be slot
   pool names from `POOLS` in `dataset/src/catalog.rs` (today: `dir file ext count url pattern
   dirname text host process program exploit_term topic`), the same in the phrase and the
   command. Show the owner the table (request → command) and get a yes before writing files.

3. **Path A: learned tool.** Add a section to the owner's skills file
   (`${XDG_CONFIG_HOME:-~/.config}/cyore/skills.txt`; format in `dataset/src/learned.rs`):

   ```
   [jq]
   pretty print {file} as json = jq . {file}
   list the keys in {file} = jq keys {file}
   ```

   Inside Cyore the same is `learn jq`, then `teach jq <phrase> = <command>`, or let Cyore read
   the manual and propose forms. Then run `make commands-data` (the Makefile adds this skills
   file by itself). Read every "learned form skipped" warning and fix the form, never the check.
   To make the local models know the tool: `make router-train && make router-quantize`
   (about a minute); the GPT (`make gpt-data`, then hours of `make gpt-train`) only when asked.

4. **Path B: catalog intent.** First an OpenSpec change (`.agents/skills/openspec-propose`).
   Then, per intent in `dataset/src/catalog.rs`: a command template, at least 20 distinct
   phrasings from the grammar lines, at least 3 `tests` and 3 `dev` sentences written
   separately from the phrasings (never near-copies). Add the program to `ALLOWLIST` in
   `dataset/src/catalog.rs` *and* `agent/src/safety.rs` (a test checks they agree), and new
   slot values to `POOLS` with train and test values that do not overlap.
   Run `make commands-data`: validation lists every problem before writing anything.
   Retrain and quantize the router (`make router-train && make router-quantize`); compare with
   `make router-seeds` means, never a single seed. Then `make scenarios`.

5. **Verify.** `make check` must be green. For path A, run `cyore` and ask two of the new
   requests in words the forms do not use; each command must be shown and need `y`.

6. **Optional: share the data.** To use the same forms with another model, export them:
   `make llm-data ARGS="export --format openai"` (see the `llm-dataset` skill).

## Report

Tell the owner: which path, the forms added (request → command), what validation skipped and
why, and which models were retrained. If something was left out on purpose (a destructive form,
a flag the manual does not have), say so.
