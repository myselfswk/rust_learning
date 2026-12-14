//! Lesson 7.3: `Arc<T>` & `Mutex<T>` (Thread-Safe Shared State)
//!
//! Key takeaways:
//! 1. `Arc<T>` (**Atomically Reference Counted**) is the thread-safe sibling of `Rc<T>`.
//!    It uses atomic CPU instructions for its reference count (`Send + Sync` when `T` is).
//! 2. `Mutex<T>` (**Mutual Exclusion**) ensures only one thread accesses `T` at a time.
//! 3. `.lock()` returns a `MutexGuard<T>` smart pointer; the lock is automatically
//!    released when the guard goes out of scope (RAII—no forgotten `unlock()`!).

use std::sync::{Arc, Mutex};
use std::thread;

/// Spawns `workers` threads, each incrementing a shared `Arc<Mutex<u32>>` `increments` times.
pub fn parallel_increment(workers: usize, increments: u32) -> u32 {
    let counter = Arc::new(Mutex::new(0_u32));
    let mut handles = Vec::with_capacity(workers);

    for _ in 0..workers {
        let shared = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..increments {
                let mut guard = shared.lock().expect("mutex should not be poisoned");
                *guard += 1;
            } // `guard` drops here, releasing the lock
        }));
    }

    for handle in handles {
        handle.join().expect("worker thread panicked");
    }

    *counter.lock().expect("mutex should not be poisoned")
}

pub fn run() {
    println!("\n--- 7.3 Arc<T> & Mutex<T> ---");

    let total = parallel_increment(4, 250);
    println!("4 threads x 250 increments = {total}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn increments_shared_counter_safely_across_threads() {
        assert_eq!(parallel_increment(4, 100), 400);
        assert_eq!(parallel_increment(1, 50), 50);
    }
}
