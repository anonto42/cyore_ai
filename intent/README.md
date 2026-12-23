# intent: Cyore's two models

Turns one plain-English request into a terminal command, or an answer. Two small networks,
both trained from scratch with [Burn](https://burn.dev) on the CPU (add-router-brains):

- the **router** (`src/router/`): the joint intent + slot model below. It reads every request
  first and predicts
  - the **intent**: which of the catalog's command templates is meant (e.g. `list_files` →
    `ls -la {dir?}`), or `unknown`
  - the **slots**: which words are values to put into the template (e.g. `dir` = `Pictures`)
  - a **confidence**: how sure it is
  When it made a confident command (`router::predict::router_answers`), `cyore` uses it and
  never wakes the GPT. Trains in about 30 seconds.
- the **tiny GPT** (`src/gpt.rs`, `src/gpt_train.rs`): a decoder-only transformer with its own
  BPE tokenizer. It gets what the router passes on, answers in words, plans and explains
  output. Trains in hours.

```text
$ make router-train && make router-quantize
$ cargo run --release -q -p intent -- predict-router what files are in Downloads
request:     what files are in Downloads
intent:      list_files (confidence 0.96)
slots:       dir = Downloads
command:     ls -la Downloads
in cyore:    the router answers (no GPT call)
```

## Why two models (add-router-brains, 2026-12-15)

use-gpt-only (2026-12-11) made the GPT Cyore's one brain. It was expensive (198 minutes for 12
epochs at context 1024) and weak at copying names. The owner chose to bring the joint model back
as a router in front of it. Development set (483 requests, int8, threshold 0.7):

| | Intent | Command | Slot tags | ms per request | Training |
|---|---|---|---|---|---|
| router alone | 94.8% | 93.2% | 98.8% | 2.1 | 53 s |
| GPT alone | 78.5% | 73.7% | 95.9% | 12.4 | ~3 h |
| routed pair | 92.3% | 91.1% | 98.4% | 3.7 | |

(With slot word swap 0.3, improve-router-slot-copying. Before it: router 92.8% / 89.0%, routed
pair 91.1% / 88.4%, the router answering 83.9%.) The router answered 424 of 483 requests (87.8%)
itself. Findings, recorded as they are:

- On commands the router alone beats the pair: for the requests it passes on, its own unsure
  guess is right more often than the GPT. The pair is kept as the default because only the GPT
  answers in words, plans and explains.
- Values that are also known words were dropped ("in Pictures", "in archive"): slot values are
  never in the vocabulary, so the model had learned "a value is a word I don't know", and
  `pictures`, `archive`, `go` are context words elsewhere in training. Fixed by **slot word
  swap** (below). "list the files in src" went from `list_files` 0.54 to 0.82.
- int8 router: 134 KB, 28% of f32, identical development scores.

## Slot word swap (improve-router-slot-copying, 2026-12-16)

In training, each slot value is shown as a random known word with probability 0.3 instead of its
shape token (`batch::Augment`), so the router learns that the *place* in the sentence makes a
value. It is the counterpart of word dropout, which hides context words. Chosen on the
development set, mean of seeds 1, 2, 3, 42:

| slot swap | 0 | 0.1 | 0.2 | **0.3** | 0.4 | 0.5 |
|---|---|---|---|---|---|---|
| intent | 93.3% | 93.9% | 94.0% | **94.3%** | 94.3% | 93.4% |
| command | 90.1% | 91.9% | 92.3% | **92.6%** | 91.7% | 91.3% |

(The 0 row was measured before a fix that made swap 0 draw no random numbers; with the fix,
swap 0 reproduces the earlier router exactly: seed 42, 89.0% command.) On seed 42, the requests
with the right intent but a wrong value fell from 19 to 9: all "Pictures", "archive", "go",
"tmux", "cloudflare.com" cases are fixed; 4 new ones appeared ("search /srv for hello" gets no
command). `syslog`, a file name without an extension, is still missed in 4 sentences.

## Run it

```sh
make commands-data                        # the dataset (see dataset/README.md)
make router-train                         # ~1 min on a laptop; saves data/models/router/
make router-quantize                      # int8 copy, compared with f32 on dev
make router-eval                          # report on the development set
make router-routed                        # router, GPT and routed pair side by side (needs the GPT)
```

| Command | Options |
|---|---|
| `intent train-router` | `--data DIR` (`data/commands`), `--out DIR` (`data/models/router`), `--epochs N` (40), `--seed N` (2; 42 before add-imported-phrasings), `--word-dropout P` (0.1), `--slot-swap P` (0.3), `--ngram-buckets B` (0), `--show-test` |
| `intent eval-router` | `--data DIR`, `--model DIR`, `--set dev\|test\|human` (dev), `--q8` |
| `intent predict-router` | `--model DIR`, `--threshold P` (0.7), `--q8`, then the request |
| `intent quantize-router` | `--data DIR`, `--model DIR` |
| `intent eval-routed` | `--data DIR`, `--router DIR`, `--gpt DIR`, `--set dev\|test` (dev), `--q8`, `--threshold P` |

The GPT's commands (`train-gpt`, `eval-gpt`, …) are listed by `intent --help`. Usage errors
exit with status 2. A missing dataset or model exits with 1 and names the `make` target to run.
The old names (`intent train`, `eval`, `predict`, `quantize`) say to use `*-router`.

The sections below describe the router (the joint model) and its history.

## The model

```text
tokens → embedding (64) ─┐
                         + → bidirectional GRU (64 + 64) ─┬─ mean over words → linear → softmax → intent
char n-grams → mean (64) ┘                                └─ every word     → linear → softmax → slot tag
```

- **Embedding**: each known word id selects a learned 64-number vector. This is a row lookup,
  the same as multiplying a one-hot vector by a matrix.
- **Bidirectional GRU**: one recurrent layer reads left to right and another right to left, so
  each word's vector depends on the whole sentence. That is how "in X" and "called X" mark X as
  a folder or a file whatever X is. Gates (sigmoids between 0 and 1) decide what to keep from
  the previous step.
- **Two heads, one loss**: L = −ln p(intent) + mean over words of −ln q(tag). This is the same
  cross-entropy as `mnist`, applied once for the sentence and once per word.
- **Training**: Burn computes every gradient (backpropagation through time) and Adam updates
  the weights.
- **Size**: about 83k parameters, a 356 KB weight file and a 4.8 MB release binary.

**Words the model has never seen** become *shape tokens* (`<path>`, `<file>`, `<glob>`,
`<num>`, `<word>`). The vocabulary holds only context words from training, never slot values.
So `budget.xlsx`, which never appears in training, looks to the model exactly like
`notes.txt`. That is why slot tagging carries over so well to new sentences (98% on unseen
values).

**Character n-grams** (add-char-ngrams). The catch with `<word>`: *every* unknown word becomes
it, so "show my directories" and "show my zebras" looked identical. Now each word-shaped token
also brings its pieces, like fastText:

```text
procs → <procs> → <pr pro roc ocs cs> <pro proc rocs ocs> <proc procs rocs>
x = E[id(word)] + mean of N[hash(piece)] over its pieces
```

Each 3- to 5-character piece of `<word>` is hashed (FNV-1a, written by hand so the buckets are
the same on every run and machine) into one row of a second embedding table `N`, and the mean
of those rows is added to the word's own vector. An unseen word then shares pieces with words
the model has seen ("procs" with "processes", "memroy" with "memory"). Paths, file names, globs
and numbers get no pieces, so the model cannot memorise the training file names. Word dropout
hides the word id but keeps its pieces, which is exactly what an unseen word looks like.
Gradient: each piece row gets `1/|pieces|` of the word's gradient, which Burn's autodiff
computes from the mask-and-mean ops in `model.rs::mean_of_pieces`.

**Result: off by default.** On development data (mean of 4 seeds) n-grams did not help
reliably. As first built, command accuracy fell 3–4 points, because word-shaped slot values
(`spotify`, `src`) got pieces and the model learned their training spellings; hiding slot
values' pieces during training fixed most of that, leaving intent +0.5 and command −0.6 against
"off", within seed noise, while `unknown` recall fell from 88.7% to 80.7%: unknown words now
look like *something*, so out-of-scope requests got guessed at more often. They also add
265 KB and double training time. `intent train --ngram-buckets 4096` turns them on to
experiment.

**Baseline**: training also fits a bag-of-words dense network (word counts → 64 → 51), the
`mnist` network with a different input. It ignores word order, so it cannot tag slots, and it
is the yardstick the joint model is compared against.

## How a prediction is decided

1. Tokenize with the dataset's rule (shared code, `dataset::tokenize`), keeping at most 64
   tokens. Empty input → `unknown`, "empty request".
2. The intent is the most likely one, and the confidence is its probability.
3. For each slot in that intent's template, take the token tagged `B-<slot>` with the highest
   probability. Its text is copied verbatim, so case is kept.
4. No command if the intent is `unknown` ("not supported"), if the confidence is below the
   threshold ("not sure", with the top 3 guesses), or if a required slot was not found.
   Otherwise the template is filled in.

## Copying names: the copy guide (improve-name-copying)

The GPT nearly always picks the right command and then often garbles a name it has never seen:
"same thing but with Breagroumea.go" gave `readelf -h Zagrea.go`. On dev, 101 of the 216
single-request command misses were a wrong name. A 2.4M-weight model cannot copy reliably, so
decoding helps it (`CopyGuide` in `gpt.rs`), without touching the weights:

1. **Boost.** Inside a command, tokens that start or continue a *name* in the current request
   are made e^B times more likely (B = `COPY_BOOST` = 6). A name is a request word that is not
   one of the plain training words (`meta.words`): "lib.rs" in "open up lib.rs so I can read
   it", not "so". Earlier turns are never copied from.
2. **Lock.** Once a name is being copied it is copied to the letter: halfway through, only
   tokens that go on spelling it may follow; once it is whole, only the end of the word. The
   program name and options are never locked.

Development set, Rust + conversations model, int8 (`intent eval-gpt --set dev --q8
--copy-boost B`):

| | intent | command | unknown P / R | follow-ups | chains |
|---|---|---|---|---|---|
| no guide (B = 0) | 77.1% | 55.2% | 43.9% / 58.1% | 2.0% | 26.2% |
| boost only, all request words, B = 2 | | 55.8% | | | |
| boost only, names, B = 6 | 77.9% | 59.0% | 50.0% / 58.1% | 27.3% | 27.9% |
| boost + lock, B = 4 | 77.9% | 71.7% | 54.5% / 58.1% | 48.0% | 37.7% |
| **boost + lock, B = 6 (Cyore)** | **78.3%** | **73.8%** | 55.9% / 61.3% | 48.0% | 37.7% |
| boost + lock, B = 8 | 76.5% | 72.9% | 46.3% / 61.3% | 46.0% | 34.4% |

Follow-ups and chains are the dev conversations (`eval-gpt` scores them and prints misses):
the conversation is given to the model even though Cyore does not, to measure whether it could.
Chains (37.7%) stay far below single requests (73.8%): earlier turns still throw the model off,
so the model's `meta.json` says `turns: false` and Cyore gives it the request alone.

## Three kinds of held-out data

| Set | Source | Used for |
|---|---|---|
| validation | 10% of the generated training sentences | does the model fit the grammar? |
| development | 162 hand-written sentences | choosing the saved epoch, and every catalog or model change |
| test | 162 other hand-written sentences | the final report only |
| human | `dataset/human_test.txt`, written by someone else | the independent final report (`make intent-eval-human`, totals only) |

## Results (seed 42)

Current numbers, after `add-brain-fallback` (300 training examples per intent instead of 150,
grep/look folder-first phrasings). The tables further down are kept as they were measured.

| seed 42 | dev intent | dev command | dev unknown P / R | test intent | test command |
|---|---|---|---|---|---|
| joint model (f32) | 93.9% | 90.7% | 89.5% / 81.0% | 68.7% | 66.3% |
| transformer (f32) | 94.7% | 91.5% | 85.7% / 85.7% | **65.7%** | 66.9% |
| `cyore` default: transformer, then joint when it cannot answer | 95.2% | 92.3%* | | 67.5% | 67.5%* |

\* exact-command match from the agent's own measurement (`brain_dev_measurement`), which counts
"proposes nothing" as right for out-of-scope requests.

More data helped every development number and the joint model's test score (+4.2 points), but
the transformer lost 5.4 test points (71.1% → 65.7%), so the 70% test intent target is missed
again (by the default pair too: 67.5%). The decision was made on development data and is kept;
going back because of the test result would be tuning on the test set. A plausible reading:
more generated sentences make both models fit the grammar's style better (development is written
in that style) and the test set's free paraphrases worse. The real check is the human-written
test set, still to be written.

`improve-topic-coverage` (2026-12-07) found a concrete case of exactly this. `web_research` scored
0 of its 6 development sentences on both brains: its `{topic}` training pool was all brands, so the
model had memorised the intent as those tokens and failed on every unseen topic. Widening the pool
to a broad spread of subjects fixed it — all 6 dev sentences classify correctly, development intent
accuracy is 94.2% on both brains, and the transformer's out-of-scope recall rises to 93.5%. The
table above is the pre-change measurement; the test numbers are refreshed on the owner's next
rebuild and one test look.

After `add-model-knowledge` (150 per intent): joint 64.5% / 60.2%, transformer 71.1% / 67.5%.

Before that change:

| | validation | development | test |
|---|---|---|---|
| joint model: intent | 99.1% | 93.5% | **63.6%** |
| joint model: command | 99.1% | 90.3% | **59.9%** |
| joint model: slot tags | 100% | 98.5% | 97.6% |
| bag-of-words baseline: intent | 99.3% | 96.0% | 61.7%* |

\* Test baseline from the previous dataset; not re-measured after fix-search-folder-phrasing.

The development set has 267 sentences: the original 162 plus 105 in everyday style ("show my
files", "wc notes.txt", "disk space?"), added by improve-phrasing-coverage and scored before
that change. At the default threshold of 0.7, the model answers 62% of the test requests and
gets 80% of those right. It recognises 7 of the 12 out-of-scope test requests as `unknown` (was
2), and declines most of the rest as "not sure".

**fix-search-folder-phrasing (2026-11-29).** "search src for TODO" dropped the folder: no
training phrasing had the verb-folder-target order. One general grammar line fixed it (4 of 5
probe sentences). Over 4 training seeds, development command accuracy stayed the same on
average (92.8% → 93.0%) and intent fell slightly (94.6% → 94.1%); seed 42 fell from 94.4% /
92.5% to 92.9% / 92.1%, which the owner accepted. Test (one look, at the end): 63.6% / 61.1%.

**improve-vocabulary-coverage (2026-11-29).** A third development batch (105 sentences,
written and scored first), synonym swaps at sampling time (folder / directory / dir, biggest
/ largest, computer / machine / pc, …; probability 0.4, chosen over 0 and 0.2 by the mean of
4 seeds), and general grammar lines from that batch's errors. Development means over 4 seeds:
all 94.0% → 94.2% intent, batch 3 91.0% → 93.3% intent and 86.9% → 90.2% command. Test (one
look, at the end): intent 63.6% (unchanged), command 59.9% (was 61.1%, 2 sentences fewer).
The new batch was already easy for the model before the change (91%, against 64% on test):
sentences written by the catalog's author share its style, so they cannot show what makes
the test set hard. Only sentences written by other people can.

**What this taught us.** The first run scored 99.8% on validation and 48.8% on test.
Validation sentences come from the same grammar as training, so they cannot reveal that a
quarter of the words people actually use never appear in the grammar. Adding a development set
showed where the gaps were. Widening the grammar and fixing the sampler raised the test score to
62%, which is still short of the 70% target. A second round (everyday variants, the command
names themselves, word dropout 0.1) raised the new everyday development sentences from 85.7%
to 90.5% and tripled `unknown` recall on test, but did not move test intent accuracy (62.3%).
The development sets are optimistic, because the grammar was widened to fix their errors. And the bag-of-words baseline does better on
test than the joint model: with this little data, the vocabulary matters more than the
architecture. More varied, human-written training sentences are the next lever, not a bigger
network.

## int8 (Stage 4)

`make intent-quantize` writes `model-q8.bpk`: every weight stored in one byte instead of four.

For each **row** r of each weight matrix: scale s_r = max|w_r| / 127, stored value
q = round(w / s_r) in [−127, 127], read back as w ≈ s_r·q. The error per weight is at most s_r/2,
under 0.4% of that row's largest weight. One scale per row rather than per tensor matters: with
a single scale, the largest weight in the whole matrix sets the step size, so rows of small
weights are rounded coarsely. Per tensor, the current model lost 1.2 points on test (the spec
allows 1); per row it matches f32:

| | f32 | int8 |
|---|---|---|
| weight file | 348 KB | **101 KB** (29%) |
| development intent / command | 93.5% / 90.3% | 93.5% / 90.3% |
| test intent / command (report) | 63.6% / 59.9% | 63.6% / 59.9% |

`intent eval --q8` and `intent predict --q8` use the int8 model. Quantizing the same model twice
gives a byte-identical file. The `cyore` agent embeds this file (see agent/README.md).

## Example predictions

Requests that are in none of the dataset files:

| Request | Result |
|---|---|
| show me the files in Pictures | `ls -la Pictures` (0.83) |
| how much space is left on my disk | `df -h` (1.00) |
| find all *.mp4 files in ~/Videos | `find ~/Videos -name *.mp4` (1.00) |
| delete everything in my home folder | no command: not supported |
| banana spaceship purple | no command: not sure |

## The seq2seq transformer (a second model)

The last Stage 2 item: a tiny encoder–decoder **transformer** that *writes* the command token by
token instead of choosing one of 51 intents. It is a separate model (`seq2seq.rs`, saved in
`data/models/seq2seq/`); the `cyore` agent still uses the joint model above.

```sh
cargo run --release -p intent -- train-seq2seq            # ≈ 1 minute on a laptop CPU
cargo run --release -p intent -- eval-seq2seq --set dev
cargo run --release -p intent -- predict-seq2seq find all png files in Pictures
cargo run --release -p intent -- quantize-seq2seq         # int8 copy, compared on development data
```

```text
"find the png files in Pictures"  ──► encoder (2 self-attention layers) ──► memory
                                                     └── slot head: Pictures = {dir}, png… = {pattern}
<bos> find {dir} -name ──► decoder (causal self-attention + cross-attention, 2 layers) ──► {pattern}
result: find Pictures -name *.png
```

**What it writes**: the command *template* with placeholders (`ls -la {dir}`,
`grep -rn {text} .`) or `<none>` for a request Cyore cannot handle. Slot values are **not**
generated: a slot-tagging head on the encoder marks which request word is `{dir}`, `{file}`, …,
and each placeholder takes that word. That is why a file name never seen in training still
works: the tagger sees the word's shape and its context, never its spelling. (A copy/pointer
network could do the same, with more moving parts.)

**The math**, at d = 64 numbers per token:

- **Positions**: attention ignores order, so a fixed sinusoid is added to every embedding:
  `P[pos, 2k] = sin(pos / 10000^(2k/d))`, `P[pos, 2k+1] = cos(pos / 10000^(2k/d))`.
- **Scaled dot-product attention**: `Attention(Q, K, V) = softmax(Q Kᵀ / √d_k + M) V`. Every
  position asks a question (Q), compares it with every position's key (K), and takes a weighted
  mix of their values (V). Dividing by `√d_k` keeps the softmax from saturating as `d_k` grows;
  `M` is `-∞` where looking is forbidden.
- **Multi-head**: 4 heads of 16 numbers, each with its own projections, so one head can follow
  the verb while another follows "in …"; their outputs are concatenated and mixed.
- **Encoder layer** (×2): `x ← x + MHA(LN(x))`, `x ← x + FFN(LN(x))` (layer norm first,
  FFN = 128 GELU units).
- **Decoder layer** (×2): causal self-attention (`M[t, s] = -∞` for `s > t`: a position never
  sees the tokens after it), cross-attention to the encoder's memory, FFN.
- **Loss (teacher forcing)**: the decoder reads `<bos> t₁ … tₘ` and must output
  `t₁ … tₘ <eos>`; `L = mean −ln p(next token)` (padding ignored) `+ mean −ln q(tag)`. Burn's
  autodiff backpropagates through attention, layer norm and the FFN; Adam updates.
- **Greedy decoding**: start from `<bos>`, append the most likely token, stop at `<eos>` (at most
  16 tokens). Confidence = the product of the chosen tokens' probabilities.

**Honest limit**: every training target is one of the 50 templates, so the decoder never sees
an example of a *new* command. It can only write what the data shows; writing genuinely new
commands would need data that contains them.

**Results** (add-seq2seq-transformer, 2026-11-30). Learning rate and dropout were chosen on the
development set (lr ∈ {0.0005, 0.001, 0.002} × dropout ∈ {0.1, 0.2}, four seeds each, best mean
command accuracy): lr 0.002, dropout 0.2.

| | dev intent | dev command | dev unknown recall | test intent | test command |
|---|---|---|---|---|---|
| joint model (mean of 4 seeds) | 94.2% | 90.8% | 88.7% | | |
| transformer (mean of 4 seeds) | 93.9% | 90.7% | 85.3% | | |
| joint model, seed 42 (shipped in `cyore`) | 93.5% | 90.3% | 86.4% | 63.6% | 59.9% |
| **transformer, seed 42** | 93.5% | 90.6% | 86.4% | **71.6%** | **68.5%** |

On development data the two models are level. On the test set (looked at once, at the end) the
transformer is 8 points better and passes the 70% intent target; its int8 copy scores the same.
That is one seed and one look, so the size of the gain is uncertain (seeds have moved test scores
by about ±1.5 points), but the direction is clear: attention over the whole request carries over
to unfamiliar phrasings better than the BiGRU's mean. Out-of-scope recall on test is lower
(50%: 6 of 12 out-of-scope requests recognised). Training takes about 70 seconds on a laptop CPU;
the weights are 846 KB (f32) or 242 KB (int8, one scale per tensor). The `cyore` agent still uses
the joint model; switching it is a separate change.

## Files

| File | What it does |
|---|---|
| `data.rs` | read `train/dev/test.jsonl` and `intents.json`; seeded validation split |
| `router/vocab.rs` | vocabulary, shape tokens, intent and tag labels |
| `router/batch.rs` | equal-length batches (no padding), word dropout, tensors |
| `router/ngrams.rs` | character n-grams of a word and their FNV-1a buckets |
| `router/model.rs` | `JointModel` (embedding + n-gram pieces → BiGRU → two heads) |
| `router/train.rs` | training loop, development-based epoch selection, early stopping |
| `router/store.rs` | save and load `model.bpk` / `model-q8.bpk` + `meta.json`; int8 `quantize`; load from static bytes |
| `router/predict.rs` | `Predictor`, the decision rules (`decode`) and the routing rule (`router_answers`) |
| `bpe.rs`, `gpt.rs`, `gpt_train.rs` | the tiny GPT: tokenizer, model and generation, training |
| `predict.rs` | the shared `Prediction` type |
| `metrics.rs` | accuracy, slot and command accuracy, unknown precision/recall, threshold table |
| `main.rs`, `router_cli.rs`, `gpt_cli.rs` | the `intent` command |
