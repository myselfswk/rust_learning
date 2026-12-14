//! Lesson 4.3: `panic!` vs. Recoverable `Result<T, E>`, `?`, and `From`
//!
//! Key takeaways:
//! 1. **`panic!`** is for unrecoverable bugs or broken invariants (unwinds the stack and
//!    terminates the thread/program). `.unwrap()` and `.expect("msg")` panic on `None`/`Err`.
//! 2. **`Result<T, E>`** is for expected, recoverable failures (bad user input, missing files,
//!    network timeouts) so the caller decides how to handle them.
//! 3. The **`?` operator** propagates `Err(e)` early and automatically calls `From::from(e)`
//!    to convert the error into the function's return error type.
//! 4. Using `Box<dyn std::error::Error>` or a custom error enum (Lesson 4.4) lets `?`
//!    compose multiple different error types in one function.

use std::num::ParseIntError;

pub fn run() {
    println!("\n--- 4.3 panic! vs. Result, `?` & `From` ---");

    // 1. Recoverable parsing with `Result`
    for raw in ["10,20,30", "10,abc,30", ""] {
        match sum_csv_numbers(raw) {
            Ok(total) => println!("sum_csv_numbers({raw:?}) = {total}"),
            Err(err) => println!("sum_csv_numbers({raw:?}) failed: {err}"),
        }
    }

    // 2. Converting errors with `From` + `?`
    match parse_positive_age("27") {
        Ok(age) => println!("Valid age: {age}"),
        Err(err) => println!("Age error: {err:?}"),
    }
    println!("Negative age check: {:?}", parse_positive_age("-5"));
    println!("Non-numeric age check: {:?}", parse_positive_age("twenty"));

    // 3. When is `panic!` / `.expect()` appropriate?
    // - In tests (`assert_eq!`, `.unwrap()`).
    // - When a programmer invariant is guaranteed (e.g., hardcoded valid regex/port):
    let default_port: u16 = "8080".parse().expect("hardcoded port literal must be valid");
    println!("Guaranteed hardcoded port: {default_port}");
}

/// Sums comma-separated integers, propagating parse errors via `?`.
/// Uses `String` as a simple error type via `.map_err(...)`.
pub fn sum_csv_numbers(csv: &str) -> Result<i32, String> {
    if csv.trim().is_empty() {
        return Err(String::from("input cannot be empty"));
    }

    let mut total = 0;
    for part in csv.split(',') {
        let num: i32 = part
            .trim()
            .parse()
            .map_err(|err| format!("invalid integer '{part}': {err}"))?;
        total += num;
    }
    Ok(total)
}

/// A lightweight error enum demonstrating `From<ParseIntError>` conversion with `?`.
#[derive(Debug, PartialEq, Eq)]
pub enum AgeError {
    ParseFailed(String),
    MustBePositive(i32),
}

impl From<ParseIntError> for AgeError {
    fn from(err: ParseIntError) -> Self {
        Self::ParseFailed(err.to_string())
    }
}

/// Parses an age string and validates that it is > 0.
/// Notice how `?` automatically converts `ParseIntError` into `AgeError` via `From`!
pub fn parse_positive_age(raw: &str) -> Result<u8, AgeError> {
    let parsed: i32 = raw.trim().parse()?;
    if parsed <= 0 || parsed > i32::from(u8::MAX) {
        return Err(AgeError::MustBePositive(parsed));
    }
    Ok(parsed as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_valid_csv_and_rejects_bad_input() {
        assert_eq!(sum_csv_numbers("1, 2, 3"), Ok(6));
        assert!(sum_csv_numbers("").is_err());
        assert!(sum_csv_numbers("1, x, 3").is_err());
    }

    #[test]
    fn converts_parse_error_with_from() {
        assert_eq!(parse_positive_age("25"), Ok(25));
        assert_eq!(parse_positive_age("0"), Err(AgeError::MustBePositive(0)));
        assert_eq!(parse_positive_age("-3"), Err(AgeError::MustBePositive(-3)));
        assert!(matches!(
            parse_positive_age("abc"),
            Err(AgeError::ParseFailed(_))
        ));
    }
}
