//! title: Counting with HashMap, the most common item, and HashSet for dedup
//! ask: count occurrences of each element in rust
//! ask: word frequency count with a hashmap in rust
//! ask: find the most common element in a vec rust
//! ask: remove duplicates from a vec but keep the order in rust
//! ask: how to use hashset for membership in rust
//! dev: how many times does every word show up in a text, rust code
//! explain: A HashMap from item to count, updated with entry(x).or_insert(0), counts everything in one pass: O(n) expected time, O(d) space for d distinct items. A HashSet answers "seen before?" in O(1) expected time; its insert returns false for a repeat, which makes order-keeping dedup one filter. Use these instead of nested loops (O(n^2)). Pitfall: HashMap iteration order is random, so break ties explicitly, or collect into a BTreeMap for sorted output.

// --- answer ---
use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

/// How many times each item occurs. Borrows the items instead of cloning them.
pub fn counts<T: Hash + Eq>(items: &[T]) -> HashMap<&T, usize> {
    let mut counts = HashMap::new();
    for x in items {
        *counts.entry(x).or_insert(0) += 1; // one lookup per item
    }
    counts
}

/// The most common item (the earliest one on a tie), or None if `items` is empty.
pub fn most_common<T: Hash + Eq>(items: &[T]) -> Option<&T> {
    let counts = counts(items);
    // Scan in input order for a deterministic tie-break; every item is a key in `counts`.
    items.iter().min_by_key(|x| Reverse(counts[x]))
}

/// The items in first-seen order with repeats removed.
pub fn unique_in_order<T: Hash + Eq + Clone>(items: &[T]) -> Vec<T> {
    let mut seen = HashSet::new();
    // insert returns false when the value was already in the set.
    items.iter().filter(|x| seen.insert(*x)).cloned().collect()
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_word_counts() {
        let words: Vec<&str> = "the cat saw the dog and the cat"
            .split_whitespace()
            .collect();
        let c = counts(&words);
        assert_eq!(c[&"the"], 3);
        assert_eq!(c[&"cat"], 2);
        assert_eq!(c.get(&"cow"), None);
        assert_eq!(c.len(), 5);
        assert!(counts::<i32>(&[]).is_empty());
    }

    #[test]
    fn test_most_common() {
        assert_eq!(most_common(&[3, 1, 3, 2, 1, 3]), Some(&3));
        assert_eq!(most_common(&["b", "a", "a", "b"]), Some(&"b")); // tie: first seen
        assert_eq!(most_common(&[7]), Some(&7));
        assert_eq!(most_common::<i32>(&[]), None);
    }

    #[test]
    fn test_unique_in_order() {
        assert_eq!(unique_in_order(&[3, 1, 3, 2, 1]), [3, 1, 2]);
        assert_eq!(unique_in_order::<u8>(&[]), Vec::<u8>::new());
        let names = ["ann".to_string(), "bo".to_string(), "ann".to_string()];
        assert_eq!(unique_in_order(&names), ["ann", "bo"]);
    }
}
