//! Phase 5: Generics, Traits & Lifetimes
//!
//! Run all lessons in this phase via `phase_05_generics_traits::run_all()`.

pub mod generics;
pub mod lifetimes;
pub mod standard_traits;
pub mod traits_and_bounds;

/// Executes every lesson in Phase 5 in order.
pub fn run_all() {
    println!("\n========================================");
    println!("PHASE 5: GENERICS, TRAITS & LIFETIMES");
    println!("========================================");

    generics::run();
    traits_and_bounds::run();
    standard_traits::run();
    lifetimes::run();
}
