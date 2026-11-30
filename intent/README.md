# intent: the Stage 2 model

Turns one plain-English request into a terminal command. A small neural network, trained with
[Burn](https://burn.dev) on the CPU, reads the request and predicts:

- the **intent**: which of 51 command templates is meant (e.g. `list_files` → `ls -la {dir?}`)
- the **slots**: which words are values to put into the template (e.g. `dir` = `Pictures`)
- a **confidence**: how sure it is; below the threshold it says so instead of guessing

```text
$ make intent-predict ARGS="find all *.mp4 files in ~/Videos"
request:     find all *.mp4 files in ~/Videos
intent:      find_by_name (confidence 1.00)
slots:       dir = ~/Videos, pattern = *.mp4
command:     find ~/Videos -name *.mp4
```

The crate is a library (`Predictor::load(dir)?.predict(text, threshold)`), which the Stage 3
agent will use, plus the `intent` command for training and evaluation.

## Run it

```sh
make commands-data                        # the dataset (see dataset/README.md)
make intent-train                         # ~20 s on a laptop; saves data/models/intent/
make intent-eval                          # final report on the hand-written test set
make intent-eval ARGS="--set dev"         # the same report on the development set
make intent-predict ARGS="how much disk space is left"
```

| Command | Options |
|---|---|
| `intent train` | `--data DIR` (`data/commands`), `--out DIR` (`data/models/intent`), `--epochs N` (40), `--seed N` (42), `--show-test` |
| `intent eval` | `--data DIR`, `--model DIR`, `--set test\|dev` (test) |
| `intent predict` | `--model DIR`, `--threshold P` (0.7), then the request |

Usage errors exit with status 2. A missing dataset or model exits with 1 and names the `make`
target to run.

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

## Three kinds of held-out data

| Set | Source | Used for |
|---|---|---|
| validation | 10% of the generated training sentences | does the model fit the grammar? |
| development | 162 hand-written sentences | choosing the saved epoch, and every catalog or model change |
| test | 162 other hand-written sentences | the final report only |
| human | `dataset/human_test.txt`, written by someone else | the independent final report (`make intent-eval-human`, totals only) |

## Results (seed 42)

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

## Files

| File | What it does |
|---|---|
| `data.rs` | read `train/dev/test.jsonl` and `intents.json`; seeded validation split |
| `vocab.rs` | vocabulary, shape tokens, intent and tag labels |
| `batch.rs` | equal-length batches (no padding), word dropout, tensors |
| `ngrams.rs` | character n-grams of a word and their FNV-1a buckets |
| `model.rs` | `JointModel` (embedding + n-gram pieces → BiGRU → two heads), `BagOfWords` |
| `train.rs` | training loop, development-based epoch selection, early stopping |
| `store.rs` | save and load `model.bpk` / `model-q8.bpk` + `meta.json`; int8 `quantize`; load from static bytes |
| `predict.rs` | `Predictor` and the decision rules (`decode`) |
| `metrics.rs` | accuracy, slot and command accuracy, unknown precision/recall, threshold table |
| `main.rs` | the `intent` command |
