//! title: Backtracking: all subsets and all permutations
//! ask: backtracking in rust
//! ask: generate all subsets of a vec in rust
//! ask: all permutations of a list in rust
//! ask: power set in rust
//! ask: choose explore unchoose recursion in rust
//! dev: rust code listing every possible ordering of some items
//! dev: every combination of picking or skipping each element, rust
//! explain: Backtracking builds candidates step by step: choose an option, explore the rest recursively, then unchoose it so the next option starts from the same state. Subsets: O(n·2^n) time; permutations: O(n·n!) time; the recursion is n deep and the output dominates the space. Use it to enumerate or search small spaces, pruning branches that cannot succeed. Pitfall: forgetting to unchoose leaks one branch's state into the next.

// --- answer ---
/// Every subset of `items` (2^n of them).
pub fn subsets<T: Clone>(items: &[T]) -> Vec<Vec<T>> {
    fn explore<T: Clone>(items: &[T], cur: &mut Vec<T>, out: &mut Vec<Vec<T>>) {
        out.push(cur.clone()); // each partial choice is a subset
        for (i, item) in items.iter().enumerate() {
            cur.push(item.clone()); // choose
            explore(&items[i + 1..], cur, out); // explore later items only
            cur.pop(); // unchoose
        }
    }
    let mut out = Vec::new();
    explore(items, &mut Vec::new(), &mut out);
    out
}

/// Every ordering of `items` (n! of them).
pub fn permutations<T: Clone>(items: &[T]) -> Vec<Vec<T>> {
    // items[..k] are fixed; try each other item at position k.
    fn explore<T: Clone>(items: &mut [T], k: usize, out: &mut Vec<Vec<T>>) {
        if k == items.len() {
            out.push(items.to_vec());
            return;
        }
        for i in k..items.len() {
            items.swap(k, i); // choose items[i] for position k
            explore(items, k + 1, out); // explore
            items.swap(k, i); // unchoose: put it back
        }
    }
    let mut out = Vec::new();
    explore(&mut items.to_vec(), 0, &mut out);
    out
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_subsets() {
        let all = subsets(&[1, 2, 3]);
        assert_eq!(all.len(), 8);
        assert_eq!(all[0], Vec::<i32>::new());
        assert!(all.contains(&vec![1, 3]));
        assert!(all.contains(&vec![1, 2, 3]));
        assert_eq!(subsets::<i32>(&[]), [Vec::<i32>::new()]);
        assert_eq!(subsets(&['a']), [vec![], vec!['a']]);
    }

    #[test]
    fn test_permutations() {
        let mut all = permutations(&[1, 2, 3]);
        assert_eq!(all.len(), 6);
        all.sort();
        all.dedup();
        assert_eq!(all.len(), 6); // all distinct
        assert_eq!(all[0], [1, 2, 3]);
        assert_eq!(all[5], [3, 2, 1]);
        assert_eq!(permutations::<i32>(&[]), [Vec::<i32>::new()]);
        assert_eq!(permutations(&["x"]), [vec!["x"]]);
        assert_eq!(permutations(&[1, 2, 3, 4, 5]).len(), 120);
    }
}
