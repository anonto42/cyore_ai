// The router (add-router-brains): the joint intent + slot model, back from git history.
//
// It reads a request once and says two things:
//   1. which kind of job it is (the intent head: one of the catalog's intents, or `unknown`), and
//   2. which words are the values the command needs (the slot head: a tag per word).
// With the intent's command template (dataset::template) those two make a command, so the router
// is also Cyore's *command specialist*. When it is unsure, the agent hands the request to the
// GPT, the specialist for words, plans and explanations (agent/src/tools.rs, RoutedInterpreter).
//
// Why bring it back: it trains in seconds, not hours, and it copies names from the request
// exactly (the GPT's weak spot). The math is in openspec/changes/add-router-brains/design.md.
//
//   model.rs   embedding (+ optional character n-grams) → BiGRU → intent head + slot head
//   ngrams.rs  hashed character n-gram pieces (off by default)
//   vocab.rs   word list and labels (intents, slot tags)
//   batch.rs   examples → equal-length batches, word dropout
//   train.rs   the training loop (Adam, best development exact match, early stopping)
//   store.rs   save/load (f32 and int8), also from bytes compiled into a binary
//   predict.rs the decoding rules and `Predictor`

pub mod batch;
pub mod model;
pub mod ngrams;
pub mod predict;
pub mod store;
pub mod train;
pub mod vocab;

pub use predict::Predictor;

/// Where the router is saved by default.
pub const DEFAULT_DIR: &str = "data/models/router";

#[cfg(test)]
mod tests;
