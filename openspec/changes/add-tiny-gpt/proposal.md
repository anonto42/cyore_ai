# A tiny GPT brain (write commands, explain output, plan, chat)

## Why

Both of Cyore's brains are classifiers in disguise. The seq2seq transformer (≈240K parameters,
273 KB int8) can only write from 131 command-template tokens, and the joint model only picks one
of 82 intents. Neither can say a sentence. So Cyore cannot explain what a command's output means,
break a goal into steps, or answer a question in its own words. The owner wants the brain to work
"more like GPT", while keeping the binary as light as possible.

The next step in the README plan (Stage 1 "Architecture Survey" → Karpathy's Zero to Hero) is
exactly this: a decoder-only transformer that predicts the next token. Small-model research
(TinyStories, 2023) shows that a few million parameters are enough for fluent text when the
domain is narrow. Cyore's domain (terminal commands, their output, the tools it allows) is narrow.

## What Changes

- **A byte-level BPE tokenizer, written from scratch** (`intent/src/bpe.rs`, std only): it learns
  ≈2,000 merges from the training corpus, so the model can read and write any text: paths,
  numbers, command output, sentences. Encoding then decoding gives back the exact bytes.
- **A decoder-only GPT** (`intent/src/gpt.rs`, Burn 0.22, `flex` CPU): token and position
  embeddings, N pre-norm blocks (causal self-attention + GELU MLP), and an output head tied to
  the token embedding. There are two sizes: `small` (≈2M parameters, the default) and `base`
  (≈5M). After int8 quantization they are ≈2–5 MB.
- **A chat-format training corpus** (`dataset`, `make gpt-data`): every example is a transcript
  with special tokens: `<|user|>`, `<|cyore|>`, `<|cmd|>…<|/cmd|>`, `<|output|>`, `<|step|>`,
  `<|end|>`. The corpus is built from:
  1. the existing command dataset (train split only), so the model writes commands;
  2. hand-written explanation cards for each allowlisted program (what it does, common flags,
     what is safe), for answers and chat;
  3. seeded synthetic outputs for about 10 common read-only commands (`df -h`, `free -h`, `ps`,
     `ls -la`, `du`, `uptime`, `ip addr`, `ss -tln`, `git status`, `uname -a`), each paired with
     an explanation built from the generated values, so the model learns to read output and
     quote its numbers;
  4. multi-step plans composed from catalog intents, with hand-written goal phrasings.
- **Training, evaluation and packaging**: `intent train-gpt | eval-gpt | predict-gpt |
  quantize-gpt | chat-gpt`, with the model in `data/models/gpt/`. Training uses the seeded
  in-repo `Rng`, AdamW, warmup + cosine learning rate, and loss on Cyore's turns only.
  `agent/build.rs` embeds `model-q8.bpk` when it exists.
- **A `gpt` brain in the agent**: `cyore --brain gpt` and `/brain gpt`. The GPT does four jobs:
  - *write a command*: the text inside `<|cmd|>…<|/cmd|>` becomes a proposal;
  - *explain output*: `/explain` or "what does this mean?" after a command ran gives the last
    output to the model;
  - *plan*: a bigger goal becomes `<|step|>` commands, and each step is shown and confirmed;
  - *chat*: a plain-English answer, shown as text.
- **The default brain does not change in this change.** The GPT joins the fallback chain. It
  becomes the default only if it matches or beats the current default on the dev command
  accuracy, and only when the owner decides.

### Non-goals

- No pretrained weights, no downloaded model and no remote LLM. Everything is Cyore's own model,
  trained here and built into the one file. (A downloaded or remote brain may plug into the same
  `Interpreter` trait later, as a separate change.)
- No general-knowledge chatbot. The GPT knows only what the corpus teaches (commands, their
  output, the allowed tools, Cyore itself). For anything else it says that it does not know.
  Web research stays the tool for world questions.
- No new crate. The BPE is std only. The model, training and quantization use Burn, which is
  already a dependency.
- No GPU path. Training and inference stay CPU-only.

### Invariants

- **Human in the loop.** Only text inside `<|cmd|>…<|/cmd|>` can ever become a command. It goes
  through `safety::check` / `check_with` like every other proposal and needs `y`. Free text and
  explanations are only shown and are never run. In a plan, every step is checked and confirmed
  on its own.
- **Footprint.** With all three brains, `cyore` stays ≤ 30 MB, peak RAM stays < 100 MB, and the
  `small` model adds ≤ 8 MB.
- **Honest evaluation.** The model is tuned only on dev. Test is looked at once, at the end. The
  command accuracy is computed by the same code as the other brains. `human_test.txt` is never
  read.
- **Reproducibility.** The same seed and corpus give the same tokenizer, the same weights and the
  same greedy outputs.
- **Correct gradients.** A finite-difference check proves autodiff's gradients on a tiny GPT, and
  a test proves that future tokens never leak through the causal mask.

## Stage

Stage 2 (build your own model: the "go advanced with a tiny transformer" step, now decoder-only),
with its Stage 3 agent hook-up and Stage 4 quantize-and-embed packaging.

## Overlap

There is no overlap with the active changes (`add-agent-memory`, `add-deeper-research`,
`add-device-tools`, `add-easy-install`, `add-fullscreen-viewport`, `add-learn-tool`,
`add-research-graph`, `add-rich-tui`, `add-web-research`, `add-web-search`,
`improve-topic-coverage`). The corpus reads the catalog that `improve-topic-coverage` changed, but
it does not change the catalog.

## Impact

- Affected specs: `command-model` (ADDED: tokenizer, GPT model, corpus, CLI, evaluation),
  `command-dataset` (ADDED: GPT corpus), `command-agent` (MODIFIED: choosing the brain; ADDED:
  explain output, plans, chat answers).
- Affected code: new `intent/src/bpe.rs`, `intent/src/gpt.rs`, `intent/src/gpt_train.rs`;
  `intent/src/main.rs` (subcommands); new `dataset/src/corpus.rs` (+ `outputs.rs` for the
  synthetic outputs, `cards.rs` for the explanation cards); `agent/build.rs`,
  `agent/src/embedded.rs`, `agent/src/tools.rs` (`GptInterpreter`, chain fallback),
  `agent/src/agent.rs` (`/explain`, plans, chat text); help and `/status`; `Makefile`
  (`gpt-data`, `gpt`, release training).
- Docs: `README.md`, `intent/README.md`, `agent/README.md`, `CHANGELOG.md`,
  `.agents/shared/memory/project-status.md`.
