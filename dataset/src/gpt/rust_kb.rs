// Rust knowledge for the GPT corpus (add-rust-knowledge): reads the verified examples in
// `rust-kb/src/` and checks their format. The examples themselves are compiled, linted and
// tested as the `rust-kb` crate, so the code a transcript teaches is known to work.
//
// Format of one example (see rust-kb/src/lib.rs):
//
//     //! title: ...
//     //! ask: ...        at least three, training questions
//     //! dev: ...        at least one, held-out questions
//     //! explain: ...    one paragraph
//     // --- answer ---
//     ...code...
//     // --- end ---

use std::fs;
use std::path::{Path, PathBuf};

const ANSWER_START: &str = "// --- answer ---";
const ANSWER_END: &str = "// --- end ---";

/// The longest answer code: with its question and explanation it must fit the GPT's 512-token
/// context (about 3.6 bytes per token).
pub const MAX_CODE_BYTES: usize = 1400;
/// The longest explanation.
pub const MAX_EXPLAIN_BYTES: usize = 600;

/// One verified example.
#[derive(Debug, Clone, PartialEq)]
pub struct Example {
    /// Where it came from, e.g. `dsa/binary_search.rs`.
    pub file: String,
    pub title: String,
    pub asks: Vec<String>,
    pub dev: Vec<String>,
    pub explain: String,
    pub code: String,
}

impl Example {
    /// What Cyore answers: the explanation, then the code.
    pub fn answer(&self) -> String {
        format!("{}\n\n{}", self.explain, self.code)
    }

    /// Whether this is a data-structure or algorithm example (its cost must be stated).
    pub fn is_dsa(&self) -> bool {
        self.file.starts_with("dsa/")
    }
}

/// Parse one example file. `file` names it in errors.
pub fn parse(file: &str, text: &str) -> Result<Example, String> {
    let mut e = Example {
        file: file.to_string(),
        title: String::new(),
        asks: Vec::new(),
        dev: Vec::new(),
        explain: String::new(),
        code: String::new(),
    };
    for line in text.lines() {
        let Some(header) = line.strip_prefix("//!") else {
            continue;
        };
        let header = header.trim();
        let Some((key, value)) = header.split_once(':') else {
            return Err(format!("{file}: header line without a key: {line}"));
        };
        let value = value.trim().to_string();
        match key.trim() {
            "title" => e.title = value,
            "ask" => e.asks.push(value),
            "dev" => e.dev.push(value),
            "explain" => e.explain = value,
            other => return Err(format!("{file}: unknown header key '{other}'")),
        }
    }
    let (Some(start), Some(end)) = (text.find(ANSWER_START), text.find(ANSWER_END)) else {
        return Err(format!(
            "{file}: no answer (between {ANSWER_START} and {ANSWER_END})"
        ));
    };
    if end < start {
        return Err(format!("{file}: {ANSWER_END} comes before {ANSWER_START}"));
    }
    e.code = text[start + ANSWER_START.len()..end].trim().to_string();
    check(&e)?;
    Ok(e)
}

/// The format rules (rust-knowledge spec): every problem in one message.
fn check(e: &Example) -> Result<(), String> {
    let mut problems = Vec::new();
    if e.title.is_empty() {
        problems.push("no title".to_string());
    }
    if e.asks.len() < 3 {
        problems.push(format!("{} ask: lines (at least 3)", e.asks.len()));
    }
    if e.dev.is_empty() {
        problems.push("no dev: line".to_string());
    }
    let lower = |s: &String| s.to_lowercase();
    for d in &e.dev {
        if e.asks.iter().map(lower).any(|a| a == d.to_lowercase()) {
            problems.push(format!("dev question is also an ask: {d}"));
        }
    }
    if e.explain.is_empty() {
        problems.push("no explain: line".to_string());
    } else if e.explain.len() > MAX_EXPLAIN_BYTES {
        problems.push(format!(
            "explanation is {} bytes (at most {MAX_EXPLAIN_BYTES})",
            e.explain.len()
        ));
    }
    if e.code.is_empty() {
        problems.push("empty answer".to_string());
    } else if e.code.len() > MAX_CODE_BYTES {
        problems.push(format!(
            "answer is {} bytes (at most {MAX_CODE_BYTES})",
            e.code.len()
        ));
    }
    if e.code.contains("<|") {
        problems.push("answer contains a special token marker <|".to_string());
    }
    if e.is_dsa() && !e.explain.contains("O(") {
        problems.push("a dsa/ example must state its cost, e.g. O(n log n)".to_string());
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(format!("{}: {}", e.file, problems.join("; ")))
    }
}

/// Every `.rs` file under `dir` except `lib.rs` and `mod.rs`, sorted (so the corpus is the same
/// on every machine).
fn example_files(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let entries = fs::read_dir(&d).map_err(|e| format!("{}: {e}", d.display()))?;
        for entry in entries {
            let path = entry.map_err(|e| e.to_string())?.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|x| x == "rs")
                && !matches!(
                    path.file_name().and_then(|n| n.to_str()),
                    Some("lib.rs" | "mod.rs")
                )
            {
                files.push(path);
            }
        }
    }
    files.sort();
    Ok(files)
}

/// Read and check every example under `dir` (e.g. `rust-kb/src`). Fails with every problem.
pub fn load(dir: &Path) -> Result<Vec<Example>, Vec<String>> {
    let files = example_files(dir).map_err(|e| vec![e])?;
    let (mut examples, mut errors) = (Vec::new(), Vec::new());
    for path in files {
        let name = path
            .strip_prefix(dir)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        match fs::read_to_string(&path) {
            Ok(text) => match parse(&name, &text) {
                Ok(e) => examples.push(e),
                Err(e) => errors.push(e),
            },
            Err(e) => errors.push(format!("{name}: {e}")),
        }
    }
    // A question must lead to one answer: no question in two examples, or in both splits.
    let mut seen = std::collections::BTreeMap::new();
    for e in &examples {
        for q in e.asks.iter().chain(&e.dev) {
            if let Some(other) = seen.insert(q.to_lowercase(), e.file.clone())
                && other != e.file
            {
                errors.push(format!("{}: question also in {other}: {q}", e.file));
            }
        }
    }
    if errors.is_empty() {
        Ok(examples)
    } else {
        Err(errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = "//! title: T\n//! ask: a one\n//! ask: a two\n//! ask: a three\n\
        //! dev: d one\n//! explain: Costs O(n).\n\n// --- answer ---\nfn f() {}\n// --- end ---\n\
        #[cfg(test)]\nmod tests {}\n";

    #[test]
    fn test_parse_good() {
        let e = parse("dsa/x.rs", GOOD).unwrap();
        assert_eq!(e.title, "T");
        assert_eq!(e.asks.len(), 3);
        assert_eq!(e.dev, ["d one"]);
        assert_eq!(e.code, "fn f() {}");
        assert_eq!(e.answer(), "Costs O(n).\n\nfn f() {}");
    }

    #[test]
    fn test_bad_examples_are_named() {
        let no_dev = GOOD.replace("//! dev: d one\n", "");
        assert!(parse("lang/x.rs", &no_dev).unwrap_err().contains("no dev"));
        let no_cost = GOOD.replace("Costs O(n).", "Fast.");
        assert!(parse("dsa/x.rs", &no_cost).unwrap_err().contains("cost"));
        assert!(parse("lang/x.rs", &no_cost).is_ok());
        let long = GOOD.replace("fn f() {}", &"x".repeat(MAX_CODE_BYTES + 1));
        assert!(parse("lang/x.rs", &long).unwrap_err().contains("bytes"));
        let leak = GOOD.replace("//! dev: d one", "//! dev: A ONE");
        assert!(
            parse("lang/x.rs", &leak)
                .unwrap_err()
                .contains("also an ask")
        );
        let unknown = GOOD.replace("//! title: T", "//! titel: T");
        assert!(parse("lang/x.rs", &unknown).unwrap_err().contains("titel"));
    }

    /// The real examples: every one parses and passes the format rules.
    #[test]
    fn test_every_rust_kb_example_is_well_formed() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rust-kb/src");
        let examples = load(&dir).unwrap_or_else(|errors| panic!("{}", errors.join("\n")));
        assert!(examples.len() >= 2);
        assert!(examples.iter().any(Example::is_dsa));
    }
}
