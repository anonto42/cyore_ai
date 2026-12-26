# Change: Requests that refer to the conversation

## Why
"try docs instead", "how big is it" and "explain that more simply" were read on their own, so Cyore
did not understand them or proposed a wrong command (`head -n 20 it`).

## What Changes
- The follow-up rule also takes looser forms ("try docs instead", "and docs too please").
- "it", "that", "them" become the file or folder of the last command; the router then reads the
  whole request. A command is never proposed with a pronoun as its file name.
- "why?" and "explain that more simply" explain the last command from the built-in table, or
  have Qwen say the last answer in other words.
- Every other request is read on its own, as before.
- `make chat-eval` measures follow-ups, and that unrelated requests do not change.

Considered and dropped: letting Qwen write the command from the earlier turns. On 150 held-out
follow-ups it got 68 right and 30 wrong; the rule gets 149 right and none wrong.

## Impact
- Affected specs: command-agent
- Affected code: `agent/src/{brain,tools,agent}.rs`, `agent/src/qwen/mod.rs`, `agent/scenarios/chat.txt`
