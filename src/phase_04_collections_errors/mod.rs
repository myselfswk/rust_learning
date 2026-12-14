//! Phase 4: Collections & Error Handling
//!
//! Run all lessons in this phase via `phase_04_collections_errors::run_all()`.

pub mod custom_errors;
pub mod maps_and_sets;
pub mod panic_vs_result;
pub mod vectors_and_strings;

/// Executes every lesson in Phase 4 in order.
pub fn run_all() {
    println!("\n========================================");
    println!("PHASE 4: COLLECTIONS & ERROR HANDLING");
    println!("========================================");

    vectors_and_strings::run();
    maps_and_sets::run();
    panic_vs_result::run();
    custom_errors::run();
}
