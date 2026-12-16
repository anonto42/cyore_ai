# Copy values that happen to be known words (router)

## Why

The router (add-router-brains) drops some values on the development set although it gets the
intent right: "which files can anyone edit in Pictures" → `find . -type f -perm -0002`, "list
suid binaries in archive" → `find /usr …`, "is there a virus in archive" → `clamscan -r .`.

The cause is general. The router's vocabulary holds only *context* words; a slot value is never
added, so in training every value is a shape token (`<word>`, `<file>`, `<path>` …). The model
learns "a value is a word I don't know". When a held-out value is also a context word somewhere
in training (`pictures` and `downloads` in the `unknown` phrasings about zipping and wiping
folders, `archive` in "an embedded archive", `go` in "go ahead"), it gets that word's id at
prediction time and is read as context.

## What Changes

- Training augmentation **slot word swap**: with probability `slot_swap`, a slot value in a
  training batch is shown as a random known word instead of its shape token, so the model learns
  that the *place* in the sentence makes a value. It is the counterpart of word dropout (which
  hides context words) and is used only in training; evaluation and prediction are unchanged.
- `TrainConfig::slot_swap`, `intent train-router --slot-swap P`. The default is chosen on the
  development set over several seeds and recorded with its numbers.
- `batch::Augment` groups the training-only batch changes (word dropout, slot swap).

### Non-goals

- No catalog change: the words are real English in their phrasings ("embedded archive"), so a
  rule against them would forbid good data.
- No change to the network, its loss, the GPT, the agent or the routing rule.

### Invariants

- Same seed, same batches and the same model (the swaps use the seeded `Rng`).
- Evaluation and prediction never see an augmented batch.
- Development data chooses the setting; test and human sets are report only.

## Acceptance

Mean development command accuracy over seeds 1, 2, 3, 42 does not drop, and the slot-copying
errors of the router (intent right, value missing) go down. Misses are recorded as misses.

## Stage

Stage 2 (model).

## Overlap

Follows add-router-brains (applied). No other active change touches `intent/src/router/`.

## Impact

- Specs: command-model.
- Code: `intent/src/router/{batch,train,vocab,tests}.rs`, `intent/src/router_cli.rs`; docs.
