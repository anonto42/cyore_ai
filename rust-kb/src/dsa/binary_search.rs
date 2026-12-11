//! title: Binary search on a sorted slice
//! ask: how do i binary search in rust
//! ask: find an element in a sorted vec quickly in rust
//! ask: binary search example rust
//! ask: how to find where to insert into a sorted vector in rust
//! dev: search a sorted array in logarithmic time with rust
//! explain: On sorted data, binary search halves the range each step: O(log n) time, O(1) space, against O(n) for a linear scan. The standard library has it: slice::binary_search returns Ok(index) when found and Err(index) with the position that keeps the slice sorted, and partition_point finds the first element failing a condition. The hand-written loop shows the idea; the half-open range [lo, hi) avoids off-by-one errors.

// --- answer ---
/// Index of `target` in the sorted `items`, or None. O(log n).
pub fn find(items: &[i32], target: i32) -> Option<usize> {
    let (mut lo, mut hi) = (0, items.len()); // search [lo, hi)
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        match items[mid].cmp(&target) {
            std::cmp::Ordering::Less => lo = mid + 1,
            std::cmp::Ordering::Greater => hi = mid,
            std::cmp::Ordering::Equal => return Some(mid),
        }
    }
    None
}

/// Insert keeping the vector sorted, using the standard library's search.
pub fn insert_sorted(items: &mut Vec<i32>, value: i32) {
    let at = items.binary_search(&value).unwrap_or_else(|i| i);
    items.insert(at, value);
}

/// How many items are below `limit`: the first index where the condition fails.
pub fn count_below(items: &[i32], limit: i32) -> usize {
    items.partition_point(|&x| x < limit)
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_insert_count() {
        let items = [1, 3, 5, 7, 9];
        assert_eq!(find(&items, 7), Some(3));
        assert_eq!(find(&items, 4), None);
        assert_eq!(find(&[], 4), None);
        let mut v = vec![1, 5, 9];
        insert_sorted(&mut v, 6);
        assert_eq!(v, [1, 5, 6, 9]);
        assert_eq!(count_below(&items, 6), 3);
    }
}
