//! title: Closures and iterator chains
//! ask: how do i use map and filter in rust
//! ask: how do closures capture variables in rust
//! ask: what is the difference between fn fnmut and fnonce in rust
//! ask: example of iterator chain with fold zip and enumerate rust
//! ask: what does the move keyword do on a closure in rust
//! dev: transform a list of numbers without writing a for loop in rust
//! explain: Iterator adapters like map, filter, zip and enumerate are lazy; nothing runs until a consumer such as collect, sum or fold pulls values. Closures capture what they use: by shared reference (Fn), by mutable reference (FnMut) or by value (FnOnce, or any closure marked move). Accept the most general trait you can: FnOnce if you call it once, FnMut if it changes state. Use move when the closure outlives the current scope, as with threads.

// --- answer ---
/// Sum of the squares of the even numbers.
pub fn even_squares(nums: &[i32]) -> i32 {
    nums.iter().filter(|&&n| n % 2 == 0).map(|n| n * n).sum()
}

/// `zip` pairs two lists, `enumerate` adds an index.
pub fn dot_with_index(a: &[i32], b: &[i32]) -> Vec<(usize, i32)> {
    a.iter().zip(b).map(|(x, y)| x * y).enumerate().collect()
}

/// `fold` carries an accumulator: here (smallest, largest).
pub fn min_max(nums: &[i32]) -> (i32, i32) {
    nums.iter()
        .fold((i32::MAX, i32::MIN), |(lo, hi), &n| (lo.min(n), hi.max(n)))
}

/// FnMut: may change what it captured; callable many times.
pub fn call_n(n: usize, mut f: impl FnMut()) {
    for _ in 0..n {
        f();
    }
}

/// FnOnce: may consume what it captured; callable once.
pub fn run_once<T>(f: impl FnOnce() -> T) -> T {
    f()
}

pub fn demo() -> (usize, String) {
    let mut count = 0;
    call_n(3, || count += 1); // captures `count` by &mut
    let name = String::from("ada");
    let greet = move || format!("hi {name}"); // `move`: owns `name`
    (count, run_once(greet))
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_iterators_and_closures() {
        assert_eq!(even_squares(&[1, 2, 3, 4]), 20);
        assert_eq!(dot_with_index(&[1, 2], &[3, 4]), [(0, 3), (1, 8)]);
        assert_eq!(min_max(&[3, -1, 7]), (-1, 7));
        assert_eq!(demo(), (3, "hi ada".to_string()));
    }
}
