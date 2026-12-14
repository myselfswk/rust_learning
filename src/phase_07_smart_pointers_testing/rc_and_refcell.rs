//! Lesson 7.2: `Rc<T>` & `RefCell<T>` (Single-Threaded Shared Ownership & Interior Mutability)
//!
//! Key takeaways:
//! 1. `Rc<T>` (**Reference Counted**) enables multiple owners of immutable data on a
//!    **single thread**. `Rc::clone(&rc)` only increments a counter (cheap!).
//! 2. `RefCell<T>` provides **interior mutability**: it enforces Rust's borrowing rules
//!    (`&T` XOR `&mut T`) at **runtime** instead of compile time (panics if violated).
//! 3. Combining `Rc<RefCell<T>>` lets multiple owners share and mutate the same state
//!    within one thread. (Not `Send`/`Sync`—for threads, use `Arc<Mutex<T>>`.)

use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
pub struct SharedLog {
    entries: Rc<RefCell<Vec<String>>>,
}

impl SharedLog {
    pub fn new() -> Self {
        Self {
            entries: Rc::new(RefCell::new(Vec::new())),
        }
    }

    pub fn clone_handle(&self) -> Self {
        Self {
            entries: Rc::clone(&self.entries),
        }
    }

    pub fn record(&self, msg: impl Into<String>) {
        self.entries.borrow_mut().push(msg.into());
    }

    pub fn snapshot(&self) -> Vec<String> {
        self.entries.borrow().clone()
    }

    pub fn owner_count(&self) -> usize {
        Rc::strong_count(&self.entries)
    }
}

impl Default for SharedLog {
    fn default() -> Self {
        Self::new()
    }
}

pub fn run() {
    println!("\n--- 7.2 Rc<T> & RefCell<T> ---");

    let log_a = SharedLog::new();
    let log_b = log_a.clone_handle();
    println!("Strong owner count: {}", log_a.owner_count());

    log_a.record("auth: login ok");
    log_b.record("api: GET /users");
    println!("Shared log snapshot: {:?}", log_a.snapshot());

    drop(log_b);
    println!("After dropping log_b, owner count: {}", log_a.owner_count());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shares_mutable_log_across_rc_handles() {
        let a = SharedLog::new();
        assert_eq!(a.owner_count(), 1);

        let b = a.clone_handle();
        assert_eq!(a.owner_count(), 2);

        a.record("first");
        b.record("second");
        assert_eq!(a.snapshot(), vec!["first", "second"]);

        drop(b);
        assert_eq!(a.owner_count(), 1);
    }
}
