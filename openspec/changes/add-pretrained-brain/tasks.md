# Tasks

## 1. Prove it (stop here if it fails)
- [x] 1.1 Score both models on the full dev set, and on only the requests the router passes on
- [ ] 1.2 Score the tiny GPT on those same requests; gate: the new brain is at least 10 points better
- [x] 1.3 Score false commands on `unknown` requests; gate: no worse than today's routed pair
- [ ] 1.4 Measure RAM and seconds per request on the ARM64 tablet; gate: 5 s or less
- [x] 1.5 LFM2.5-350M dropped
- [x] 1.6 Owner accepts the new memory limits; update invariant 5 in AGENTS.md

## 2. Engine
- [x] 2.1 `agent/src/llm/server.rs`: start, health check, timeout, idle stop, stop on exit
- [x] 2.2 `agent/src/llm/client.rs`: minimal local HTTP client (std + serde_json)
- [x] 2.3 Tests with a fake server: slow, crashed, bad reply -> falls back, never panics

## 3. Brain
- [x] 3.1 Compact example index from the catalog and learned tools (`skills.txt`)
- [x] 3.2 Grammar built from the retrieved templates; tests for quotes, spaces, options as values
- [x] 3.3 `Routed` (brain.rs) asks Qwen after the router
- [x] 3.4 Confidence threshold chosen on dev only; `make brain-eval`

## 4. Install
- [x] 4.1 `cyore model install|status|remove`, pinned URL, size and SHA-256, one `y`
- [x] 4.2 Pinned llama-server for Linux x64/ARM64, macOS, Windows

## 5. Smarter agent (only after 3 is measured)
- [ ] 5.1 Follow-ups and multi-step plans, each measured on dev before it is turned on
- [ ] 5.2 Answers in words from notes, manuals and web pages, shown only when grounded in the text
- [ ] 5.3 LoRA fine-tune on the `llm-data` export, only if dev errors show it is needed

## 6. Finish
- [ ] 6.1 `make check`, `make scenarios`, one test-set look, human set by totals only
- [x] 6.2 README, AGENTS.md, project status, safety rules (model server, model download)
