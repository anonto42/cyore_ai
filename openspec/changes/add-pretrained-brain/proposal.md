# A small pretrained model as Cyore's second brain

## Why

The tiny GPT (2.4M weights, trained from zero) is the weak brain: about 72% dev command accuracy,
no working conversation memory, and explanations that had to be hidden. A model this small has
no general knowledge of language, and more training on our own data will not add it. The router is
not the problem (about 91% dev command accuracy, 0.14 MB) and stays first.

Open models already learned language from huge datasets. Measured on 2026-12-26 with **no
training**, on 120 seeded-random dev requests (Ryzen 5 5600G, CPU, llama.cpp b13718, Q4_K_M), giving the
model the 8 nearest training examples and letting it write only valid command forms:

| Model | File | Free output | Only valid commands | RAM, low-memory settings | Writes | License |
|---|---|---|---|---|---|---|
| **Qwen3.5-0.8B** | 533 MB | 82.5% | **92.5%** | 723 MB | 42 tok/s | Apache-2.0 |
| **LFM2.5-230M** | 153 MB | 48.3% | 80.8% | **213 MB** | 147 tok/s | LFM 1.0 (free under $10M revenue) |
| LFM2.5-350M | 229 MB | 16.7% | 50.0% | 290 MB | 98 tok/s | LFM 1.0 |
| Granite-4.0-H-350M | 223 MB | 38.3% | not run | not run | not run | Apache-2.0 |

RAM is the peak of the whole llama-server process, model file included. Speeds use 4 threads.

**Correction, full dev set (503 requests, 470 commands, 33 unsupported), int8 router, Qwen with
the same examples and grammar plus 3 refusal examples:**

| Brain | Right commands | Wrong command shown | Unsupported given a command | Time |
|---|---|---|---|---|
| Router alone (0.7) | 88.3% | 7 | 1 of 33 | 4 ms |
| Qwen alone (0.5) | 85.5% | 23 | 4 of 33 | about 1-2 s |
| Router, then Qwen (0.5) | **94.3%** | 10 | 2 of 33 | 0.6 s for the 80 of 503 Qwen got |

The 92.5% above came from 120 requests and was too high: Qwen alone is not better than the
router. Together they are better than either.

Limits of the first measurement: 120 requests (about ±5 points at 92%); the router and GPT figures are
from the full dev set, so they are not like for like; the score is for all requests, not only the
hard ones the router passes on. LFM2.5-350M scoring below its smaller sibling is unexplained.
Phase 1 closes these gaps before any agent code is written.

## What Changes

- New optional second brain: **Qwen3.5-0.8B Q4_K_M** (default). The router answers first; the model is started only when it is unsure.
- The engine is llama.cpp's `llama-server` as a child process, not linked into `cyore`.
- Retrieval: the 8 nearest catalog examples go in the prompt. A grammar limits output to those
  command forms, with values copied from the request, or `unknown`.
- `cyore model install|status|remove`: shown, confirmed, SHA-256 checked download.
- The tiny GPT is no longer used by `cyore`; its code stays as the learning milestone. Its
  multi-step plans for one goal are gone for now.
- `safety.rs` and "nothing runs without `y`" do not change.

## Decision for the owner

Invariant 5 says under 100 MB of RAM and one 5-30 MB binary. No useful pretrained model tested
fits in 100 MB. This change keeps the base install inside the limit and makes the bigger brain an
optional download with its own limit of 800 MB while it answers. Accepted 2026-12-26; AGENTS.md says so.

## Impact

- Specs: `command-agent`. Code: `agent/` (new `llm/` module, `main.rs`, `tools.rs`), `dataset/`
  (example index), install scripts, release workflow.
