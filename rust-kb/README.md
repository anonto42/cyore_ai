# rust-kb: Cyore's verified Rust knowledge

Small Rust examples that teach Cyore's GPT to answer Rust questions (OpenSpec change
`add-rust-knowledge`). Each example is a real module of this crate, so `make check` compiles,
lints (`clippy -D warnings`) and tests every one of them: what Cyore learns is code that works on
the pinned toolchain (Rust 1.99.1, edition 2024). The crate uses only the standard library and is
never built into `cyore`.

- `src/lang/`: the language (ownership, traits, iterators, errors, smart pointers, threads, …)
- `src/dsa/`: data structures and algorithms, each with its cost in big-O

## One example

```rust
//! title: Binary search on a sorted slice
//! ask: how do i binary search in rust           ← training questions (at least 3)
//! dev: search a sorted array in logarithmic time ← held-out questions (at least 1)
//! explain: One paragraph: what, when, one pitfall; dsa/ states its O(...) cost.

// --- answer ---
...the code Cyore shows (at most 1,400 bytes, so it fits the model's context)...
// --- end ---

#[cfg(test)]
mod tests { ... }   // proves the answer; not part of it
```

`dataset/src/gpt/rust_kb.rs` checks the format (`cargo test -p dataset rust_kb`), and
`make gpt-data` turns every `ask:` into a training transcript and every `dev:` into a development
one: the question, then the explanation and the code.

## Adding an example

1. Write `src/lang/<topic>.rs` or `src/dsa/<topic>.rs` in the format above and add `pub mod` to
   that folder's `mod.rs`.
2. `cargo test -p rust-kb && cargo clippy -p rust-kb --all-targets -- -D warnings`
3. `cargo test -p dataset rust_kb` (format, size, no question in two examples)
4. `make release` fine-tunes the GPT on the new example.

## What the model can and cannot do

The GPT has a few million weights; models that write correct Rust in general are hundreds of times
larger and trained on billions of lines. Trained on these examples it can learn to *recognise* a
Rust question and recall the matching verified answer; it should not be trusted to write new code
it has never seen. The next step (a separate proposal) is for Cyore to show the tested example
itself rather than the model's retyping of it, so an answer can never contain a made-up line.
