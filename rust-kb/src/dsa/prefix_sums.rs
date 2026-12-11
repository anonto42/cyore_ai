//! title: Prefix sums for O(1) range sum queries
//! ask: prefix sum array in rust
//! ask: how to answer range sum queries quickly in rust
//! ask: sum of a subarray in constant time rust
//! ask: cumulative sum of a vec in rust
//! dev: rust code to get the total of items between two indices many times fast
//! explain: Store prefix[i] = sum of the first i items (n + 1 entries, prefix[0] = 0); then the sum of items[l..r] is prefix[r] - prefix[l]. Building takes O(n) time and O(n) space, and each query is O(1) instead of O(n). Use it when the data does not change but is queried many times (for updates, use a Fenwick tree). Pitfall: off-by-one errors; the extra leading 0 and half-open ranges avoid them. Use a wide type such as i64 so totals do not overflow.

// --- answer ---
use std::ops::Range;

/// Answers "sum of items[l..r]" in O(1) after O(n) setup.
pub struct PrefixSums {
    // prefix[i] = sum of the first i items, so prefix[0] = 0.
    prefix: Vec<i64>,
}

impl PrefixSums {
    pub fn new(items: &[i64]) -> Self {
        let mut prefix = Vec::with_capacity(items.len() + 1);
        let mut total = 0;
        prefix.push(total);
        for &x in items {
            total += x;
            prefix.push(total);
        }
        Self { prefix }
    }

    /// Sum of items[range]; None if the range is reversed or out of bounds.
    pub fn sum(&self, range: Range<usize>) -> Option<i64> {
        if range.start > range.end {
            return None;
        }
        // Everything before `end`, minus everything before `start`.
        Some(self.prefix.get(range.end)? - self.prefix.get(range.start)?)
    }
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_range_sums() {
        let items = [3, -1, 4, 1, 5, 9];
        let sums = PrefixSums::new(&items);
        assert_eq!(sums.sum(0..6), Some(21));
        assert_eq!(sums.sum(1..4), Some(4));
        assert_eq!(sums.sum(2..3), Some(4));
        assert_eq!(sums.sum(3..3), Some(0)); // empty range
        assert_eq!(sums.sum(0..7), None); // past the end
        #[allow(clippy::reversed_empty_ranges)]
        let reversed = 4..2;
        assert_eq!(sums.sum(reversed), None);
        // Agrees with a direct sum for every range.
        for l in 0..=items.len() {
            for r in l..=items.len() {
                assert_eq!(sums.sum(l..r), Some(items[l..r].iter().sum()));
            }
        }
    }

    #[test]
    fn test_empty() {
        let sums = PrefixSums::new(&[]);
        assert_eq!(sums.sum(0..0), Some(0));
        assert_eq!(sums.sum(0..1), None);
    }
}
