//! title: Two pointers: a pair with a target sum, and removing duplicates in place
//! ask: two pointers technique in rust
//! ask: find two numbers in a sorted array that add up to a target in rust
//! ask: two sum on a sorted vec rust
//! ask: remove duplicates from a sorted vector in place in rust
//! dev: which pair of elements of an ordered list sums to k, rust code
//! dev: compact a sorted array so every value appears once without extra memory in rust
//! explain: Two indices walk a sorted slice instead of trying every pair: O(n) time and O(1) space, against O(n^2) for nested loops. For a target sum, start at both ends: a sum too small moves the left index up, too big moves the right one down. For duplicates, a read index scans while a write index marks the end of the unique prefix (Vec::dedup does this for you). Pitfall: both tricks need sorted input; sort first (O(n log n)) or use a HashSet.

// --- answer ---
use std::cmp::Ordering;

/// Indices i < j of two values in the sorted `items` that sum to `target`.
pub fn pair_with_sum(items: &[i32], target: i64) -> Option<(usize, usize)> {
    let (mut lo, mut hi) = (0, items.len().checked_sub(1)?);
    while lo < hi {
        // In i64, the sum of two i32 values cannot overflow.
        let sum = i64::from(items[lo]) + i64::from(items[hi]);
        match sum.cmp(&target) {
            Ordering::Equal => return Some((lo, hi)),
            Ordering::Less => lo += 1, // need more: drop the smallest value
            Ordering::Greater => hi -= 1, // need less: drop the largest value
        }
    }
    None
}

/// Removes repeats from the sorted `items` in place; returns the new length.
pub fn dedup_sorted(items: &mut Vec<i32>) -> usize {
    // Invariant: items[..write] holds each value seen so far exactly once.
    let mut write = 0;
    for read in 0..items.len() {
        if write == 0 || items[read] != items[write - 1] {
            items[write] = items[read];
            write += 1;
        }
    }
    items.truncate(write);
    write
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pair_with_sum() {
        let items = [1, 2, 4, 7, 11, 15];
        assert_eq!(pair_with_sum(&items, 15), Some((2, 4)));
        assert_eq!(pair_with_sum(&items, 3), Some((0, 1)));
        assert_eq!(pair_with_sum(&items, 100), None);
        assert_eq!(pair_with_sum(&[], 0), None);
        assert_eq!(pair_with_sum(&[5], 10), None); // one item cannot pair with itself
        assert_eq!(pair_with_sum(&[-3, 3], 0), Some((0, 1)));
        let big = [i32::MAX, i32::MAX];
        assert_eq!(pair_with_sum(&big, 2 * i64::from(i32::MAX)), Some((0, 1)));
    }

    #[test]
    fn test_dedup_sorted() {
        let mut v = vec![1, 1, 2, 3, 3, 3, 9];
        assert_eq!(dedup_sorted(&mut v), 4);
        assert_eq!(v, [1, 2, 3, 9]);
        let mut empty = Vec::new();
        assert_eq!(dedup_sorted(&mut empty), 0);
        let mut same = vec![7, 7, 7];
        assert_eq!(dedup_sorted(&mut same), 1);
        assert_eq!(same, [7]);
        let mut std_way = vec![1, 1, 2];
        std_way.dedup();
        assert_eq!(std_way, [1, 2]);
    }
}
