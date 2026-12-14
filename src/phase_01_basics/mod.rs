//! Phase 1: Rust Basics & Control Flow
//!
//! Run all lessons in this phase via `phase_01_basics::run_all()`.

pub mod control_flow;
pub mod functions_and_expr;
pub mod pattern_matching;
pub mod variables_and_types;

/// Executes every lesson in Phase 1 in order.
pub fn run_all() {
    println!("========================================");
    println!("PHASE 1: BASICS & CONTROL FLOW");
    println!("========================================");

    variables_and_types::run();
    functions_and_expr::run();
    control_flow::run();
    pattern_matching::run();
}
