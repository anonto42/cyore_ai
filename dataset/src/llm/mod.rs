// Training data for other models and tools (add-llm-data): the library behind `llm-data`.
//
// Cyore's own data has Cyore's own shapes (router examples, GPT transcripts). Other models and
// services want one of a handful of standard JSONL shapes instead. Every shape is read into, and
// written from, one type in the middle (`format::Conversation`), so N formats need N readers and
// N writers, not a converter for every pair.
//
//   format  the standard shapes: messages (OpenAI / ChatML / Hugging Face), sharegpt, gemini,
//           alpaca, prompt-completion, and dpo (checked only)
//   source  Cyore's data → conversations (command dataset lines, GPT transcripts)
//   check   what makes a file safe to upload: valid lines, right fields, turn order, no secrets,
//           no duplicates, no prompt in both train and validation
//   split   a seeded train/validation split that keeps every copy of a prompt on one side

pub mod check;
pub mod format;
pub mod source;
pub mod split;

/// The key two prompts are compared by: lowercase, with runs of whitespace made one space.
/// "Show  my Files" and "show my files" are the same request to a model.
pub fn normalise_prompt(prompt: &str) -> String {
    prompt
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalise_prompt() {
        assert_eq!(normalise_prompt("  Show  my\tFiles "), "show my files");
    }
}
