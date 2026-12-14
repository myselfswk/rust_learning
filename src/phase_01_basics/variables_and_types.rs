//! Lesson 1.1: Variables, Mutability, Shadowing, and Primitive Types
//!
//! Key takeaways:
//! 1. Variables are **immutable by default** (`let`). Use `let mut` only when a value must change.
//! 2. **Shadowing** (`let x = ...` again) creates a new variable with the same name—even with a new type.
//! 3. `const` values are compile-time constants that require an explicit type annotation.
//! 4. Rust is **statically typed** with strong type inference and no implicit numeric conversions.

/// Compile-time constant: always requires an explicit type and SCREAMING_SNAKE_CASE.
const MAX_SCORE: u32 = 100;

pub fn run() {
    println!("--- 1.1 Variables & Data Types ---");

    // 1. Immutability by default
    let language: &str = "Rust";
    // language = "C++"; // <- Compile error: cannot assign twice to immutable variable
    println!("Learning: {language} (max score: {MAX_SCORE})");

    // 2. Explicit mutability with `mut`
    let mut attempts: i32 = 1;
    attempts += 1;
    println!("Attempts: {attempts}");

    // 3. Shadowing: re-declaring with `let` lets you transform a value or change its type
    let raw_input = "42";
    let raw_input: u32 = raw_input.parse().expect("valid number");
    println!("Shadowed string -> u32: {raw_input}");

    // 4. Scalar types: integers, floats, booleans, and Unicode `char` (4 bytes)
    let signed: i32 = -10;       // i8, i16, i32 (default), i64, i128, isize
    let unsigned: u64 = 1_000;   // `_` is a visual separator for readability
    let price: f64 = 19.99;      // f32 or f64 (default)
    let is_fast: bool = true;
    let grade: char = 'A';       // Single quotes for `char`; double quotes for `&str`
    println!("Scalars -> {signed}, {unsigned}, {price:.2}, {is_fast}, {grade}");

    // 5. Explicit conversion (Rust never silently converts i32 -> f64)
    let sum = f64::from(signed) + price;
    println!("Explicit conversion i32 -> f64: {sum:.2}");
    println!("25.0°C in Fahrenheit: {:.1}°F", celsius_to_fahrenheit(25.0));

    // 6. Compound types: Tuples (fixed size, mixed types) & Arrays (fixed size, same type)
    let user: (&str, u8, bool) = ("Waleed", 27, true);
    let (name, age, active) = user; // Destructuring a tuple
    println!("Tuple -> name: {name}, age: {age}, active: {active} (user.0 = {})", user.0);

    let scores: [i32; 4] = [90, 85, 92, 88];
    let zeros: [i32; 3] = [0; 3]; // [0, 0, 0]
    println!("Arrays -> first score: {}, zeros: {zeros:?}", scores[0]);
}

/// Converts Celsius to Fahrenheit using explicit `f64` arithmetic.
pub fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_freezing_and_boiling() {
        assert_eq!(celsius_to_fahrenheit(0.0), 32.0);
        assert_eq!(celsius_to_fahrenheit(100.0), 212.0);
    }
}
