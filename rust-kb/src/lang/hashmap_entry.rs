//! title: HashMap and the entry API
//! ask: how do i count words with a hashmap in rust
//! ask: how does the hashmap entry api work in rust
//! ask: what does or_insert do in rust
//! ask: example of and_modify or_default rust
//! ask: how do i keep a map sorted by key in rust
//! dev: update a value in a map or add it if the key is missing in rust
//! explain: HashMap stores key to value pairs with fast average lookup. The entry API looks a key up once and lets you insert or update in place: or_insert(v) and or_default() return a &mut to the value, and and_modify changes an existing one. HashMap iteration order is random and changes between runs, so never rely on it; use BTreeMap when you need keys in sorted order, or sort the pairs before printing.

// --- answer ---
use std::collections::{BTreeMap, HashMap};

/// Counts each word; `or_default` inserts 0 the first time.
pub fn word_counts(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_lowercase()).or_default() += 1;
    }
    counts
}

/// `and_modify` updates an existing value, `or_insert` adds a new one.
pub fn add_score(scores: &mut HashMap<String, u32>, name: &str, points: u32) {
    scores
        .entry(name.to_string())
        .and_modify(|s| *s += points)
        .or_insert(points);
}

/// BTreeMap iterates in key order, so output is the same on every run.
pub fn sorted_counts(text: &str) -> Vec<(String, usize)> {
    let sorted: BTreeMap<String, usize> = word_counts(text).into_iter().collect();
    sorted.into_iter().collect()
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_entry_api() {
        let counts = word_counts("the cat The dog");
        assert_eq!(counts["the"], 2);
        assert_eq!(counts.get("cow"), None);
        let mut scores = HashMap::new();
        add_score(&mut scores, "ada", 5);
        add_score(&mut scores, "ada", 3);
        assert_eq!(scores["ada"], 8);
        let sorted = sorted_counts("b a b");
        assert_eq!(sorted, [("a".to_string(), 1), ("b".to_string(), 2)]);
    }
}
