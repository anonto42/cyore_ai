# Design

## 1. Input and output

```text
input  "find the png files in Pictures"      → tokens, vocabulary ids with shape tokens (vocab.rs)
target "find {dir} -name {pattern}"           → output tokens <bos> find {dir} -name {pattern} <eos>
slots  O O {pattern} O O {dir}                → from the encoder's slot head
result "find Pictures -name *.png"            → placeholders replaced by the tagged words
```

- **Target** for an example: its intent's template filled with `{name}` for every slot the
  example has (`Template::fill`), so optional slots disappear and defaults (`.`) are written
  literally: `grep -rn {text} .` when no folder is given. Out-of-scope requests: `<none>`.
- **Output vocabulary**: `<pad>` (0), `<bos>`, `<eos>`, `<none>`, then every word of every
  training target, sorted.
- **Slot filling**: a placeholder `{name}` takes the first input token tagged `B-name`. A
  placeholder without a tagged word gives no command ("missing a value for name"), as the
  joint model does.

Why tagging rather than a copy (pointer) mechanism: the joint model already shows that tagging
with shape tokens carries over to unseen values (98% slot tags on test). A pointer network
would have to learn the same thing with more moving parts. Tagging keeps the generator's job to
the command's *shape*.

## 2. The math

**Embeddings and positions.** Token `i` of a sequence becomes
`x_i = E[id_i] + P_i`, where `P` is the fixed sinusoidal positional encoding

```
P[pos, 2k]   = sin(pos / 10000^(2k/d))
P[pos, 2k+1] = cos(pos / 10000^(2k/d))
```

so the model knows word order (attention itself is order-blind). `d = 64`.

**Scaled dot-product attention.** For queries `Q`, keys `K`, values `V` (rows = positions):

```
Attention(Q, K, V) = softmax(Q Kᵀ / √d_k + M) V
```

`√d_k` keeps the dot products from growing with the dimension (which would saturate the
softmax). `M` is a mask: `-∞` where attention is forbidden, `0` elsewhere.

**Multi-head.** `h = 4` heads, each with its own projections of size `d_k = d / h = 16`:
`head_j = Attention(X W_jQ, X W_jK, X W_jV)`, `MHA(X) = concat(head_1..head_h) W_O`. Different
heads can attend to different things (one to the verb, one to "in …").

**Encoder layer** (×2): `X ← X + MHA(LN(X))`, `X ← X + FFN(LN(X))`, with
`FFN(x) = W_2 GELU(W_1 x)` (128 hidden units) and layer norm first (`norm_first`), which trains
more stably for small models. The output `H` ("memory") has one 64-vector per input word.

**Decoder layer** (×2): masked self-attention over the output so far, then cross-attention
(queries from the decoder, keys and values from `H`), then the FFN. The **causal mask**
`M[t, s] = -∞ for s > t` means output position `t` only sees positions `≤ t`, so training on
whole sequences at once still teaches "predict the next token from the previous ones".

**Heads.** Output token scores `z_t = W_out y_t` (one score per output-vocabulary word); slot
tag scores `u_i = W_tag H_i`.

**Loss (teacher forcing).** The decoder input is `<bos> t_1 … t_m`, the expected output
`t_1 … t_m <eos>`:

```
L = mean over non-pad output positions t of −ln softmax(z_t)[target_t]
  + mean over input words i of −ln softmax(u_i)[tag_i]
```

Gradients come from Burn's autodiff (backpropagation through attention, layer norm and the
FFN); Adam updates the weights.

**Greedy decoding.** Start with `<bos>`; repeat: run the decoder on the prefix, take
`argmax softmax(z_last)`, append; stop at `<eos>` or after 16 tokens. Confidence =
`Π p(chosen token)`, the probability of the whole output under the model.

## 3. Training and selection

- Batches group inputs of equal length (no input padding, as in the joint model); targets are
  padded with `<pad>`, which the loss ignores and the causal mask keeps from influencing real
  positions.
- Word dropout on input context words (0.1, as the joint model).
- Epoch kept: best development exact-command accuracy; early stop after 8 epochs without
  improvement; at most 40 epochs.
- Hyperparameters (learning rate, dropout) are chosen on development data only, mean of seeds
  1, 2, 3 and 42. Then one test look, recorded.

## 4. Storage

`data/models/seq2seq/model.bpk` (weights) and `meta.json` (config, input vocabulary, output
vocabulary, tag labels, template → intent map, intent templates, training summary). int8 is
attempted with the same per-row quantizer; if Burn cannot quantize a layer, the f32 model is
used and the gap is recorded.

## 5. Testing

- Output shapes of encoder, decoder and heads.
- Causal mask, numerically: changing output token `t+1` leaves the decoder's outputs at
  positions `≤ t` unchanged.
- Positional encoding: `P[0, 0] = 0`, `P[0, 1] = 1`, `P[1, 0] = sin 1`.
- Target building: optional slot dropped, default written, `<none>` for unknown.
- Placeholder filling, including a missing value.
- Tiny dataset: training reaches 100% exact commands; save/load round trip gives identical
  predictions; greedy decoding stops at `<eos>`.

## Outcome (2026-11-30)

Development search (mean of seeds 1, 2, 3, 42; dev intent / command / unknown recall):

| lr | dropout | intent | command | unknown recall |
|---|---|---|---|---|
| 0.0005 | 0.1 | 92.9 | 90.0 | 79.6 |
| 0.0005 | 0.2 | 92.5 | 89.5 | 73.9 |
| 0.001 | 0.1 | 93.7 | 90.3 | 85.2 |
| 0.001 | 0.2 | 93.8 | 90.5 | 75.0 |
| 0.002 | 0.1 | 93.4 | 90.2 | 85.2 |
| **0.002** | **0.2** | **93.9** | **90.7** | **85.3** |

Chosen: lr 0.002, dropout 0.2 (best mean command accuracy, also best intent). Shipped seed 42:
dev 93.5 / 90.6, kept epoch 21, 68.6 s training. int8 (one scale per tensor): 242,444 bytes vs
846,368 f32, identical development scores. One final test look (f32 and int8 identical):
intent 71.6%, command 68.5%, slot tags 97.3%, unknown precision 60.0% / recall 50.0%
(joint model seed 42: 63.6% / 59.9%).
