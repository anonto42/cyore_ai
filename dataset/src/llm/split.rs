// A seeded train/validation split that never leaks (add-llm-data, design.md section 5).
//
// Splitting line by line can put "show my files" in train and "Show my files" in validation, and
// the validation score then measures memory, not skill. So lines are grouped by their normalised
// first prompt, and whole groups go to one side: validation gets whole groups, picked in a
// shuffled order, until it holds its share of the lines.

use std::collections::HashMap;

use serde_json::Value;

use crate::llm::format::{self, Format};
use crate::llm::normalise_prompt;
use crate::random::Rng;

/// The key a line is grouped by: its normalised first prompt, or the line itself when it cannot
/// be read (so a broken line is still kept, alone in its group).
pub fn prompt_key(line: &str, format: Option<Format>) -> String {
    let read = serde_json::from_str::<Value>(line).ok().and_then(|v| {
        let f = format.or_else(|| Format::detect(&v))?;
        format::read(&v, f).ok()
    });
    match read {
        Some(record) => normalise_prompt(record.first_prompt()),
        None => line.trim().to_string(),
    }
}

/// Split the non-empty `lines` into (train, validation). `share` is validation's part of the
/// lines (0..1). Each side keeps the lines in their original order. Deterministic for a seed.
pub fn split(
    lines: &[&str],
    format: Option<Format>,
    share: f64,
    seed: u64,
) -> (Vec<String>, Vec<String>) {
    let lines: Vec<&str> = lines
        .iter()
        .copied()
        .filter(|l| !l.trim().is_empty())
        .collect();
    // Group line indices by prompt, groups in first-seen order (a HashMap's order is not fixed,
    // so it only maps a key to its group number).
    let mut group_of: HashMap<String, usize> = HashMap::new();
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let key = prompt_key(line, format);
        let g = *group_of.entry(key).or_insert_with(|| {
            groups.push(Vec::new());
            groups.len() - 1
        });
        groups[g].push(i);
    }

    let mut order: Vec<usize> = (0..groups.len()).collect();
    Rng::new(seed).shuffle(&mut order);

    // At least one validation line when there is anything to split, and never every line.
    let target = ((lines.len() as f64) * share.clamp(0.0, 1.0)).round() as usize;
    let target = if share > 0.0 && groups.len() > 1 {
        target.max(1)
    } else {
        target
    };
    let mut in_validation = vec![false; lines.len()];
    let mut taken = 0;
    for &g in &order {
        if taken >= target {
            break;
        }
        // Keep at least one group for training.
        if taken + groups[g].len() >= lines.len() {
            continue;
        }
        for &i in &groups[g] {
            in_validation[i] = true;
        }
        taken += groups[g].len();
    }

    let (mut train, mut validation) = (Vec::new(), Vec::new());
    for (i, line) in lines.iter().enumerate() {
        let side = if in_validation[i] {
            &mut validation
        } else {
            &mut train
        };
        side.push(line.trim().to_string());
    }
    (train, validation)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(prompt: &str, answer: &str) -> String {
        serde_json::json!({"prompt": prompt, "completion": answer}).to_string()
    }

    fn data() -> Vec<String> {
        (0..100)
            .map(|i| line(&format!("question {}", i % 40), &format!("answer {i}")))
            .collect()
    }

    #[test]
    fn test_split_is_seeded_and_complete() {
        let owned = data();
        let lines: Vec<&str> = owned.iter().map(String::as_str).collect();
        let a = split(&lines, None, 0.2, 7);
        let b = split(&lines, None, 0.2, 7);
        assert_eq!(a, b);
        assert_eq!(a.0.len() + a.1.len(), 100);
        // Whole groups (2–3 lines each) can overshoot the target by a little, never by a lot.
        assert!((20..=23).contains(&a.1.len()), "{}", a.1.len());
        assert_ne!(a, split(&lines, None, 0.2, 8));
    }

    #[test]
    fn test_no_prompt_on_both_sides() {
        let owned = data();
        let lines: Vec<&str> = owned.iter().map(String::as_str).collect();
        let (train, validation) = split(&lines, None, 0.3, 1);
        let keys =
            |side: &[String]| -> Vec<String> { side.iter().map(|l| prompt_key(l, None)).collect() };
        let train_keys = keys(&train);
        for k in keys(&validation) {
            assert!(!train_keys.contains(&k), "{k} on both sides");
        }
    }

    #[test]
    fn test_small_inputs() {
        let a = line("a", "1");
        let b = line("b", "2");
        // One group cannot be split: it all stays in train.
        assert_eq!(split(&[&a, &a], None, 0.5, 1).1.len(), 0);
        // Two groups: one each, even with a tiny share.
        let (train, validation) = split(&[&a, &b], None, 0.01, 1);
        assert_eq!((train.len(), validation.len()), (1, 1));
        // Share 0: nothing in validation.
        assert!(split(&[&a, &b], None, 0.0, 1).1.is_empty());
    }

    #[test]
    fn test_broken_lines_are_kept() {
        let a = line("a", "1");
        let (train, validation) = split(&[&a, "{broken", "", "  "], None, 0.0, 1);
        assert_eq!(train, [a.as_str(), "{broken"]);
        assert!(validation.is_empty());
    }
}
