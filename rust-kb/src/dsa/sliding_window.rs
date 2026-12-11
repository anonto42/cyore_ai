//! title: Sliding window: longest substring without repeats and best sum of k in a row
//! ask: sliding window technique in rust
//! ask: longest substring without repeating characters in rust
//! ask: maximum sum of k consecutive elements in rust
//! ask: how to use a sliding window over a slice in rust
//! dev: rust code for the longest run of distinct chars in a string
//! explain: A window [start, end] moves across the input once, keeping an invariant (no repeated character, or exactly k items) and updating its state as one item enters and one leaves, instead of re-scanning every window: O(n) time, against O(n^2) or O(n·k). The repeat search uses O(min(n, alphabet)) space for last-seen positions. Use it for "best contiguous run" questions. Pitfall: count chars, not bytes, for non-ASCII text.

// --- answer ---
use std::collections::HashMap;

/// Length in chars of the longest part of `s` with no repeated char.
pub fn longest_unique_run(s: &str) -> usize {
    // Invariant: the window chars[start..=end] holds no character twice.
    let mut last_seen: HashMap<char, usize> = HashMap::new();
    let (mut start, mut best) = (0, 0);
    for (end, c) in s.chars().enumerate() {
        // If c's previous copy is inside the window, start just after it.
        if let Some(prev) = last_seen.insert(c, end)
            && prev >= start
        {
            start = prev + 1;
        }
        best = best.max(end - start + 1);
    }
    best
}

/// Largest sum of `k` items in a row; None if k is 0 or longer than the slice.
pub fn max_window_sum(items: &[i64], k: usize) -> Option<i64> {
    if k == 0 || k > items.len() {
        return None;
    }
    let mut sum: i64 = items[..k].iter().sum();
    let mut best = sum;
    // Slide right by one: the new item enters, the one k places back leaves.
    for (entering, leaving) in items[k..].iter().zip(items) {
        sum += entering - leaving;
        best = best.max(sum);
    }
    Some(best)
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_longest_unique_run() {
        assert_eq!(longest_unique_run("abcabcbb"), 3);
        assert_eq!(longest_unique_run("bbbbb"), 1);
        assert_eq!(longest_unique_run("pwwkew"), 3);
        assert_eq!(longest_unique_run("abba"), 2); // a stale 'a' must not move start back
        assert_eq!(longest_unique_run(""), 0);
        assert_eq!(longest_unique_run("x"), 1);
        assert_eq!(longest_unique_run("héé"), 2); // chars, not bytes
    }

    #[test]
    fn test_max_window_sum() {
        assert_eq!(max_window_sum(&[1, 4, 2, 10, 2, 3, 1, 0, 20], 4), Some(24));
        assert_eq!(max_window_sum(&[-5, -2, -9], 1), Some(-2));
        assert_eq!(max_window_sum(&[3, 1], 2), Some(4));
        assert_eq!(max_window_sum(&[3, 1], 3), None);
        assert_eq!(max_window_sum(&[3, 1], 0), None);
        assert_eq!(max_window_sum(&[], 1), None);
    }
}
