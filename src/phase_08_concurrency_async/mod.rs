//! Phase 8: Concurrency, Async & Advanced Rust
//!
//! Run all lessons in this phase via `phase_08_concurrency_async::run_all()`.

pub mod async_and_futures;
pub mod declarative_macros;
pub mod threads_and_channels;
pub mod unsafe_abstractions;

/// Executes every lesson in Phase 8 in order.
pub fn run_all() {
    println!("\n==================================================");
    println!("PHASE 8: CONCURRENCY, ASYNC & ADVANCED RUST");
    println!("==================================================");

    threads_and_channels::run();
    async_and_futures::run();
    declarative_macros::run();
    unsafe_abstractions::run();
}
