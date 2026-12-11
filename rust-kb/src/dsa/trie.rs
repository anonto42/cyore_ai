//! title: A trie (prefix tree) for word lookup and prefix search
//! ask: how do i implement a trie in rust
//! ask: prefix tree in rust
//! ask: how to search words by prefix in rust
//! ask: check if any word starts with a prefix in rust
//! dev: rust structure for a dictionary that can tell if any stored word begins with some letters
//! explain: A trie stores words as paths from the root, one character per edge, so words sharing a prefix share nodes. insert, contains and starts_with cost O(L) for a string of length L, however many words are stored; space is O(total characters). Use it for autocomplete and prefix matching (list completions by walking the subtree under the prefix). Pitfall: mark where words end; "car" being a prefix of "cart" does not make "car" a word.

// --- answer ---
use std::collections::HashMap;

#[derive(Default)]
struct Node {
    children: HashMap<char, Node>,
    is_word: bool, // a word ends here, not just passes through
}

/// A prefix tree: words that share a prefix share its path.
#[derive(Default)]
pub struct Trie {
    root: Node,
}

impl Trie {
    /// O(word length), whatever the number of words.
    pub fn insert(&mut self, word: &str) {
        let mut node = &mut self.root;
        for c in word.chars() {
            node = node.children.entry(c).or_default();
        }
        node.is_word = true;
    }

    /// The node where `prefix`'s path ends, if that path exists.
    fn walk(&self, prefix: &str) -> Option<&Node> {
        let mut node = &self.root;
        for c in prefix.chars() {
            node = node.children.get(&c)?;
        }
        Some(node)
    }

    pub fn contains(&self, word: &str) -> bool {
        self.walk(word).is_some_and(|n| n.is_word)
    }

    /// Does any inserted word begin with `prefix`?
    pub fn starts_with(&self, prefix: &str) -> bool {
        self.walk(prefix).is_some()
    }
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_insert_contains() {
        let mut trie = Trie::default();
        assert!(!trie.contains(""));
        for w in ["cart", "car", "care", "dog", "日本"] {
            trie.insert(w);
        }
        assert!(trie.contains("car"));
        assert!(trie.contains("cart"));
        assert!(trie.contains("日本"));
        assert!(!trie.contains("ca")); // a prefix, not a word
        assert!(!trie.contains("cars"));
    }

    #[test]
    fn test_starts_with() {
        let mut trie = Trie::default();
        assert!(trie.starts_with("")); // the empty path always exists
        assert!(!trie.starts_with("a"));
        for w in ["cart", "car", "dog"] {
            trie.insert(w);
        }
        assert!(trie.starts_with("ca"));
        assert!(trie.starts_with("cart"));
        assert!(trie.starts_with("d"));
        assert!(!trie.starts_with("carts"));
        assert!(!trie.starts_with("x"));
    }
}
