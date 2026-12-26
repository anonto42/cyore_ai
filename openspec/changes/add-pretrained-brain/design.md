# Design

## Flow

```
request -> router (0.14 MB, always loaded) -- sure --> command
              | unsure
              v
        8 nearest examples -> small LLM + grammar -> command or `unknown`
              v
        safety::check -> shown -> y -> run
```

## Decisions

1. **Pretrained, not from zero.** Stage 1 and the router keep the from-scratch learning value.
2. **Retrieval + grammar before fine-tuning.** The right intent was among the 8 examples for 99.2%
   of requests, so the model chooses rather than remembers. A new or learned tool works at once
   by adding examples, with no retraining. The grammar gave +10 points (Qwen) and +32 (LFM2.5-230M).
3. **Child process, not a linked library.** `cyore` stays pure Rust and small, a model crash cannot
   take the agent down, and stopping the process returns all memory. It listens on a Unix socket
   (loopback port with a random API key on Windows), never on the network. The agent
   starts it itself from a fixed path and arguments; it is not on the command allowlist.
4. **Memory techniques, in order of effect.**
   - Q4_K_M weights, memory-mapped (the system can drop those pages under pressure).
   - `--no-repack`, context 1024, 8-bit KV cache, batch 256/128: 912 -> 723 MB for Qwen,
     326 -> 213 MB for LFM2.5-230M, with no speed loss measured on this PC. ARM must be measured.
   - Start on first unsure request, stop after 2 idle minutes: about 0 MB most of the time.
   - Later: shrink the vocabulary, or try Q3. Accept only if dev accuracy holds.
5. **Which model.** Only Qwen3.5-0.8B: LFM2.5-230M needs a third of the memory but was clearly
   weaker, and a second model would double the testing. Too little memory: router only.

## Not chosen

- **colibri** (github.com/JustVugg/colibri, Apache-2.0): it streams the experts of very large MoE
  models from disk. Its README asks for at least 8 GB of RAM and 22 GB of disk. A 0.8B dense model
  has no experts to stream. The idea worth keeping is choosing the model by measuring the machine.
- **Ollama**: a second service around the same llama.cpp engine.
- **Partial GPU offload, split inference**: target machines have no GPU; split needs a network.
- **Pruning / distillation**: costly training; retrieval already closes most of the gap.
- **A 7B model**: about 4-5 GB of RAM, outside the goal.

## Risks

- The model can pick a wrong but valid command (dev: "please erase the file error.log" ->
  `touch error.log`). The router's sure `unknown` still blocks commands, the model needs its own
  confidence threshold, and `y` is always required.
- Slow ARM: a full prompt may take seconds on the tablet. Measured in phase 1 before committing.
