// The int8 router compiled into the binary (Stage 4). build.rs puts either the real files or empty
// placeholders into OUT_DIR, so this always compiles; an empty router is "not embedded". (The
// language model, Qwen, is far too big for this: `cyore model install` downloads it.)

static ROUTER_WEIGHTS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/router-q8.bpk"));
static ROUTER_META: &str = include_str!(concat!(env!("OUT_DIR"), "/router-meta.json"));

/// The directory used when no router is embedded and no `--router` is given.
pub const ROUTER_DIR: &str = "data/models/router";

/// The router built into this binary, if it was trained before the build: (int8 weights,
/// meta.json). Both or none.
pub fn router() -> Option<(&'static [u8], &'static str)> {
    (!ROUTER_WEIGHTS.is_empty() && !ROUTER_META.is_empty()).then_some((ROUTER_WEIGHTS, ROUTER_META))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_embedded_is_all_or_nothing() {
        assert_eq!(ROUTER_WEIGHTS.is_empty(), ROUTER_META.is_empty());
        if let Some((_, meta)) = router() {
            assert!(meta.contains("\"labels\""));
        }
    }
}
