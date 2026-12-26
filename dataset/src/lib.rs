// The parts of the dataset crate other crates must share exactly: the tokenization rule,
// command templates, and the catalog itself. The `intent` model depends on this library so it
// tokenizes requests and fills commands precisely as the dataset did; the agent tests its
// allowlist against every command in the catalog, and its built-in tools against every
// phrasing (`grammar`). `human` reads a test set written by a person.

pub mod catalog;
/// The training examples, made in memory from the compiled-in catalog (replace-brains-with-qwen).
pub mod examples;
/// Requests Cyore must refuse, from an outside dataset (add-external-refusals).
pub mod external;
pub mod generate;
pub mod gpt;
pub mod grammar;
pub mod human;
/// New ways of asking, from outside datasets (add-imported-phrasings).
pub mod imported;
pub mod learned;
/// Training data for other models and tools (add-llm-data): formats, checks, split.
pub mod llm;
/// The seeded RNG (also compiled into the generator binary).
pub mod random;
pub mod template;
pub mod tokenize;
pub mod validate;
