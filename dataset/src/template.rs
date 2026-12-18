// Command templates: whitespace-separated words, where a word may be a slot:
//
//   {dir}       required: the request must supply it
//   {dir?}      optional: the word disappears when no value is given
//   {dir=.}     optional with a default: `.` is used when no value is given
//   *.{ext}     a required slot after fixed text in the same word: `pdf` fills in as `*.pdf`
//               (add-find-by-type: people say "pdf files", the command needs `*.pdf`)
//
// `ls -la {dir?}` → `ls -la` or `ls -la Downloads`.
// Each word becomes one argument for std::process::Command in the Stage 3 agent, which is why
// slot values may never contain whitespace.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum SlotKind {
    Required,
    Optional,
    Default(String),
}

#[derive(Debug, Clone, PartialEq)]
enum Word {
    Literal(String),
    /// `prefix` is fixed text before the value in the same word (`*.` in `*.{ext}`), usually
    /// empty.
    Slot {
        name: String,
        kind: SlotKind,
        prefix: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Template {
    pub source: String,
    words: Vec<Word>,
}

impl Template {
    pub fn parse(source: &str) -> Result<Self, String> {
        let mut words = Vec::new();
        for word in source.split_whitespace() {
            // `*.{ext}`: fixed text, then a slot that ends the word.
            let (prefix, slot) = match word.find('{') {
                Some(at) if at > 0 && word.ends_with('}') => (&word[..at], &word[at..]),
                _ => ("", word),
            };
            let parsed = match slot.strip_prefix('{').and_then(|w| w.strip_suffix('}')) {
                Some(inner) => {
                    let (name, kind) = if let Some(name) = inner.strip_suffix('?') {
                        (name, SlotKind::Optional)
                    } else if let Some((name, default)) = inner.split_once('=') {
                        if default.is_empty() {
                            return Err(format!("template \"{source}\": empty default in {word}"));
                        }
                        (name, SlotKind::Default(default.to_string()))
                    } else {
                        (inner, SlotKind::Required)
                    };
                    if !is_slot_name(name) || prefix.contains(['{', '}']) {
                        return Err(format!("template \"{source}\": bad slot name in {word}"));
                    }
                    if !prefix.is_empty() && kind != SlotKind::Required {
                        return Err(format!(
                            "template \"{source}\": a slot after fixed text must be required, got {word}"
                        ));
                    }
                    Word::Slot {
                        name: name.to_string(),
                        kind,
                        prefix: prefix.to_string(),
                    }
                }
                None if word.contains('{') || word.contains('}') => {
                    return Err(format!(
                        "template \"{source}\": a slot must be a whole word, got {word}"
                    ));
                }
                None => Word::Literal(word.to_string()),
            };
            words.push(parsed);
        }
        match words.first() {
            Some(Word::Literal(_)) => Ok(Template {
                source: source.to_string(),
                words,
            }),
            _ => Err(format!(
                "template \"{source}\": must start with a program name"
            )),
        }
    }

    /// The program (first word), e.g. `ls`.
    pub fn program(&self) -> &str {
        match &self.words[0] {
            Word::Literal(p) => p,
            Word::Slot { .. } => unreachable!("parse guarantees a literal first word"),
        }
    }

    /// How someone might type the command itself as a request: the program, its plain-word
    /// arguments, and slot placeholders, without options or numbers. With every slot and with
    /// only the required ones: `grep -rn {text} {dir=.}` → ["grep {text} {dir}", "grep {text}"];
    /// `git remote -v` → ["git remote"].
    pub fn spoken_forms(&self) -> Vec<String> {
        let mut forms: Vec<String> = Vec::new();
        for all_slots in [true, false] {
            let words: Vec<String> =
                self.words
                    .iter()
                    .filter_map(|w| match w {
                        Word::Literal(text) if text.chars().all(|c| c.is_alphabetic()) => {
                            Some(text.clone())
                        }
                        Word::Literal(_) => None,
                        Word::Slot { name, kind, .. } => (all_slots || *kind == SlotKind::Required)
                            .then(|| format!("{{{name}}}")),
                    })
                    .collect();
            let form = words.join(" ");
            if !forms.contains(&form) {
                forms.push(form);
            }
        }
        forms
    }

    /// The template's slots in order: (name, kind).
    pub fn slots(&self) -> Vec<(&str, &SlotKind)> {
        self.words
            .iter()
            .filter_map(|w| match w {
                Word::Slot { name, kind, .. } => Some((name.as_str(), kind)),
                Word::Literal(_) => None,
            })
            .collect()
    }

    /// Fill in the slots. Every key in `values` must be a slot of this template.
    pub fn fill(&self, values: &BTreeMap<String, String>) -> Result<String, String> {
        for key in values.keys() {
            if !self.slots().iter().any(|(name, _)| name == key) {
                return Err(format!("template \"{}\" has no slot '{key}'", self.source));
            }
        }
        let mut out: Vec<String> = Vec::new();
        for word in &self.words {
            match word {
                Word::Literal(text) => out.push(text.clone()),
                Word::Slot { name, kind, prefix } => match (values.get(name), kind) {
                    (Some(value), _) => out.push(format!("{prefix}{value}")),
                    (None, SlotKind::Default(default)) => out.push(default.clone()),
                    (None, SlotKind::Optional) => {}
                    (None, SlotKind::Required) => {
                        return Err(format!(
                            "template \"{}\" needs a value for '{name}'",
                            self.source
                        ));
                    }
                },
            }
        }
        Ok(out.join(" "))
    }

    /// The reverse of `fill`: if `command` is this template with some slot values, return them
    /// (add-tiny-gpt: the GPT writes whole commands, and this finds the intent they belong to).
    /// A required slot takes exactly one word; an optional or default slot takes one word or
    /// none. A default slot whose word equals its default counts as not given, as `fill` would
    /// have written it. `ls -la src` matches `ls -la {dir?}` with dir = src.
    pub fn matches(&self, command: &str) -> Option<BTreeMap<String, String>> {
        let words: Vec<&str> = command.split_whitespace().collect();
        let mut values = BTreeMap::new();
        self.match_from(0, &words, &mut values).then_some(values)
    }

    /// Backtracking: does `self.words[at..]` match `rest`? Fills `values` on success.
    fn match_from(&self, at: usize, rest: &[&str], values: &mut BTreeMap<String, String>) -> bool {
        let Some(word) = self.words.get(at) else {
            return rest.is_empty();
        };
        match word {
            Word::Literal(text) => {
                rest.first() == Some(&text.as_str()) && self.match_from(at + 1, &rest[1..], values)
            }
            Word::Slot { name, kind, prefix } if !prefix.is_empty() => {
                // `*.{ext}` takes one word that starts with the fixed text: `*.pdf` → pdf.
                match rest.first().and_then(|w| w.strip_prefix(prefix.as_str())) {
                    Some(value) if !value.is_empty() => {
                        values.insert(name.clone(), value.to_string());
                        if self.match_from(at + 1, &rest[1..], values) {
                            return true;
                        }
                        values.remove(name);
                        false
                    }
                    _ => false,
                }
            }
            Word::Slot { name, kind, .. } => {
                // Try taking one word first, then (if allowed) none.
                if let Some(first) = rest.first() {
                    let is_default = matches!(kind, SlotKind::Default(d) if d == first);
                    if !is_default {
                        values.insert(name.clone(), first.to_string());
                    }
                    if self.match_from(at + 1, &rest[1..], values) {
                        return true;
                    }
                    values.remove(name);
                }
                *kind != SlotKind::Required && self.match_from(at + 1, rest, values)
            }
        }
    }
}

/// A slot name: lowercase letters and `_`, then digits for a second or third value of one kind
/// (`file2`, `count3`, add-value-learning). Shared by templates, phrasings and the human test set.
pub fn is_slot_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c == '_' || c.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn test_slot_after_fixed_text() {
        let t = Template::parse("find {dir=.} -name *.{ext}").unwrap();
        assert_eq!(
            t.fill(&values(&[("ext", "pdf")])).unwrap(),
            "find . -name *.pdf"
        );
        assert_eq!(
            t.matches("find Downloads -name *.pdf"),
            Some(values(&[("dir", "Downloads"), ("ext", "pdf")]))
        );
        assert_eq!(t.matches("find . -name report.pdf"), None);
        assert_eq!(t.matches("find . -name *."), None);
        assert_eq!(
            t.slots(),
            [
                ("dir", &SlotKind::Default(".".into())),
                ("ext", &SlotKind::Required)
            ]
        );
        // Only a required slot may follow fixed text, and a slot still ends its word.
        assert!(Template::parse("find -name *.{ext?}").is_err());
        assert!(Template::parse("find -name {ext}.txt").is_err());
    }

    #[test]
    fn test_required_slot() {
        let t = Template::parse("cat {file}").unwrap();
        assert_eq!(t.program(), "cat");
        assert_eq!(t.fill(&values(&[("file", "a.txt")])).unwrap(), "cat a.txt");
        assert!(t.fill(&values(&[])).unwrap_err().contains("needs a value"));
    }

    #[test]
    fn test_optional_slot_disappears() {
        let t = Template::parse("ls -la {dir?}").unwrap();
        assert_eq!(t.fill(&values(&[])).unwrap(), "ls -la");
        assert_eq!(t.fill(&values(&[("dir", "src")])).unwrap(), "ls -la src");
    }

    #[test]
    fn test_default_slot() {
        let t = Template::parse("find {dir=.} -name {pattern}").unwrap();
        assert_eq!(
            t.fill(&values(&[("pattern", "*.rs")])).unwrap(),
            "find . -name *.rs"
        );
        assert_eq!(
            t.slots(),
            vec![
                ("dir", &SlotKind::Default(".".to_string())),
                ("pattern", &SlotKind::Required)
            ]
        );
    }

    #[test]
    fn test_no_double_spaces() {
        let t = Template::parse("grep -rn {text} {dir?}").unwrap();
        let filled = t.fill(&values(&[("text", "TODO")])).unwrap();
        assert_eq!(filled, "grep -rn TODO");
        assert!(!filled.contains("  "));
    }

    #[test]
    fn test_unknown_value_rejected() {
        let t = Template::parse("pwd").unwrap();
        assert!(t.fill(&values(&[("dir", "x")])).is_err());
    }

    #[test]
    fn test_spoken_forms() {
        let forms = |t: &str| Template::parse(t).unwrap().spoken_forms();
        assert_eq!(
            forms("grep -rn {text} {dir=.}"),
            ["grep {text} {dir}", "grep {text}"]
        );
        assert_eq!(forms("git remote -v"), ["git remote"]);
        assert_eq!(forms("head -n 20 {file}"), ["head {file}"]);
        assert_eq!(forms("ls -la {dir?}"), ["ls {dir}", "ls"]);
        assert_eq!(forms("printenv PATH"), ["printenv PATH"]);
    }

    #[test]
    fn test_matches_is_the_reverse_of_fill() {
        let t = |s: &str| Template::parse(s).unwrap();
        assert_eq!(
            t("ls -la {dir?}").matches("ls -la src"),
            Some(values(&[("dir", "src")]))
        );
        assert_eq!(t("ls -la {dir?}").matches("ls -la"), Some(values(&[])));
        assert_eq!(t("ls -la {dir?}").matches("ls -l"), None);
        assert_eq!(t("cat {file}").matches("cat"), None);
        // A default written literally counts as not given.
        assert_eq!(
            t("find {dir=.} -name {pattern}").matches("find . -name *.rs"),
            Some(values(&[("pattern", "*.rs")]))
        );
        assert_eq!(
            t("grep -rn {text} {dir=.}").matches("grep -rn TODO src"),
            Some(values(&[("dir", "src"), ("text", "TODO")]))
        );
        assert_eq!(
            t("grep -rn {text} {dir=.}").matches("grep -rn TODO"),
            Some(values(&[("text", "TODO")]))
        );
        assert_eq!(t("pwd").matches("pwd extra"), None);
    }

    #[test]
    fn test_bad_templates() {
        assert!(Template::parse("{dir} ls").is_err());
        assert!(Template::parse("ls {dir").is_err());
        // `x{dir}` is a slot after fixed text (`*.{ext}`); text after a slot is not allowed.
        assert!(Template::parse("ls {dir}x").is_err());
        assert!(Template::parse("ls x{dir}y").is_err());
        assert!(Template::parse("ls {dir=}").is_err());
        assert!(Template::parse("").is_err());
    }

    #[test]
    fn test_slot_names() {
        for good in ["file", "file2", "count3", "list_by"] {
            assert!(is_slot_name(good), "{good}");
        }
        for bad in ["", "2count", "File", "_x", "a-b"] {
            assert!(!is_slot_name(bad), "{bad}");
        }
    }
}
