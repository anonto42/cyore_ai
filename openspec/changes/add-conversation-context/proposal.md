# Conversation context: saved conversations, resume, and a model that sees earlier turns

## Why

The owner asked (2026-12-11) for context management like current coding agents: the conversation
remembered reliably, not lost when Cyore closes, and used by the model. Today the GPT sees each
request alone (`<|user|>request<|cyore|>`); only rule-based tools (follow-ups, refinements, `again`)
look at the last command, and nothing of the conversation survives quitting.

## What Changes

1. **Saved conversations.** Every finished turn (the request, what Cyore answered or proposed,
   the outcome, the output, capped) is appended as one JSON line to
   `~/.config/cyore/conversations/<started>.jsonl` the moment it ends, so a crash or power cut
   loses at most the turn in progress. A damaged last line is skipped when reading. At most 50
   conversations are kept. Nothing is saved in a dry run.
2. **Resume.** `cyore --continue` reopens the newest conversation; `/resume` lists recent ones
   and `/resume N` reopens one: its turns are shown again, and the follow-up memory (commands,
   outcomes, last output) and the model's context are restored. New turns go on in the same file.
   `/clear` starts a new conversation.
3. **The model sees earlier turns.** A GPT trained on conversations (its `meta.json` says
   `turns: true`) gets the newest earlier turns before the request, in the transcript format it
   was trained on, as many as fit in half its context; older turns are dropped from the prompt
   (never from the saved file). A model trained without conversations keeps getting the request
   alone, so the models trained before this change behave as before.
4. **`/context`** says how many turns the conversation has, how many the model sees now and how
   many tokens of its context they take.
5. **Training data.** The GPT corpus gains multi-turn transcripts: follow-ups that need the
   earlier turn ("show the files in Downloads" … "what about Documents?" → the same command for
   Documents, with made-up names) and chains of unrelated turns (the history must not change an
   unrelated answer). Held-out follow-up phrasings go to dev only.

## Safety

Context is text in the prompt only. A command still comes only from `<|cmd|>` in the newest
reply, and passes the same safety check and `y`. Saved conversations hold what was on screen and
are kept in the user's config folder; they are never sent anywhere.

## Impact

- intent: `gpt.rs` (`conversation_prompt`, `reply_in_context_streaming`, `meta.turns`),
  `gpt_cli.rs` (sets `turns`).
- dataset: `gpt/dialogues.rs` (new), `gpt/corpus.rs`.
- agent: `conversation.rs` (new: the store), `memory.rs` (turns), `tools.rs` (`answer_with`),
  `agent.rs` (recording, `/resume`, `/context`, `/clear`), `main.rs` (`--continue`).
