# Proposal

## Why

The human-written test set is the project's independent measure (and what v1.0.0 waits for),
but it is still empty. Writing it by hand means learning the `[slot: value]` markup and the
intent names; an AI assistant may not write or read it.

## What Changes

- `dataset::human::mark_values`: wrap the value words of a plain sentence in the markup.
- New program `human-add` in the dataset crate (`make human-add`): lists every intent with its
  command (never the training phrasings), asks for a request, its intent and its value words,
  validates the line with `human::parse`, and appends it to `dataset/human_test.txt` (or a path
  given as the only argument). It never reads or prints the file's contents.
- `default-run = "dataset"`, so `cargo run -p dataset` still runs the generator.

## Capabilities

### Modified Capabilities
- `human-evaluation`: guided writing.

## Impact
- `dataset/src/human.rs`, new `dataset/src/bin/human-add.rs`, `dataset/Cargo.toml`, Makefile, docs.
