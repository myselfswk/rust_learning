//! Lesson 7.4: Unit Tests, Integration Tests (`tests/`), and Doc Tests (`///`)
//!
//! Key takeaways:
//! 1. **Unit tests** live beside the code in `#[cfg(test)] mod tests` and can test
//!    private helper functions.
//! 2. **Integration tests** live in the top-level `tests/` directory, compile as separate
//!    crates, and only access your library's `pub` API (via `src/lib.rs`).
//! 3. **Documentation tests** are code blocks inside `///` doc comments—`cargo test`
//!    compiles and runs them automatically so docs never go stale!

/// Clamps `value` to the inclusive range `[min, max]`.
///
/// # Examples
///
/// ```
/// use rust_learning::phase_07_smart_pointers_testing::testing_and_docs::clamp_value;
///
/// assert_eq!(clamp_value(15, 0, 10), 10);
/// assert_eq!(clamp_value(-3, 0, 10), 0);
/// assert_eq!(clamp_value(7, 0, 10), 7);
/// ```
pub fn clamp_value(value: i32, min: i32, max: i32) -> i32 {
    if value < min {
        min
    } else if value > max {
        max
    } else {
        value
    }
}

/// Private helper—testable by unit tests in this file, hidden from `tests/` integration tests.
fn is_within_bounds(value: i32, min: i32, max: i32) -> bool {
    value >= min && value <= max
}

pub fn run() {
    println!("\n--- 7.4 Testing & Project Organization ---");
    println!("clamp_value(120, 0, 100) = {}", clamp_value(120, 0, 100));
    println!("See `tests/phase_07_integration.rs` for integration tests and `///` above for doc tests.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_test_can_call_private_helpers() {
        assert!(is_within_bounds(5, 0, 10));
        assert!(!is_within_bounds(11, 0, 10));
    }

    #[test]
    fn clamps_above_and_below_range() {
        assert_eq!(clamp_value(-5, 0, 10), 0);
        assert_eq!(clamp_value(25, 0, 10), 10);
    }
}
