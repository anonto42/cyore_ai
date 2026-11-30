# Design

## 1. The math

Today, word `w` at position `t` becomes `x_t = E[id(w)]`, where `E` is the word embedding
(vocabulary × 64) and `id(w)` is the word's id or its shape token.

With character n-grams:

```
G(w)  = the set of hashed n-grams of w (at most K of them), each an integer in 1..=B
x_t   = E[id(w)] + (1 / |G(w)|) · Σ_{g ∈ G(w)} N[g]          (if G(w) is not empty)
x_t   = E[id(w)]                                             (if it is: non-word shapes)
```

`N` is the n-gram embedding ((B + 1) × 64; row 0 is padding and never used in a sum). The rest
of the network is unchanged: `x_1 … x_n` → BiGRU → mean → intent head, and each state → slot
head.

**Gradient.** For one n-gram row `g` used by word `w`:
`∂L/∂N[g] = (1 / |G(w)|) · ∂L/∂x_t`, summed over every position where `g` occurs; the word row
gets `∂L/∂E[id(w)] = ∂L/∂x_t` as before. Burn's autodiff computes exactly this from the ops
below; a test checks the forward value of the masked mean against a hand computation, and a
tiny training run checks the loss goes down.

**In tensors** (batch `b`, length `n`, `K` n-gram slots per word, `d = 64`):

```
grams : Int  [b, n, K]   (0 = empty slot)
mask  : Float[b, n, K]   (1 where grams > 0)
count : Float[b, n, 1]   = max(1, Σ_K mask)      (avoids 0/0 for words without n-grams)
pieces = N(grams reshaped [b, n·K]) → [b, n·K, d] → reshape [b, n, K, d]
pooled = Σ_K (pieces · mask[..., None]) / count  → [b, n, d]
x      = E(ids) + pooled
```

## 2. Extracting n-grams

```
w = "procs" → "<procs>" → 3-grams: "<pr" "pro" "roc" "ocs" "cs>"
                         4-grams: "<pro" "proc" "rocs" "ocs>"
                         5-grams: "<proc" "procs" "rocs>"
```

- Lowercase first; work on `char`s (not bytes), so "café" splits into characters.
- Only for tokens whose `vocab::shape` is `<word>`: paths, file names, globs and numbers get
  none (their shape token is enough, and their spelling would let the model memorise training
  slot values).
- Hash: FNV-1a 32-bit over the n-gram's UTF-8 bytes (offset basis 2166136261, prime 16777619),
  then `1 + hash % B`. Written by hand: `std`'s default hasher is randomly seeded per process,
  which would break reproducibility and make saved models useless.
- `K = 24`: a word of L letters becomes L + 2 characters with the markers, giving L 3-grams,
  L − 1 4-grams and L − 2 5-grams, 3L − 3 in all. So 24 covers every word up to 9 letters
  completely; longer words keep their first 24 (shortest n-grams first, which are the most
  shared between words).
- Collisions (two n-grams in one bucket) are expected and harmless at this size: the model
  learns around them, as in fastText.

## 3. Where the code goes

| File | Change |
|---|---|
| `ngrams.rs` (new) | `fnv1a`, `ngrams(word, buckets) -> Vec<u32>`, tests |
| `data.rs` / `Encoded` | each encoded example also keeps `grams: Vec<[u32; K]>` (zeros when off) |
| `batch.rs` | `Batch.grams` `[b, n, K]`; word dropout drops the word id only, never the pieces |
| `model.rs` | `ngram_embed: Option<Embedding>`; pooling as above |
| `predict.rs` | build the n-grams for the request the same way |
| `store.rs` | quantize `ngram_embed` per row (rows of `d_embed`) |
| `ModelConfig` | `ngram_buckets: usize` with `#[serde(default)]` (0 = off) |

`ngram_embed` is `None` when `ngram_buckets == 0`, so the old model, the old file format and the
old numbers are reproduced exactly with the option off.

## 4. Choosing B

Train `B` ∈ {0, 2048, 4096} with seeds 1, 2, 3, 42 (12 runs); keep the best **mean development
intent accuracy** (ties → command accuracy → smaller B). Report development batch 3 separately
as before. Ship seed 42.

## 5. Size

| B | f32 table | int8 table |
|---|---|---|
| 2048 | 2049 × 64 × 4 B ≈ 525 KB | ≈ 135 KB |
| 4096 | 4097 × 64 × 4 B ≈ 1.05 MB | ≈ 265 KB |

`cyore` grows by the int8 size; RAM by about the f32 size at most.

## Outcome

| Setting (mean of seeds 1, 2, 3, 42) | dev intent / command | batch 3 intent / command | unknown recall |
|---|---|---|---|
| off | 94.2 / 90.8 | 93.3 / 90.2 | 88.7 |
| 2048 | 93.5 / 87.3 | 92.9 / 86.9 | |
| 4096 | 94.0 / 86.7 | 92.4 / 85.0 | |
| 2048, slot pieces hidden in training | 94.0 / 88.9 | 93.3 / 89.0 | |
| 4096, slot pieces hidden in training | 94.7 / 90.2 | 93.6 / 88.8 | 80.7 |

The hidden-slot-pieces variant was not in the original plan; it was added to test the diagnosis
that slot values' pieces caused the command drop (it did recover most of it). Shipped: off.

## Risks

- **No test gain**: possible. The development set may again be too easy to show it. The result
  is recorded either way.
- **Slot tagging gets worse** (word-shaped slot values like `spotify` now have pieces): watched
  through development command accuracy, which includes slots.
- **Slower training**: one extra lookup per word and a K-wide sum; expected well under 2×.
