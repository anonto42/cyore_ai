# Design: a router in front of specialist brains

## 1. The pieces

```
request ─► router (joint BiGRU, ~0.4 MB int8, ~ms)
             │ intent i, confidence p, slot tags
             ├─ i is a command intent, p ≥ θ, every required slot found
             │      └─► template(i).fill(slots)  ─► command proposal   (command specialist)
             └─ otherwise
                    ├─ GPT built in ─► GPT answer: words | plan | command   (words/plan specialist)
                    └─ no GPT       ─► the router's prediction (reason: unsure / unsupported / missing slot)

output question ("what does this mean?") ─► GPT explain (unchanged)
"a; then b" ─► steps.rs splits ─► each step routed as above (unchanged)
```

Every proposal, from either path, goes through `safety::check` and the `y` confirmation.

## 2. The router's math (restored, unchanged)

The model is the add-intent-model / add-char-ngrams joint network; its derivation is in the
archived `2026-12-01-add-intent-model` and `2026-11-30-add-char-ngrams` designs. In short, for a
request of n tokens w₁…wₙ:

- word vectors: eₜ = E[wₜ] + (1/|Gₜ|) Σ_{g∈Gₜ} N[g]   (Gₜ = the token's hashed character n-grams;
  the second term is 0 when n-grams are off)
- context: hₜ = [GRU→(e₁…eₜ) ; GRU←(eₜ…eₙ)]  ∈ ℝ^{2·d_hidden}
- intent: s = (1/n) Σₜ hₜ,  P(intent) = softmax(W_I s + b_I)
- slot tag per token: P(tagₜ) = softmax(W_T hₜ + b_T)
- loss: L = CE(intent) + (1/n) Σₜ CE(tagₜ), minimised with Adam; Burn's autodiff computes the
  gradients (the GRU and linear layers are Burn's, already gradient-checked upstream; our
  `mean_of_pieces` has a masked-mean test).

The epoch kept is the one with the best development exact match (intent and every slot tag
right), with early stopping (patience 8). Word dropout 0.1, seed 42.

## 3. The routing rule

```
route(r) = Router    if r.intent ≠ unknown ∧ r.intent ≠ about_cyore
                        ∧ r.confidence ≥ θ ∧ r.command is Some
           GPT       otherwise, when a GPT is present
           Router    otherwise (its reason explains)
```

θ is the agent's `--threshold` (default 0.7), the same gate the router used as a brain before.
`decode` already returns `command = None` for `unknown`, low confidence and missing slots, so the
rule is "the router made a command → use it". `about_cyore` has a template that the agent answers
itself, so it follows the router too when confident (no change from today's handling of that
intent's command).

Why not ask both and pick the surer? A GPT call costs a full generation (hundreds of ms on a small
CPU); the router costs a few ms. Routing first means most command requests never wake the GPT.

## 4. Typo correction

The agent corrects unknown words against `known_words()`. The routed brain returns the sorted,
deduplicated union of the router's vocabulary and the GPT's word list, computed once at start.

## 5. Packaging

`build.rs` writes `router-q8.bpk` and `router-meta.json` into OUT_DIR (real files or empty
placeholders), next to the three GPT files. `embedded.rs` exposes `router()` and `gpt()`; each is
`None` when empty. Loading (`--brain auto`): router + GPT if both, the one present if only one,
the on-disk directories (`data/models/router`, `data/models/gpt`) otherwise.

## 6. Cost

| | Router | GPT |
|---|---|---|
| training | seconds to a minute (25k examples, CPU) | ~3 hours (12 epochs) |
| int8 size | ~0.4 MB | 2.4 MB |
| per request | a few ms | ~100s of ms |

A dataset change now needs only the router retrained for commands to improve; the GPT is
retrained when its words, plans or explanations should change.
