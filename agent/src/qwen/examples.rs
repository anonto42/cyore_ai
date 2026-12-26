// The catalog examples nearest to a request, and the grammar made from them.
//
// "Nearest" is plain word overlap, rarer words counting more (the idea behind TF-IDF search). It
// only has to get the right command among the first eight; the model makes the choice.

use std::collections::{BTreeMap, HashMap, HashSet};

use dataset::generate::Example;
use dataset::template::{SlotKind, Template};
use dataset::tokenize::tokenize;

use crate::brain::UNKNOWN;

/// Training examples per intent: the generator's own default.
const PER_INTENT: usize = 300;
/// Extra requests to refuse shown after the nearest intents. On the development set, 3 with the
/// 0.5 threshold cut commands for unsupported requests from 21 to 3 of 33.
const REFUSALS: usize = 3;

struct Entry {
    text: String,
    /// The command, or `unknown`.
    command: String,
    intent: u16,
    /// Different words in the request, without its values.
    words: u16,
}

pub struct Index {
    entries: Vec<Entry>,
    intents: Vec<(String, Option<Template>)>,
    /// Word → the entries that contain it.
    postings: HashMap<String, Vec<u32>>,
    /// Words of the requests that are not values, for typo correction (sorted).
    vocabulary: Vec<String>,
}

fn words_of(text: &str) -> HashSet<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|w| !w.is_empty())
        .map(String::from)
        .collect()
}

impl Index {
    /// `skills` is the text of skills.txt: a learned tool's forms are examples like any other,
    /// so the model understands other ways of asking for them without training.
    pub fn new(skills: &str) -> Self {
        // The catalog is checked by the dataset crate's tests; a broken skills file must not
        // take the catalog with it.
        let (examples, templates) = dataset::examples::training(skills, PER_INTENT)
            .or_else(|_| dataset::examples::training("", PER_INTENT))
            .expect("the built-in catalog is valid");
        Index::build(examples, &templates)
    }

    fn build(examples: Vec<Example>, templates: &[(String, String)]) -> Self {
        let mut intents: Vec<(String, Option<Template>)> = Vec::new();
        let mut number: HashMap<String, u16> = HashMap::new();
        let mut entries = Vec::with_capacity(examples.len());
        let mut postings: HashMap<String, Vec<u32>> = HashMap::new();
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        for e in examples {
            let intent = *number.entry(e.intent.clone()).or_insert_with(|| {
                let template = templates
                    .iter()
                    .find(|(name, _)| *name == e.intent)
                    .and_then(|(_, source)| Template::parse(source).ok());
                intents.push((e.intent.clone(), template));
                (intents.len() - 1) as u16
            });
            // Only the words around the values count: "docs" in "show the files in docs" says
            // nothing about what is asked, but as a rare word it would decide the search.
            let mut around = String::new();
            for (token, tag) in e.tokens.iter().zip(&e.tags) {
                if tag == "O" {
                    *seen.entry(token.to_lowercase()).or_default() += 1;
                    around.push_str(token);
                    around.push(' ');
                }
            }
            let words = words_of(&around);
            for w in &words {
                postings
                    .entry(w.clone())
                    .or_default()
                    .push(entries.len() as u32);
            }
            entries.push(Entry {
                text: e.text,
                command: e.command.unwrap_or_else(|| UNKNOWN.to_string()),
                intent,
                words: words.len().max(1) as u16,
            });
        }
        Index {
            entries,
            intents,
            postings,
            // A word seen once may be a slip in an outside dataset.
            vocabulary: seen
                .into_iter()
                .filter(|(_, n)| *n > 1)
                .map(|(w, _)| w)
                .collect(),
        }
    }

    pub fn words(&self) -> &[String] {
        &self.vocabulary
    }

    /// The request and the command (or `unknown`) of example `i`.
    pub fn example(&self, i: usize) -> (&str, &str) {
        (&self.entries[i].text, &self.entries[i].command)
    }

    fn template(&self, i: usize) -> Option<&Template> {
        self.intents[self.entries[i].intent as usize].1.as_ref()
    }

    /// The nearest example of each of the `limit` nearest intents, best first, then an
    /// example of each of `guesses` (intents) not among them, then more requests to refuse.
    pub fn nearest(&self, text: &str, limit: usize, guesses: &[&str]) -> Vec<usize> {
        let mut scores = vec![0f32; self.entries.len()];
        // Sorted, so the sums (and so ties) are the same on every run.
        let mut words: Vec<String> = words_of(text).into_iter().collect();
        words.sort();
        for w in &words {
            let Some(found) = self.postings.get(w) else {
                continue;
            };
            let weight = (self.entries.len() as f32 / found.len() as f32).ln();
            for &i in found {
                scores[i as usize] += weight;
            }
        }
        // Best example per intent, then the best intents.
        let mut best: Vec<Option<(f32, usize)>> = vec![None; self.intents.len()];
        for (i, entry) in self.entries.iter().enumerate() {
            if scores[i] <= 0.0 {
                continue;
            }
            let score = scores[i] / f32::from(entry.words).sqrt();
            let slot = &mut best[entry.intent as usize];
            if slot.is_none_or(|(s, _)| score > s) {
                *slot = Some((score, i));
            }
        }
        let mut found: Vec<(f32, usize)> = best.into_iter().flatten().collect();
        found.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        let mut shown: Vec<usize> = found.into_iter().take(limit).map(|(_, i)| i).collect();
        for guess in guesses {
            let of = |i: &usize| self.intents[self.entries[*i].intent as usize].0 == *guess;
            if shown.iter().any(of) {
                continue;
            }
            let score = |i: &usize| scores[*i] / f32::from(self.entries[*i].words).sqrt();
            shown.extend(
                (0..self.entries.len())
                    .filter(of)
                    .max_by(|a, b| score(a).total_cmp(&score(b)).then(b.cmp(a))),
            );
        }
        {
            // More of the nearest requests Cyore refuses, after the best eight: with at most one
            // among them the model hardly ever answers `unknown`.
            let mut refused: Vec<(f32, usize)> = (0..self.entries.len())
                .filter(|&i| scores[i] > 0.0 && self.entries[i].command == UNKNOWN)
                .map(|i| (scores[i] / f32::from(self.entries[i].words).sqrt(), i))
                .collect();
            refused.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
            let more: Vec<usize> = refused
                .into_iter()
                .map(|(_, i)| i)
                .filter(|i| !shown.contains(i))
                .take(REFUSALS)
                .collect();
            shown.extend(more);
        }
        shown
    }

    /// A llama.cpp grammar (GBNF) that allows exactly the command forms of `shown`, with values
    /// that are words of `text` (or a form's own default), or `unknown`.
    pub fn grammar(&self, text: &str, shown: &[usize]) -> String {
        let values = values(text);
        let mut forms = vec![quoted(UNKNOWN)];
        for &i in shown {
            let Some(template) = self.template(i) else {
                continue;
            };
            if values.is_empty()
                && template
                    .slots()
                    .iter()
                    .any(|(_, k)| **k == SlotKind::Required)
            {
                continue;
            }
            let mut form = String::new();
            for (n, word) in template.source.split_whitespace().enumerate() {
                let space = if n == 0 { "" } else { " " };
                let Some(at) = word.find('{') else {
                    form.push_str(&format!("{} ", quoted(&format!("{space}{word}"))));
                    continue;
                };
                let (prefix, slot) = word.split_at(at);
                let lead = quoted(&format!("{space}{prefix}"));
                let inner = slot.trim_matches(['{', '}']);
                let piece = match (inner.split_once('='), values.is_empty()) {
                    (Some((_, default)), true) => format!("{lead} {} ", quoted(default)),
                    (Some((_, default)), false) => {
                        format!("{lead} (value | {}) ", quoted(default))
                    }
                    // An optional value with nothing to fill it: left out.
                    (None, true) => String::new(),
                    (None, false) if inner.ends_with('?') => format!("({lead} value)? "),
                    (None, false) => format!("{lead} value "),
                };
                form.push_str(&piece);
            }
            let form = form.trim().to_string();
            if !forms.contains(&form) {
                forms.push(form);
            }
        }
        let mut grammar = format!("root ::= {}\n", forms.join(" | "));
        if !values.is_empty() {
            let values: Vec<String> = values.iter().map(|v| quoted(v)).collect();
            grammar.push_str(&format!("value ::= {}\n", values.join(" | ")));
        }
        grammar
    }

    /// The intent and values of a command the model wrote: the first of `shown` it fits.
    pub fn read(
        &self,
        command: &str,
        shown: &[usize],
    ) -> Option<(String, BTreeMap<String, String>)> {
        shown.iter().find_map(|&i| {
            let slots = self.template(i)?.matches(command)?;
            let intent = &self.intents[self.entries[i].intent as usize].0;
            Some((intent.clone(), slots))
        })
    }
}

/// The words of a request that may be used as a value: as tokenized for the dataset, and as
/// typed. Never one that looks like an option (safety.rs refuses those too).
fn values(text: &str) -> Vec<String> {
    let mut values: Vec<String> = Vec::new();
    let typed = text.split_whitespace().map(String::from);
    for v in tokenize(text).into_iter().chain(typed) {
        let v = v.trim_matches(['"', '\'', ',']).to_string();
        if v.chars().any(|c| c.is_alphanumeric() || "./~*".contains(c))
            && !v.starts_with('-')
            && !v.contains(char::is_control)
            && !values.contains(&v)
        {
            values.push(v);
        }
    }
    values
}

/// A GBNF string literal. JSON's escapes for `"` and `\` are the same.
fn quoted(text: &str) -> String {
    serde_json::Value::from(text).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index() -> &'static Index {
        static INDEX: std::sync::OnceLock<Index> = std::sync::OnceLock::new();
        INDEX.get_or_init(|| Index::new(""))
    }

    #[test]
    fn test_nearest_finds_the_right_intent_once() {
        let index = index();
        let shown = index.nearest("show the files in docs", 8, &[]);
        assert!(shown.len() >= 8);
        let commands: Vec<&str> = shown.iter().map(|&i| index.example(i).1).collect();
        assert!(
            commands.iter().any(|c| c.starts_with("ls -la")),
            "{commands:?}"
        );
        let mut intents: Vec<u16> = shown[..8]
            .iter()
            .map(|&i| index.entries[i].intent)
            .collect();
        intents.sort();
        intents.dedup();
        assert_eq!(intents.len(), 8, "one example per intent");
    }

    /// The router's guesses are always among the examples, each once.
    #[test]
    fn test_guesses_are_shown() {
        let index = index();
        let shown = index.nearest("show the files in docs", 8, &["memory", "list_files"]);
        let count = |c: &str| {
            shown
                .iter()
                .filter(|&&i| index.example(i).1.starts_with(c))
                .count()
        };
        assert_eq!(count("free -h"), 1);
        assert!(count("ls -la") >= 1);
    }

    #[test]
    fn test_grammar_allows_only_known_forms_and_typed_values() {
        let index = index();
        let text = "show the files in docs";
        let i = index
            .entries
            .iter()
            .position(|e| index.intents[e.intent as usize].0 == "list_files")
            .unwrap();
        let grammar = index.grammar(text, &[i]);
        assert_eq!(
            grammar,
            "root ::= \"unknown\" | \"ls\" \" -la\" (\" \" value)?\n\
             value ::= \"show\" | \"the\" | \"files\" | \"in\" | \"docs\"\n"
        );
        assert_eq!(
            index.read("ls -la docs", &[i]),
            Some((
                "list_files".into(),
                BTreeMap::from([("dir".into(), "docs".into())])
            ))
        );
        assert_eq!(index.read("rm -rf docs", &[i]), None);
    }

    #[test]
    fn test_values_cannot_break_the_grammar_or_be_options() {
        assert_eq!(values("show -delete now"), ["show", "now"]);
        assert_eq!(quoted("a\"b\\c"), r#""a\"b\\c""#);
        assert!(values("\u{7}").is_empty());
    }

    /// A learned tool is an example at once, with no training.
    #[test]
    fn test_learned_tools_are_examples() {
        let skills = "[tree]\ndraw a tree of {dir} = tree {dir}\n";
        let (tools, _) = dataset::learned::parse(skills);
        if tools.is_empty() {
            panic!("the skills file format changed: update this test");
        }
        let index = Index::new(skills);
        let shown = index.nearest("draw a tree of src", 8, &[]);
        assert!(
            shown
                .iter()
                .any(|&i| index.example(i).1.starts_with("tree"))
        );
    }
}
