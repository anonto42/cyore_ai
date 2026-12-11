//! title: Implementing Iterator for your own type
//! ask: how do i implement iterator in rust
//! ask: how do i make my struct work in a for loop in rust
//! ask: example of a custom iterator rust
//! ask: what is the next method of the iterator trait in rust
//! dev: write a generator of fibonacci numbers that i can chain with take and filter in rust
//! explain: To make a type an iterator, implement the Iterator trait: set type Item and write next, which returns Some(value) until the sequence ends and then None. That one method gives you every adapter for free: take, filter, map, sum, collect, and use in a for loop. Keep the state in the struct fields. An iterator may be infinite; bound it with take or take_while before you collect it.

// --- answer ---
/// Fibonacci numbers; the state is the next two values.
pub struct Fib {
    current: u64,
    next: u64,
}

impl Fib {
    pub fn new() -> Self {
        Fib {
            current: 0,
            next: 1,
        }
    }
}

impl Default for Fib {
    fn default() -> Self {
        Self::new()
    }
}

impl Iterator for Fib {
    type Item = u64;

    /// Ends with `None` on overflow instead of panicking.
    fn next(&mut self) -> Option<u64> {
        let value = self.current;
        let after = self.current.checked_add(self.next)?;
        self.current = self.next;
        self.next = after;
        Some(value)
    }
}

/// Adapters come for free once `next` exists.
pub fn even_fibs(count: usize) -> Vec<u64> {
    Fib::new().filter(|n| n % 2 == 0).take(count).collect()
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fib() {
        let first: Vec<u64> = Fib::new().take(7).collect();
        assert_eq!(first, [0, 1, 1, 2, 3, 5, 8]);
        assert_eq!(even_fibs(4), [0, 2, 8, 34]);
        let mut sum = 0;
        for n in Fib::default().take_while(|&n| n < 10) {
            sum += n;
        }
        assert_eq!(sum, 20);
        assert!(Fib::new().count() > 90); // finite: stops at u64 overflow
    }
}
