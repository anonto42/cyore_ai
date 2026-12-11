//! title: BinaryHeap, a min-heap with Reverse, and the top k largest items
//! ask: how do i use binaryheap in rust
//! ask: min heap in rust
//! ask: find the k largest elements in rust
//! ask: priority queue example rust
//! ask: top k elements of a vec in rust efficiently
//! dev: rust code to keep only the biggest few numbers from a long list
//! explain: std's BinaryHeap is a max-heap: push and pop cost O(log n), peek O(1), and collecting n items heapifies in O(n). Wrap items in std::cmp::Reverse to get a min-heap. For the k largest, keep a min-heap of at most k items and evict its smallest whenever it grows past k: O(n log k) time and O(k) space, better than sorting everything (O(n log n)) when k is small. Pitfall: f64 is not Ord, so it cannot go in a heap directly.

// --- answer ---
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Max-heap basics: pop always returns the largest remaining item.
pub fn largest_first(items: &[i32]) -> Vec<i32> {
    let mut heap: BinaryHeap<i32> = items.iter().copied().collect(); // O(n) heapify
    let mut out = Vec::with_capacity(heap.len());
    while let Some(x) = heap.pop() {
        out.push(x);
    }
    out
}

/// The k largest items, largest first. O(n log k) time, O(k) space.
pub fn top_k(items: &[i32], k: usize) -> Vec<i32> {
    // A min-heap of the best k so far: its top is the weakest, the one to evict.
    let mut heap = BinaryHeap::new();
    for &x in items {
        heap.push(Reverse(x));
        if heap.len() > k {
            heap.pop(); // drop the smallest, keep k
        }
    }
    // Ascending under Reverse means descending by value.
    heap.into_sorted_vec()
        .into_iter()
        .map(|Reverse(x)| x)
        .collect()
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_largest_first() {
        assert_eq!(largest_first(&[3, 9, 1, 9, 4]), [9, 9, 4, 3, 1]);
        assert_eq!(largest_first(&[]), Vec::<i32>::new());
    }

    #[test]
    fn test_top_k() {
        let items = [5, 1, 9, 3, 7, 9, 2];
        assert_eq!(top_k(&items, 3), [9, 9, 7]);
        assert_eq!(top_k(&items, 1), [9]);
        assert_eq!(top_k(&items, 0), Vec::<i32>::new());
        assert_eq!(top_k(&items, 100), [9, 9, 7, 5, 3, 2, 1]); // k > n: everything
        assert_eq!(top_k(&[], 2), Vec::<i32>::new());
        assert_eq!(top_k(&[-4, -8], 1), [-4]);
    }
}
