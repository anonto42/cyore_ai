// The int8 GPT compiled into the binary (Stage 4, use-gpt-only). build.rs puts either the real
// files or empty placeholders into OUT_DIR, so this always compiles.

use std::path::{Path, PathBuf};

/// Cyore's one brain (use-gpt-only): the tiny GPT. It writes commands, answers in words, plans
/// several steps and explains output (add-tiny-gpt).
static WEIGHTS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/gpt-q8.bpk"));
static META: &str = include_str!(concat!(env!("OUT_DIR"), "/gpt-meta.json"));
static TOKENIZER: &str = include_str!(concat!(env!("OUT_DIR"), "/gpt-tokenizer.json"));

/// The brain's name, as shown in reasons, `/status` and the banner.
pub const BRAIN: &str = "GPT";

/// The model directory used when nothing is embedded and no `--model` is given.
pub const DEFAULT_DIR: &str = "data/models/gpt";

/// The GPT built into this binary, if it was trained before the build: (int8 weights,
/// meta.json, tokenizer.json). All three or none.
pub fn embedded() -> Option<(&'static [u8], &'static str, &'static str)> {
    (!WEIGHTS.is_empty() && !META.is_empty() && !TOKENIZER.is_empty())
        .then_some((WEIGHTS, META, TOKENIZER))
}

/// Where the model comes from.
#[derive(Debug, Clone, PartialEq)]
pub enum ModelSource {
    /// The int8 model inside this binary.
    Embedded,
    /// A model directory on disk (`model.bpk` or `model-q8.bpk`, `meta.json`, `tokenizer.json`).
    Dir(PathBuf),
}

/// `--model DIR` wins; otherwise the embedded model if there is one; otherwise `default_dir`.
pub fn choose(flag: Option<&Path>, has_embedded: bool, default_dir: &Path) -> ModelSource {
    match flag {
        Some(dir) => ModelSource::Dir(dir.to_path_buf()),
        None if has_embedded => ModelSource::Embedded,
        None => ModelSource::Dir(default_dir.to_path_buf()),
    }
}

/// A short description for the banner and `/status`.
pub fn describe(source: &ModelSource) -> String {
    match source {
        ModelSource::Embedded => {
            let bytes = embedded().map_or(0, |(w, _, _)| w.len());
            format!("{BRAIN}, embedded int8 ({} KB)", bytes.div_ceil(1024))
        }
        ModelSource::Dir(dir) => format!("{BRAIN} from {}", dir.display()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_selection_order() {
        let default = Path::new(DEFAULT_DIR);
        let flag = Path::new("/tmp/m");
        assert_eq!(
            choose(Some(flag), true, default),
            ModelSource::Dir(flag.into())
        );
        assert_eq!(
            choose(Some(flag), false, default),
            ModelSource::Dir(flag.into())
        );
        assert_eq!(choose(None, true, default), ModelSource::Embedded);
        assert_eq!(
            choose(None, false, default),
            ModelSource::Dir(default.into())
        );
    }

    #[test]
    fn test_embedded_is_all_or_nothing() {
        // All three files were embedded or none: never a half model.
        assert_eq!(WEIGHTS.is_empty(), META.is_empty());
        assert_eq!(WEIGHTS.is_empty(), TOKENIZER.is_empty());
        if let Some((weights, meta, tokenizer)) = embedded() {
            assert!(!weights.is_empty() && meta.contains("\"config\""));
            assert!(tokenizer.contains("\"merges\""));
        }
    }

    #[test]
    fn test_describe() {
        assert_eq!(
            describe(&ModelSource::Dir("data/models/gpt".into())),
            "GPT from data/models/gpt"
        );
    }
}
