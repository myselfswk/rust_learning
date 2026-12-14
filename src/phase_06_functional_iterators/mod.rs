//! Phase 6: Functional Rust & Iterators
//!
//! Run all lessons in this phase via `phase_06_functional_iterators::run_all()`.

pub mod closures_and_capture;
pub mod combinators;
pub mod iterator_trait_and_laziness;
pub mod zero_cost_abstractions;

/// Executes every lesson in Phase 6 in order.
pub fn run_all() {
    println!("\n========================================");
    println!("PHASE 6: FUNCTIONAL RUST & ITERATORS");
    println!("========================================");

    closures_and_capture::run();
    iterator_trait_and_laziness::run();
    combinators::run();
    zero_cost_abstractions::run();
}
