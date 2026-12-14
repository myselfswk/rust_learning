//! Phase 3: Structs, Enums & Algebraic Data Types
//!
//! Run all lessons in this phase via `phase_03_structs_enums::run_all()`.

pub mod enums_and_adt;
pub mod option_and_result;
pub mod structs_and_methods;

/// Executes every lesson in Phase 3 in order.
pub fn run_all() {
    println!("\n========================================");
    println!("PHASE 3: STRUCTS, ENUMS & ADTs");
    println!("========================================");

    structs_and_methods::run();
    enums_and_adt::run();
    option_and_result::run();
}
