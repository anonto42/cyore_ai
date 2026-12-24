// The GPT corpus (add-tiny-gpt): chat-format transcripts that teach Cyore's tiny GPT to write
// commands, explain their output, plan several steps, and answer questions in words.
//
//   cards    hand-written answers about each allowed program and about Cyore itself
//   outputs  seeded, realistic outputs of common read-only commands, each paired with an
//            explanation computed from the same values (so explanations are always true)
//   plans    goals that take several commands
//   names    made-up names, so the GPT learns to copy names instead of memorising them
//   rust_kb  verified Rust examples (rust-kb/src), answered as explanation + code
//   dialogues  multi-turn conversations: follow-ups and chains (add-conversation-context)
//   corpus   puts it all together as transcripts (see design.md, decision 4)

pub mod cards;
pub mod corpus;
pub mod dialogues;
pub mod facts;
pub mod logs;
pub mod names;
pub mod outputs;
pub mod plans;
pub mod rust_kb;
