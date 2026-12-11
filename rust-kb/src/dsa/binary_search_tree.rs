//! title: A binary search tree with Option<Box<Node>>: insert, contains, in-order walk
//! ask: how do i implement a binary search tree in rust
//! ask: bst insert and search in rust
//! ask: in order traversal of a binary tree in rust
//! ask: binary tree with option box nodes rust
//! dev: rust code for a sorted tree where smaller keys go left and larger go right
//! explain: Each node keeps smaller values in its left subtree and larger in its right, so insert and contains follow one path: O(h) time for height h, which is O(log n) on random input but O(n) when values arrive sorted (the tree becomes a list). An in-order walk (left, node, right) visits values in sorted order in O(n). Pitfall: this tree never rebalances; in real code use std's BTreeMap or BTreeSet, which stay O(log n).

// --- answer ---
/// An empty tree is None; in a node, smaller values live left and larger right.
pub type Tree = Option<Box<Node>>;

pub struct Node {
    value: i32,
    left: Tree,
    right: Tree,
}

/// Adds `value`; false if it was already there. O(height).
pub fn insert(tree: &mut Tree, value: i32) -> bool {
    // Walk down to the empty slot where the value belongs.
    let mut slot = tree;
    while let Some(node) = slot {
        if value == node.value {
            return false;
        }
        slot = if value < node.value {
            &mut node.left
        } else {
            &mut node.right
        };
    }
    *slot = Some(Box::new(Node {
        value,
        left: None,
        right: None,
    }));
    true
}

/// O(height): one comparison per level.
pub fn contains(tree: &Tree, value: i32) -> bool {
    let mut cur = tree;
    while let Some(node) = cur {
        if value == node.value {
            return true;
        }
        cur = if value < node.value {
            &node.left
        } else {
            &node.right
        };
    }
    false
}

/// Appends the values in sorted order: left subtree, node, right subtree. O(n).
pub fn in_order(tree: &Tree, out: &mut Vec<i32>) {
    if let Some(node) = tree {
        in_order(&node.left, out);
        out.push(node.value);
        in_order(&node.right, out);
    }
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(tree: &Tree) -> Vec<i32> {
        let mut out = Vec::new();
        in_order(tree, &mut out);
        out
    }

    #[test]
    fn test_insert_contains_in_order() {
        let mut tree: Tree = None;
        assert!(!contains(&tree, 5));
        assert!(sorted(&tree).is_empty());
        for x in [50, 30, 70, 20, 40, 60, 80] {
            assert!(insert(&mut tree, x));
        }
        assert!(!insert(&mut tree, 40)); // duplicate
        assert!(contains(&tree, 60));
        assert!(contains(&tree, 20));
        assert!(!contains(&tree, 65));
        assert_eq!(sorted(&tree), [20, 30, 40, 50, 60, 70, 80]);
    }

    #[test]
    fn test_single_and_sorted_input() {
        let mut tree = None;
        insert(&mut tree, -7);
        assert_eq!(sorted(&tree), [-7]);
        let mut chain = None;
        for x in 0..100 {
            insert(&mut chain, x); // sorted input: a degenerate, list-like tree
        }
        assert!(contains(&chain, 99));
        assert!(!contains(&chain, 100));
        assert_eq!(sorted(&chain), (0..100).collect::<Vec<_>>());
    }
}
