//! Lesson 8.2: `async` / `await` & `Future` Fundamentals
//!
//! Key takeaways:
//! 1. An `async fn` returns a lazy state machine implementing `std::future::Future`.
//!    Calling it does **nothing** until `.await`ed or polled by an executor!
//! 2. `Future::poll` returns either `Poll::Pending` (not ready yet) or `Poll::Ready(output)`.
//! 3. `std` defines the `Future` trait and `async`/`await` syntax; real apps use an
//!    async runtime (like `tokio`) to schedule I/O and wake tasks efficiently.
//!    Below we build a minimal `block_on` poller in pure `std` to see how it works.

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

/// A custom `Future` that yields `Poll::Pending` `remaining_polls` times before `Poll::Ready`.
pub struct CountdownFuture {
    remaining_polls: u8,
    value: i32,
}

impl CountdownFuture {
    pub fn new(pending_polls: u8, value: i32) -> Self {
        Self {
            remaining_polls: pending_polls,
            value,
        }
    }
}

impl Future for CountdownFuture {
    type Output = i32;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.remaining_polls == 0 {
            Poll::Ready(self.value)
        } else {
            self.remaining_polls -= 1;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

/// Minimal single-future executor in pure `std` (for learning how polling works).
pub fn block_on<F: Future>(future: F) -> F::Output {
    let mut pinned = std::pin::pin!(future);
    let waker = Waker::noop();
    let mut context = Context::from_waker(waker);

    loop {
        if let Poll::Ready(output) = pinned.as_mut().poll(&mut context) {
            return output;
        }
    }
}

/// Composes two futures sequentially using `async` / `.await`.
pub async fn compute_async_sum(a: i32, b: i32) -> i32 {
    let first = CountdownFuture::new(1, a).await;
    let second = CountdownFuture::new(2, b).await;
    first + second
}

pub fn run() {
    println!("\n--- 8.2 async / await & Future Fundamentals ---");

    let sum = block_on(compute_async_sum(15, 27));
    println!("block_on(compute_async_sum(15, 27)) = {sum}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn polls_custom_future_and_async_fn_to_completion() {
        assert_eq!(block_on(CountdownFuture::new(3, 99)), 99);
        assert_eq!(block_on(compute_async_sum(10, 32)), 42);
    }
}
