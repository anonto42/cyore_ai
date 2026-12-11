// Cyore's Rust knowledge base (add-rust-knowledge): small, verified examples of the language and
// of data structures and algorithms. Every example is a module here, so `cargo test` compiles,
// lints and tests all of them: an answer Cyore gives about Rust is code that is known to work.
//
// The format of one example (checked by `dataset/src/gpt/rust_kb.rs`):
//
//     //! title: Binary search on a sorted slice
//     //! ask: how do i binary search in rust          (training questions, at least three)
//     //! dev: find a value in a sorted array fast     (held-out questions, at least one)
//     //! explain: One paragraph: what, why, and for dsa/ the big-O cost.
//
//     // --- answer ---
//     ...the code shown as the answer (at most 1,400 bytes)...
//     // --- end ---
//
//     #[cfg(test)]
//     mod tests { ... }                               (tests prove the answer; not shown)

pub mod dsa;
pub mod lang;
