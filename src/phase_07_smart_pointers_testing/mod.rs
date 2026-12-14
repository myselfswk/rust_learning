//! Phase 7: Smart Pointers, Testing & Project Organization
//!
//! Run all lessons in this phase via `phase_07_smart_pointers_testing::run_all()`.

pub mod arc_and_mutex;
pub mod box_and_recursive_types;
pub mod rc_and_refcell;
pub mod testing_and_docs;

/// Executes every lesson in Phase 7 in order.
pub fn run_all() {
    println!("\n==================================================");
    println!("PHASE 7: SMART POINTERS, TESTING & ORGANIZATION");
    println!("==================================================");

    box_and_recursive_types::run();
    rc_and_refcell::run();
    arc_and_mutex::run();
    testing_and_docs::run();
}
