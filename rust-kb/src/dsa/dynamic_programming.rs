//! title: Dynamic programming: longest common subsequence and 0/1 knapsack
//! ask: dynamic programming example in rust
//! ask: longest common subsequence in rust
//! ask: 0/1 knapsack problem in rust
//! ask: how to build a dp table in rust
//! ask: knapsack with a one dimensional array rust
//! dev: rust code for the best value of items that fit in a bag when each item can be taken once
//! dev: length of the longest sequence two strings share in order, rust
//! explain: DP solves each subproblem once and stores it. LCS: t[i][j] = t[i-1][j-1] + 1 if a[i-1] == b[j-1], else max(t[i-1][j], t[i][j-1]); O(n·m) time and space. Knapsack: best[c] = max(best[c], best[c - w] + v) over each item, a rolling 1-D row: O(n·W) time, O(W) space for capacity W. Use DP when subproblems overlap. Pitfall: loop capacity downwards; upwards reuses an item (the unbounded knapsack).

// --- answer ---
/// Length of the longest common subsequence of `a` and `b`, in chars.
pub fn lcs_len(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    // t[i][j] = LCS of a[..i] and b[..j]; row/column 0 = empty prefix.
    let mut t = vec![vec![0; b.len() + 1]; a.len() + 1];
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            t[i][j] = if a[i - 1] == b[j - 1] {
                t[i - 1][j - 1] + 1 // same last char: extend
            } else {
                t[i - 1][j].max(t[i][j - 1]) // drop one side's last char
            };
        }
    }
    t[a.len()][b.len()]
}

/// Best total value of `items` (weight, value) within `capacity`, each used once.
pub fn knapsack(items: &[(usize, u64)], capacity: usize) -> u64 {
    // best[c] = best value with weight <= c from the items so far.
    let mut best = vec![0; capacity + 1];
    for &(weight, value) in items {
        // Downwards, so best[c - weight] does not include this item yet.
        for c in (weight..=capacity).rev() {
            best[c] = best[c].max(best[c - weight] + value);
        }
    }
    best[capacity]
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lcs() {
        assert_eq!(lcs_len("ABCBDAB", "BDCABA"), 4); // e.g. "BCBA"
        assert_eq!(lcs_len("abc", "abc"), 3);
        assert_eq!(lcs_len("abc", "xyz"), 0);
        assert_eq!(lcs_len("", "abc"), 0);
        assert_eq!(lcs_len("a", "a"), 1);
        assert_eq!(lcs_len("héllo", "hallo"), 4);
    }

    #[test]
    fn test_knapsack() {
        let items = [(1, 1), (3, 4), (4, 5), (5, 7)];
        assert_eq!(knapsack(&items, 7), 9); // weights 3 + 4
        assert_eq!(knapsack(&items, 0), 0);
        assert_eq!(knapsack(&[], 10), 0);
        assert_eq!(knapsack(&[(5, 10)], 4), 0); // too heavy
        assert_eq!(knapsack(&[(2, 3)], 10), 3); // used once, not five times
    }
}
