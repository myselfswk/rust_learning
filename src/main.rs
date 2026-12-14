//! Rust Learning Project
//!
//! Usage:
//! - `cargo run`       -> runs all available phases
//! - `cargo run -- 1`  -> runs only Phase 1
//! - `cargo test`      -> runs unit tests across all lessons

mod phase_01_basics;

fn main() {
    let selected_phase = std::env::args().nth(1);

    match selected_phase.as_deref() {
        Some("1") | None => phase_01_basics::run_all(),
        Some(other) => {
            eprintln!("Unknown phase '{other}'. Available phases: 1");
            std::process::exit(1);
        }
    }
}
