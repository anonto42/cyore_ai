// Typo correction before the model reads a request (add-typo-correction).
//
// The models only know the words of their training sentences. A misspelled word ("comands") is
// unknown to them, so they guess from the rest of the sentence ("how many … i have" → `nproc`).
// Here each unknown word is replaced by the known word it is one edit away from (a letter added,
// dropped, changed, or two neighbours swapped), if there is exactly one such word.
//
// Careful about names: file and folder names are not in the vocabulary (the model learns them by
// shape), so they look like "unknown words" too. So only plain lowercase words of five letters
// or more are corrected (`Cargo.toml`, `~/src`, `Projects`, `logs` are left alone), and when the
// model puts a corrected word into a slot, the agent puts back what the user typed (`restore`).

/// One correction: what was typed, and the word the model read instead.
#[derive(Debug, Clone, PartialEq)]
pub struct Fix {
    pub typed: String,
    pub read_as: String,
}

/// Shortest word that is corrected: shorter words are too often a real word or name the model
/// simply never saw ("movie" is not a typo of "move", "logs" not of "log").
const MIN_LEN: usize = 6;

/// Short everyday words people often mistype. Words this short are not corrected by distance
/// ("movie" is not a typo of "move"), but these exact slips are always typos: "wich os i'm using"
/// was answered "I can't do that" (fix-tablet-findings). Used only when the slip is not a word
/// the model knows and the correction is.
const COMMON_SLIPS: &[(&str, &str)] = &[
    ("wich", "which"),
    ("whcih", "which"),
    ("whihc", "which"),
    ("wihch", "which"),
    ("waht", "what"),
    ("whta", "what"),
    ("hwat", "what"),
    ("hwo", "how"),
    ("teh", "the"),
    ("taht", "that"),
    ("thsi", "this"),
    ("tihs", "this"),
    ("wher", "where"),
    ("whree", "where"),
    ("shwo", "show"),
    ("lsit", "list"),
    ("fiel", "file"),
    ("fiels", "files"),
];

/// Correct `text` against `known` (the model's lowercase, sorted vocabulary). Returns the text
/// the model should read and the corrections made (empty if none).
pub fn correct(text: &str, known: &[String]) -> (String, Vec<Fix>) {
    let mut fixes = Vec::new();
    let words: Vec<String> = text
        .split_whitespace()
        .map(|token| {
            // Keep sentence punctuation outside the word: "comands?" → "commands?".
            let word = token.trim_end_matches(['?', '!', '.', ',']);
            let tail = &token[word.len()..];
            let is_known = |w: &str| known.binary_search_by(|k| k.as_str().cmp(w)).is_ok();
            if is_known(word) {
                return token.to_string();
            }
            let slip = COMMON_SLIPS
                .iter()
                .find(|(typed, fixed)| *typed == word && is_known(fixed))
                .map(|(_, fixed)| *fixed);
            let plain = word.len() >= MIN_LEN && word.bytes().all(|b| b.is_ascii_lowercase());
            if slip.is_none() && !plain {
                return token.to_string();
            }
            match slip.or_else(|| unique_neighbour(word, known)) {
                Some(fixed) => {
                    fixes.push(Fix {
                        typed: word.to_string(),
                        read_as: fixed.to_string(),
                    });
                    format!("{fixed}{tail}")
                }
                None => token.to_string(),
            }
        })
        .collect();
    (words.join(" "), fixes)
}

/// The one known word that is a single edit away from `word`; `None` if there are none or
/// several (then guessing could be wrong).
fn unique_neighbour<'k>(word: &str, known: &'k [String]) -> Option<&'k str> {
    // A plural or singular of a known word is a real word, not a typo, and often a name:
    // "make a folder called projects" must not become "project" (the copy guide in the model
    // then no longer sees "projects" as a name, and the command got a cut-off "pro").
    let plural_of_known = |w: &str| known.binary_search_by(|k| k.as_str().cmp(w)).is_ok();
    if word.strip_suffix('s').is_some_and(plural_of_known) || plural_of_known(&format!("{word}s")) {
        return None;
    }
    // Typos almost never change the first letter, and requiring it keeps real words apart
    // ("ending" is not "pending").
    let first = word.chars().next()?;
    let mut found = known
        .iter()
        .filter(|k| k.starts_with(first) && k.len().abs_diff(word.len()) <= 1 && one_edit(word, k));
    let first = found.next()?;
    match found.next() {
        None => Some(first.as_str()),
        Some(_) => None,
    }
}

/// Are `a` and `b` exactly one edit apart: one letter inserted, deleted or replaced, or two
/// neighbouring letters swapped (the most common typing slip)?
pub fn one_edit(a: &str, b: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if a == b {
        return false;
    }
    // Skip the common start and end; what is left must be one small difference.
    let start = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let end = a[start..]
        .iter()
        .rev()
        .zip(b[start..].iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    let (da, db) = (&a[start..a.len() - end], &b[start..b.len() - end]);
    match (da.len(), db.len()) {
        (1, 1) | (0, 1) | (1, 0) => true,
        (2, 2) => da[0] == db[1] && da[1] == db[0], // swapped neighbours
        _ => false,
    }
}

/// Put back what the user typed where the model used a corrected word as a value: in the slots
/// and in the command. Words of the command template itself are never corrected words, because
/// only unknown words were corrected and the template words are known.
pub fn restore(
    command: &str,
    slots: &mut std::collections::BTreeMap<String, String>,
    fixes: &[Fix],
) -> String {
    let mut restored = Vec::new();
    for value in slots.values_mut() {
        if let Some(fix) = fixes.iter().find(|f| f.read_as == *value) {
            *value = fix.typed.clone();
            restored.push(fix);
        }
    }
    command
        .split_whitespace()
        .map(|word| match restored.iter().find(|f| f.read_as == word) {
            Some(fix) => fix.typed.clone(),
            None => word.to_string(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn vocab(words: &[&str]) -> Vec<String> {
        let mut v: Vec<String> = words.iter().map(|w| w.to_string()).collect();
        v.sort();
        v
    }

    #[test]
    fn test_one_edit() {
        assert!(one_edit("comands", "commands")); // dropped letter
        assert!(one_edit("commandss", "commands")); // extra letter
        assert!(one_edit("commends", "commands")); // changed letter
        assert!(one_edit("comamnds", "commands")); // swapped neighbours
        assert!(!one_edit("commands", "commands"));
        assert!(!one_edit("cmnds", "commands"));
        assert!(!one_edit("abcd", "badc"));
    }

    #[test]
    fn test_correct() {
        let known = vocab(&[
            "how", "many", "commands", "have", "files", "show", "disk", "space",
        ]);
        let (text, fixes) = correct("how many comands i have?", &known);
        assert_eq!(text, "how many commands i have?");
        assert_eq!(
            fixes,
            [Fix {
                typed: "comands".into(),
                read_as: "commands".into()
            }]
        );
        // Names are left alone: capitals, dots, slashes, digits, short words, known words.
        for text in [
            "show Commnds",
            "show comands.txt",
            "show ~/comands",
            "show c0mmands",
            "show fils",
            "show files",
        ] {
            assert_eq!(correct(text, &known).1, [], "{text}");
        }
        // Two equally close words: no guess.
        let known = vocab(&["folders", "fodders"]);
        assert_eq!(correct("foldders", &known).1, []);
        // A different first letter is not a typo ("ending" is not "pending"); short words stay.
        let known = vocab(&["pending", "move"]);
        assert_eq!(correct("ending movie", &known).1, []);
    }

    /// Measurement on the development set (not a check): how many sentences correction changes,
    /// and the GPT's intent accuracy with and without it. Run with
    /// `cargo test -p agent --release typo_dev -- --ignored --nocapture` after `make release`.
    #[test]
    #[ignore]
    fn typo_dev_measurement() {
        use crate::tools::Interpreter;
        let dev =
            std::fs::read_to_string("../data/commands/dev.jsonl").expect("make commands-data");
        let rows: Vec<(String, String)> = dev
            .lines()
            .map(|l| {
                let v: serde_json::Value = serde_json::from_str(l).unwrap();
                (
                    v["text"].as_str().unwrap().to_string(),
                    v["intent"].as_str().unwrap().to_string(),
                )
            })
            .collect();
        let mut brains: Vec<(&str, Box<dyn Interpreter>)> = vec![(
            "gpt",
            crate::tools::load_embedded_gpt(0.7).expect("built-in GPT"),
        )];
        if let Ok(router) = crate::tools::load_embedded_router(0.7) {
            brains.push(("router", router));
        }
        for (name, brain) in &brains {
            let (mut plain, mut fixed, mut changed) = (0, 0, 0);
            for (text, intent) in &rows {
                let (corrected, fixes) = correct(text, brain.known_words());
                if !fixes.is_empty() {
                    changed += 1;
                    println!("  {name}: {text:?} → {corrected:?}");
                }
                plain += usize::from(brain.interpret(text).intent == *intent);
                fixed += usize::from(brain.interpret(&corrected).intent == *intent);
            }
            println!(
                "{name}: {changed} of {} dev sentences changed; intent {:.1}% → {:.1}%",
                rows.len(),
                100.0 * plain as f64 / rows.len() as f64,
                100.0 * fixed as f64 / rows.len() as f64
            );
        }
    }

    #[test]
    fn test_common_slips_in_short_words() {
        let known = vocab(&["which", "os", "am", "i", "using", "what", "wich"]);
        let (text, fixes) = correct("wich os i'm using", &vocab(&["which", "os", "using"]));
        assert_eq!(text, "which os i'm using");
        assert_eq!(fixes.len(), 1);
        // A slip the model knows as a word is left alone, and so is one whose correction the
        // model does not know ("teh" → "the" is not in this vocabulary).
        assert_eq!(correct("wich os", &known).0, "wich os");
        assert_eq!(correct("show teh files", &known).0, "show teh files");
    }

    #[test]
    fn test_plurals_are_not_typos() {
        let known = vocab(&["project", "commands", "folder"]);
        // "projects" is "project" + s, "command" is "commands" - s: both real words.
        assert_eq!(correct("make projects", &known).1, []);
        assert_eq!(correct("list command", &known).1, []);
        // A real typo is still corrected.
        let (text, fixes) = correct("show comands", &known);
        assert_eq!(text, "show commands");
        assert_eq!(fixes.len(), 1);
    }

    #[test]
    fn test_restore_puts_back_typed_values() {
        // The model read "projcts" as "project" and used it as the folder: put "projcts" back.
        let fixes = [Fix {
            typed: "projcts".into(),
            read_as: "project".into(),
        }];
        let mut slots = BTreeMap::from([("dir".to_string(), "project".to_string())]);
        let command = restore("ls -la project", &mut slots, &fixes);
        assert_eq!(command, "ls -la projcts");
        assert_eq!(slots["dir"], "projcts");
        // A corrected word that is not a value stays corrected (nothing to restore).
        let mut none = BTreeMap::new();
        assert_eq!(restore("nproc", &mut none, &fixes), "nproc");
    }
}
