// The int8 model compiled into the binary (Stage 4). build.rs puts either the real files or
// empty placeholders into OUT_DIR, so this always compiles.

use std::path::{Path, PathBuf};

static WEIGHTS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/model-q8.bpk"));
static META: &str = include_str!(concat!(env!("OUT_DIR"), "/meta.json"));
/// The seq2seq transformer (`--brain transformer`), if it was trained before the build.
static SEQ2SEQ_WEIGHTS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/seq2seq-q8.bpk"));
static SEQ2SEQ_META: &str = include_str!(concat!(env!("OUT_DIR"), "/seq2seq-meta.json"));

/// Which model interprets requests.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Brain {
    /// The joint intent + slot model (`--brain joint`).
    Joint,
    /// The tiny seq2seq transformer (default since default-transformer-brain: it passes the
    /// 70% test intent target, 71.1%, where the joint model does not, 64.5%).
    Transformer,
}

impl Brain {
    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "joint" => Some(Brain::Joint),
            "transformer" => Some(Brain::Transformer),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Brain::Joint => "joint model",
            Brain::Transformer => "transformer",
        }
    }

    /// The model directory used when nothing is embedded and no `--model` is given.
    pub fn default_dir(self) -> &'static str {
        match self {
            Brain::Joint => "data/models/intent",
            Brain::Transformer => "data/models/seq2seq",
        }
    }

    /// The embedded files for this brain, if any.
    pub fn embedded(self) -> Option<(&'static [u8], &'static str)> {
        match self {
            Brain::Joint => embedded(),
            Brain::Transformer => (!SEQ2SEQ_WEIGHTS.is_empty() && !SEQ2SEQ_META.is_empty())
                .then_some((SEQ2SEQ_WEIGHTS, SEQ2SEQ_META)),
        }
    }
}

/// The embedded weights and meta.json, if this binary was built with a model.
pub fn embedded() -> Option<(&'static [u8], &'static str)> {
    (!WEIGHTS.is_empty() && !META.is_empty()).then_some((WEIGHTS, META))
}

/// Where the model comes from.
#[derive(Debug, Clone, PartialEq)]
pub enum ModelSource {
    /// The int8 model inside this binary.
    Embedded,
    /// A model directory on disk (f32 `model.bpk` + `meta.json`).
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

/// A short description for the banner and `--help`.
pub fn describe(source: &ModelSource, brain: Brain) -> String {
    match source {
        ModelSource::Embedded => {
            let bytes = brain.embedded().map_or(0, |(w, _)| w.len());
            format!(
                "{}, embedded int8 ({} KB)",
                brain.name(),
                bytes.div_ceil(1024)
            )
        }
        ModelSource::Dir(dir) => format!("{} from {}", brain.name(), dir.display()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_selection_order() {
        let default = Path::new("data/models/intent");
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
    fn test_brain_names() {
        assert_eq!(Brain::parse("joint"), Some(Brain::Joint));
        assert_eq!(Brain::parse("transformer"), Some(Brain::Transformer));
        assert_eq!(Brain::parse("gpt"), None);
        assert_eq!(Brain::Transformer.default_dir(), "data/models/seq2seq");
    }

    #[test]
    fn test_embedded_is_all_or_nothing() {
        // Either both files were embedded or neither: never a half model.
        assert_eq!(WEIGHTS.is_empty(), META.is_empty());
        assert_eq!(SEQ2SEQ_WEIGHTS.is_empty(), SEQ2SEQ_META.is_empty());
        if let Some((weights, meta)) = embedded() {
            assert!(!weights.is_empty() && meta.contains("\"vocab\""));
        }
    }
}
