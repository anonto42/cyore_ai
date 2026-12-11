# Tasks

## 1. Model and data
- [x] 1.1 `conversation_prompt`, `reply_in_context_streaming`, `meta.turns` (tests)
- [x] 1.2 `dialogues.rs`: follow-ups and chains; corpus sizes; dev-only phrasings (tests)
- [ ] 1.3 Retrain the GPT with conversations (with the Rust examples): running, `data/models/gpt-rust`

## 2. Agent
- [x] 2.1 Turns in `Memory`; recorded for every step (tests)
- [x] 2.2 `conversation.rs`: append, read (damaged last line), list, keep 50 (tests)
- [x] 2.3 `--continue`, `/resume`, `/resume N`, `/clear` starts anew (tests)
- [x] 2.4 The model gets earlier turns (`answer_with`); `/context` (tests)

## 3. Finish
- [x] 3.1 Docs, CHANGELOG; `make check`; `openspec validate add-conversation-context --strict`
