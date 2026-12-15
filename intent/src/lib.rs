// Cyore's models, trained from scratch on the command dataset (add-router-brains):
// - `router`: the joint intent + slot model. Fast (seconds to train, milliseconds to run); it
//   picks the kind of job and, for commands, fills the intent's template itself.
// - `gpt`: a tiny GPT with its own byte-level BPE tokenizer (add-tiny-gpt). Slow to train; it
//   answers in words, plans and explains output when the router passes a request on.
// The `intent` binary (main.rs, router_cli.rs, gpt_cli.rs) trains and evaluates both; the agent
// uses `router::Predictor` and `gpt::GptPredictor`. See intent/README.md.

pub mod bpe;
pub mod data;
pub mod gpt;
pub mod gpt_train;
pub mod metrics;
pub mod predict;
pub mod random;
pub mod router;
