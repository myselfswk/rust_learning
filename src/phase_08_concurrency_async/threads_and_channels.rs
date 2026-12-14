//! Lesson 8.1: OS Threads (`std::thread::spawn`), `mpsc` Channels, & `Send`/`Sync`
//!
//! Key takeaways:
//! 1. `std::thread::spawn(move || ...)` spawns an OS thread; `move` transfers ownership
//!    of captured variables into the thread safely.
//! 2. `std::sync::mpsc` (**Multiple Producer, Single Consumer**) channels pass messages
//!    between threads ("Do not communicate by sharing memory; share memory by communicating").
//! 3. **`Send`** means a type's ownership can be transferred to another thread (`Arc<T>`, `String`).
//!    **`Sync`** means `&T` can be safely shared between threads (`Mutex<T>`, `AtomicUsize`).
//!    `Rc<T>` and `RefCell<T>` are neither `Send` nor `Sync`—the compiler rejects them across threads.

use std::sync::mpsc;
use std::thread;

/// Compile-time assertion helper verifying a type implements both `Send` and `Sync`.
pub const fn assert_send_sync<T: Send + Sync>() {}

/// Spawns `workers` threads that each send a computed number over an `mpsc` channel.
pub fn collect_from_workers(workers: usize) -> Vec<usize> {
    let (tx, rx) = mpsc::channel();

    for id in 0..workers {
        let sender = tx.clone();
        thread::spawn(move || {
            sender
                .send(id * 10)
                .expect("receiver should still be alive");
        });
    }

    // Drop the original `tx` so `rx` knows when all cloned senders have finished.
    drop(tx);

    let mut results: Vec<usize> = rx.iter().collect();
    results.sort_unstable();
    results
}

pub fn run() {
    println!("--- 8.1 Threads, mpsc Channels & Send/Sync ---");

    // Compile-time proof that `String` and `i32` are `Send + Sync`.
    assert_send_sync::<String>();
    assert_send_sync::<i32>();

    let results = collect_from_workers(4);
    println!("Collected sorted worker outputs via mpsc: {results:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collects_all_messages_from_mpsc_workers() {
        assert_eq!(collect_from_workers(4), vec![0, 10, 20, 30]);
        assert_eq!(collect_from_workers(0), Vec::<usize>::new());
    }
}
