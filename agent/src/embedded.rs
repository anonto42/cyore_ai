// Cyore's int8 brains compiled into the binary (Stage 4, add-router-brains): the router and the
// GPT. build.rs puts either the real files or empty placeholders into OUT_DIR, so this always
// compiles; an empty brain is "not embedded".

use std::path::{Path, PathBuf};

/// The router (add-router-brains): the joint intent + slot model. Fast; it picks the kind of job
/// and writes commands from the catalog's templates.
static ROUTER_WEIGHTS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/router-q8.bpk"));
static ROUTER_META: &str = include_str!(concat!(env!("OUT_DIR"), "/router-meta.json"));

/// The tiny GPT (add-tiny-gpt). It answers in words, plans several steps and explains output,
/// and writes commands for requests the router passes on.
static WEIGHTS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/gpt-q8.bpk"));
static META: &str = include_str!(concat!(env!("OUT_DIR"), "/gpt-meta.json"));
static TOKENIZER: &str = include_str!(concat!(env!("OUT_DIR"), "/gpt-tokenizer.json"));

/// The GPT's directory used when it is not embedded and no `--model` is given.
pub const DEFAULT_DIR: &str = "data/models/gpt";
/// The router's directory used when it is not embedded and no `--router` is given.
pub const ROUTER_DIR: &str = "data/models/router";

/// The GPT built into this binary, if it was trained before the build: (int8 weights,
/// meta.json, tokenizer.json). All three or none.
pub fn embedded() -> Option<(&'static [u8], &'static str, &'static str)> {
    (!WEIGHTS.is_empty() && !META.is_empty() && !TOKENIZER.is_empty())
        .then_some((WEIGHTS, META, TOKENIZER))
}

/// The router built into this binary, if it was trained before the build: (int8 weights,
/// meta.json). Both or none.
pub fn router() -> Option<(&'static [u8], &'static str)> {
    (!ROUTER_WEIGHTS.is_empty() && !ROUTER_META.is_empty()).then_some((ROUTER_WEIGHTS, ROUTER_META))
}

/// Which brains answer (`--brain`, add-router-brains).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Brain {
    /// The router first, the GPT for what the router passes on (the default). With only one of
    /// them available, that one alone.
    Auto,
    /// The router alone.
    Router,
    /// The GPT alone.
    Gpt,
}

impl Brain {
    pub fn parse(name: &str) -> Option<Brain> {
        match name {
            "auto" => Some(Brain::Auto),
            "router" => Some(Brain::Router),
            "gpt" => Some(Brain::Gpt),
            _ => None,
        }
    }
}

/// Where a brain comes from.
#[derive(Debug, Clone, PartialEq)]
pub enum ModelSource {
    /// The int8 model inside this binary.
    Embedded,
    /// A model directory on disk.
    Dir(PathBuf),
}

/// The flag's directory wins; otherwise the embedded model if there is one; otherwise
/// `default_dir`.
pub fn choose(flag: Option<&Path>, has_embedded: bool, default_dir: &Path) -> ModelSource {
    match flag {
        Some(dir) => ModelSource::Dir(dir.to_path_buf()),
        None if has_embedded => ModelSource::Embedded,
        None => ModelSource::Dir(default_dir.to_path_buf()),
    }
}

/// A short description of one brain, e.g. "GPT, embedded int8 (2350 KB)" or
/// "router from data/models/router".
pub fn describe_one(name: &str, source: &ModelSource) -> String {
    match source {
        ModelSource::Embedded => {
            let bytes = if name == "GPT" {
                embedded().map_or(0, |(w, _, _)| w.len())
            } else {
                router().map_or(0, |(w, _)| w.len())
            };
            format!("{name}, embedded int8 ({} KB)", bytes.div_ceil(1024))
        }
        ModelSource::Dir(dir) => format!("{name} from {}", dir.display()),
    }
}

/// The brains in use, for the banner and `/status`: "router (…) → GPT (…)" when routed.
pub fn describe(router: Option<&ModelSource>, gpt: Option<&ModelSource>) -> String {
    match (router, gpt) {
        (Some(r), Some(g)) => format!(
            "{}, then {} when the router is unsure",
            describe_one("router", r),
            describe_one("GPT", g)
        ),
        (Some(r), None) => describe_one("router", r),
        (None, Some(g)) => describe_one("GPT", g),
        (None, None) => "no brain".to_string(),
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
        // Each brain's files were embedded together or not at all: never a half model.
        assert_eq!(WEIGHTS.is_empty(), META.is_empty());
        assert_eq!(WEIGHTS.is_empty(), TOKENIZER.is_empty());
        assert_eq!(ROUTER_WEIGHTS.is_empty(), ROUTER_META.is_empty());
        if let Some((weights, meta, tokenizer)) = embedded() {
            assert!(!weights.is_empty() && meta.contains("\"config\""));
            assert!(tokenizer.contains("\"merges\""));
        }
        if let Some((weights, meta)) = router() {
            assert!(!weights.is_empty() && meta.contains("\"labels\""));
        }
    }

    #[test]
    fn test_brain_names() {
        assert_eq!(Brain::parse("auto"), Some(Brain::Auto));
        assert_eq!(Brain::parse("router"), Some(Brain::Router));
        assert_eq!(Brain::parse("gpt"), Some(Brain::Gpt));
        assert_eq!(Brain::parse("joint"), None);
    }

    #[test]
    fn test_describe() {
        let gpt = ModelSource::Dir("data/models/gpt".into());
        let router = ModelSource::Dir("data/models/router".into());
        assert_eq!(describe(None, Some(&gpt)), "GPT from data/models/gpt");
        assert_eq!(
            describe(Some(&router), None),
            "router from data/models/router"
        );
        assert_eq!(
            describe(Some(&router), Some(&gpt)),
            "router from data/models/router, then GPT from data/models/gpt when the router is unsure"
        );
    }
}
