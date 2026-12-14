//! Phase 2: Ownership, Borrowing & Slices
//!
//! Run all lessons in this phase via `phase_02_ownership::run_all()`.

pub mod borrowing_and_references;
pub mod ownership_and_moves;
pub mod slices;

/// Executes every lesson in Phase 2 in order.
pub fn run_all() {
    println!("\n========================================");
    println!("PHASE 2: OWNERSHIP, BORROWING & SLICES");
    println!("========================================");

    ownership_and_moves::run();
    borrowing_and_references::run();
    slices::run();
}
