# Tasks

## 1. Format and checks
- [x] 1.1 `rust-kb` crate (std only) in the workspace; two reference examples
- [x] 1.2 Parser and format checks in `dataset/src/gpt/rust_kb.rs`, tested on every example
- [x] 1.3 `gpt-corpus` adds the transcripts (`--rust DIR`)

## 2. First batch
- [x] 2.1 Language concepts (`lang/`)
- [x] 2.2 Data structures and algorithms (`dsa/`), costs stated
- [x] 2.3 All examples pass `cargo test -p rust-kb` and clippy

## 3. Finish
- [x] 3.1 Docs (rust-kb/README.md, CHANGELOG)
- [ ] 3.3 Retrain/fine-tune the GPT with the examples (context 1,024) and measure dev answers
- [ ] 3.4 More batches: async, macros, unsafe-free FFI notes, modules/crates, testing patterns, more DSA
- [x] 3.2 `make check`; `openspec validate add-rust-knowledge --strict`
