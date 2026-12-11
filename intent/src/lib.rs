// Cyore's model: a tiny GPT trained from scratch on the command dataset (add-tiny-gpt,
// use-gpt-only), with its own byte-level BPE tokenizer. The `intent` binary (main.rs, gpt_cli.rs)
// trains and evaluates it; the agent uses `gpt::GptPredictor`. See intent/README.md.

pub mod bpe;
pub mod data;
pub mod gpt;
pub mod gpt_train;
pub mod metrics;
pub mod predict;
pub mod random;
