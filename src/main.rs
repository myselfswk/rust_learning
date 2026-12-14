//! Rust Learning Project
//!
//! Usage:
//! - `cargo run`       -> runs all available phases
//! - `cargo run -- 1`  -> runs only Phase 1
//! - `cargo run -- 2`  -> runs only Phase 2
//! - `cargo run -- 3`  -> runs only Phase 3
//! - `cargo run -- 4`  -> runs only Phase 4
//! - `cargo run -- 5`  -> runs only Phase 5
//! - `cargo run -- 6`  -> runs only Phase 6
//! - `cargo run -- 7`  -> runs only Phase 7
//! - `cargo run -- 8`  -> runs only Phase 8
//! - `cargo test`      -> runs unit, integration, and doc tests across all lessons

use rust_learning::{
    phase_01_basics, phase_02_ownership, phase_03_structs_enums, phase_04_collections_errors,
    phase_05_generics_traits, phase_06_functional_iterators, phase_07_smart_pointers_testing,
    phase_08_concurrency_async,
};

fn main() {
    let selected_phase = std::env::args().nth(1);

    match selected_phase.as_deref() {
        Some("1") => phase_01_basics::run_all(),
        Some("2") => phase_02_ownership::run_all(),
        Some("3") => phase_03_structs_enums::run_all(),
        Some("4") => phase_04_collections_errors::run_all(),
        Some("5") => phase_05_generics_traits::run_all(),
        Some("6") => phase_06_functional_iterators::run_all(),
        Some("7") => phase_07_smart_pointers_testing::run_all(),
        Some("8") => phase_08_concurrency_async::run_all(),
        None => {
            phase_01_basics::run_all();
            phase_02_ownership::run_all();
            phase_03_structs_enums::run_all();
            phase_04_collections_errors::run_all();
            phase_05_generics_traits::run_all();
            phase_06_functional_iterators::run_all();
            phase_07_smart_pointers_testing::run_all();
            phase_08_concurrency_async::run_all();
        }
        Some(other) => {
            eprintln!("Unknown phase '{other}'. Available phases: 1, 2, 3, 4, 5, 6, 7, 8");
            std::process::exit(1);
        }
    }
}
