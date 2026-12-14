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
//! - `cargo test`      -> runs unit tests across all lessons

mod phase_01_basics;
mod phase_02_ownership;
mod phase_03_structs_enums;
mod phase_04_collections_errors;
mod phase_05_generics_traits;
mod phase_06_functional_iterators;

fn main() {
    let selected_phase = std::env::args().nth(1);

    match selected_phase.as_deref() {
        Some("1") => phase_01_basics::run_all(),
        Some("2") => phase_02_ownership::run_all(),
        Some("3") => phase_03_structs_enums::run_all(),
        Some("4") => phase_04_collections_errors::run_all(),
        Some("5") => phase_05_generics_traits::run_all(),
        Some("6") => phase_06_functional_iterators::run_all(),
        None => {
            phase_01_basics::run_all();
            phase_02_ownership::run_all();
            phase_03_structs_enums::run_all();
            phase_04_collections_errors::run_all();
            phase_05_generics_traits::run_all();
            phase_06_functional_iterators::run_all();
        }
        Some(other) => {
            eprintln!("Unknown phase '{other}'. Available phases: 1, 2, 3, 4, 5, 6");
            std::process::exit(1);
        }
    }
}
