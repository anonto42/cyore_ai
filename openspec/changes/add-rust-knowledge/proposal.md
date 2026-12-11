# Rust coding knowledge: a verified example base for Cyore

## Why

The owner wants Cyore to help write Rust: idiomatic, readable, efficient code that uses the
right data structures and algorithms and follows best practices (2026-12-11).

A model Cyore can carry (5–30 MB, < 100 MB RAM; the GPT has 2–5 million weights) cannot learn to
write correct Rust in general: models that do are 100–1000× larger and trained on billions of
tokens. Trained on code alone, it would write code that looks right and does not compile. So the
knowledge has to be **verified** before the model ever sees it, and answers should come from that
verified base.

## What Changes

- New workspace crate **`rust-kb/`** (standard library only): one small, self-contained example
  per topic, each a real module that compiles with the pinned toolchain (Rust 1.99.1, edition
  2024), passes `clippy -D warnings`, and has tests. Two areas:
  - `lang/`: the language: ownership, borrowing, lifetimes, structs/enums, pattern matching,
    traits and generics, iterators and closures, error handling, collections, smart pointers,
    modules and visibility, testing, concurrency, async basics, edition-2024 features, …
  - `dsa/`: data structures and algorithms, with their costs: searching, sorting, two pointers,
    sliding window, stacks/queues, heaps, hashing, trees, graphs (BFS, DFS, Dijkstra,
    topological sort), union-find, tries, dynamic programming, …
- Each example file starts with a small header: a title, the questions it answers (train), held
  out questions (dev), and a one-paragraph explanation; the answer is the code between
  `// --- answer ---` and `// --- end ---`. Tests follow and are not part of the answer.
- `gpt-corpus` reads `rust-kb/src/` and adds one transcript per question (answer = explanation
  plus code) to the GPT corpus; dev questions go to the dev corpus.

### Later (separate proposals)

- Cyore answers Rust questions by **retrieving** the verified example (the GPT understands the
  question; the code shown is the tested code, never made up).
- A coding mode that writes code into the user's project: the whole change shown first, written
  only inside the current folder after `y`, then `cargo check`/`cargo test` (already allowed).

### Non-goals

- Covering "all of Rust" in one change: this adds the format, the checks and a first batch; more
  batches follow the same format.
- Code from outside sources: every example is written for this repository.

## Stage

Stage 2 (dataset) with Stage 3 to follow (agent).

## Impact

- New crate `rust-kb` (workspace member; no dependencies; never shipped in `cyore`).
- `dataset/src/gpt/rust_kb.rs` (parser and checks), `gpt-corpus`, corpus tests.
- Specs: new `rust-knowledge`; `command-dataset` (GPT corpus gains Rust transcripts).
