//! title: Shared state with Arc and Mutex
//! ask: how do i share data between threads in rust
//! ask: what is arc mutex in rust
//! ask: example of a counter shared across threads rust
//! ask: why can't i use refcell across threads in rust
//! ask: how long does a mutex lock last in rust
//! dev: several threads need to update the same number safely in rust
//! explain: Arc<T> is a thread-safe reference count so many threads can own one value, and Mutex<T> lets only one thread at a time reach the data inside. lock returns a guard; the lock is released when the guard is dropped, so keep that scope short. RefCell and Rc are not thread-safe (not Sync or Send), so the compiler rejects them across threads. lock fails only if a thread panicked while holding it (poisoning): recover with PoisonError::into_inner when the data is still valid.

// --- answer ---
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

/// Each thread adds to one shared counter.
pub fn count_in_threads(threads: usize, per_thread: u64) -> u64 {
    let counter = Arc::new(Mutex::new(0u64));
    let mut handles = Vec::new();
    for _ in 0..threads {
        let counter = Arc::clone(&counter); // a new owner for this thread
        handles.push(thread::spawn(move || {
            for _ in 0..per_thread {
                // The guard unlocks at the end of this statement. A poisoned lock (another
                // thread panicked holding it) still holds a valid count, so take it back.
                *counter.lock().unwrap_or_else(PoisonError::into_inner) += 1;
            }
        }));
    }
    for h in handles {
        h.join().expect("counting thread panicked"); // pass a crash on, don't hide it
    }
    *counter.lock().unwrap_or_else(PoisonError::into_inner)
}
// --- end ---

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shared_counter() {
        assert_eq!(count_in_threads(4, 1000), 4000);
        assert_eq!(count_in_threads(0, 10), 0);
    }
}
