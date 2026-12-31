// Built-in tool command catalog (add-tool-catalog-learning):
// Vetted single-command entries imported from local, permissively-licensed datasets in
// `data/external/` by `make tool-catalog-import` into `dataset/external/tool-catalog.txt`.
//
// Embedded with `include_str!` and parsed lazily on the first `forms()` call so startup cost is
// zero and Cyore adds no new dependencies (reuses `dataset::learned::parse`).

use std::sync::OnceLock;

use dataset::learned::{LearnedTool, parse};

const CATALOG_TEXT: &str = include_str!("../../dataset/external/tool-catalog.txt");

fn catalog() -> &'static [LearnedTool] {
    static CATALOG: OnceLock<Vec<LearnedTool>> = OnceLock::new();
    CATALOG.get_or_init(|| parse(CATALOG_TEXT).0)
}

/// Returns the catalog `(phrase, command)` forms for `tool` (case-insensitive), or an empty slice
/// if the tool is not in the built-in catalog. Programs that Cyore refuses to learn are never
/// returned even if someone edited the catalog file by hand.
pub fn forms(tool: &str) -> Vec<(String, String)> {
    let name = tool.trim().to_ascii_lowercase();
    if crate::safety::not_learnable(&name).is_some() {
        return Vec::new();
    }
    catalog()
        .iter()
        .find(|t| t.name == name)
        .map(|t| t.forms.clone())
        .unwrap_or_default()
}

/// Number of tools in the built-in catalog.
pub fn tool_count() -> usize {
    catalog().len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_catalog_parses_without_warnings() {
        let (tools, warnings) = parse(CATALOG_TEXT);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert!(
            tools.len() > 500,
            "expected 500+ tools, got {}",
            tools.len()
        );
    }

    #[test]
    fn test_nmap_forms_present() {
        let nmap = forms("nmap");
        assert!(
            nmap.len() >= 20,
            "expected 20+ nmap forms, got {}",
            nmap.len()
        );
        assert!(nmap.iter().all(|(_, c)| c.starts_with("nmap")));
    }

    #[test]
    fn test_never_learnable_and_allowlist_return_empty() {
        assert!(forms("bash").is_empty());
        assert!(forms("sudo").is_empty());
        assert!(forms("ls").is_empty());
        assert!(forms("binwalk").is_empty());
        assert!(forms("no-such-tool-xyz").is_empty());
    }
}
