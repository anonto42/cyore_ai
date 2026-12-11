//! title: Threads, scoped threads and channels
//! ask: how do i spawn a thread in rust
//! ask: how do i send messages between threads in rust
//! ask: what is thread scope in rust
//! ask: example of mpsc channel rust
//! ask: how do i wait for a thread to finish in rust
//! dev: split work across cpu cores and combine the results in rust
//! explain: std::thread::scope starts threads that may borrow local data, because every thread is joined before the scope ends. thread::spawn needs owned, 'static data, so move values in, then call join to wait and get the result. An mpsc channel sends values from many producers to one receiver; the receiving loop ends when every Sender is dropped. Pitfall: keeping an extra Sender alive makes the receiver wait forever; and never replace a failed join with a default value, which hides a crashed thread.

// --- answer ---
use std::sync::mpsc;
use std::thread;

/// Scoped threads may borrow `nums`: they are joined before `scope` returns.
pub fn parallel_sum(nums: &[i64]) -> i64 {
    let (left, right) = nums.split_at(nums.len() / 2);
    thread::scope(|s| {
        let a = s.spawn(|| left.iter().sum::<i64>());
        let b = s.spawn(|| right.iter().sum::<i64>());
        // join is Err only if the thread panicked: a bug, so pass the panic on
        // instead of hiding it behind a made-up value.
        a.join().expect("left half panicked") + b.join().expect("right half panicked")
    })
}

/// Workers send results down a channel; the receiver collects them.
pub fn squares(count: u64) -> Vec<u64> {
    let (tx, rx) = mpsc::channel();
    let mut handles = Vec::new();
    for n in 0..count {
        let tx = tx.clone(); // one Sender per thread
        handles.push(thread::spawn(move || {
            tx.send(n * n)
                .expect("rx lives until every worker is joined");
        }));
    }
    drop(tx); // drop the original so the loop below can end
    for h in handles {
        h.join().expect("worker panicked");
    }
    let mut out: Vec<u64> = rx.iter().collect();
    out.sort(); // threads finish in any order
    out
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_threads() {
        let nums: Vec<i64> = (1..=100).collect();
        assert_eq!(parallel_sum(&nums), 5050);
        assert_eq!(parallel_sum(&[]), 0);
        assert_eq!(squares(4), [0, 1, 4, 9]);
    }
}
