//! Lesson 2.1: Ownership, Stack vs. Heap, Move Semantics, `Copy` vs. `Clone`
//!
//! Key takeaways:
//! 1. **The 3 Ownership Rules**:
//!    - Every value in Rust has a single owner (a variable).
//!    - There can only be **one owner** at a time.
//!    - When the owner goes out of scope, the value is automatically dropped (`drop`).
//! 2. **Move semantics**: Heap-allocated types (like `String` or `Vec<T>`) *move* on
//!    assignment or function calls—preventing double-free bugs without a garbage collector.
//! 3. **`Copy` vs. `Clone`**:
//!    - Simple stack-only types (`i32`, `f64`, `bool`, `char`) implement `Copy` and are cheaply copied.
//!    - Heap types require an explicit `.clone()` if you truly want a deep copy.

pub fn run() {
    println!("--- 2.1 Ownership, Moves, Copy & Clone ---");

    // 1. Stack-only types implement `Copy`: `x` remains valid after `y = x`.
    let x = 42;
    let y = x;
    println!("Copy type -> x: {x}, y: {y}");

    // 2. Heap-allocated types (like `String`) MOVE by default.
    let s1 = String::from("hello");
    let s2 = s1; // Ownership moves from `s1` to `s2`; `s1` is now invalid.
    // println!("{s1}"); // <- Compile error: borrow of moved value `s1`
    println!("Moved String -> s2: {s2}");

    // 3. Explicit deep copy with `.clone()` when both variables need independent ownership.
    let s3 = s2.clone();
    println!("Cloned String -> s2: {s2}, s3: {s3}");

    // 4. Passing a `String` by value moves it into the function (unless returned back).
    let greeting = String::from("Welcome to Rust");
    let length = consume_and_measure(greeting);
    // `greeting` is no longer usable here because `consume_and_measure` took ownership.
    println!("Measured & consumed greeting length: {length}");

    // 5. Returning ownership back (tedious—which is why Borrowing in Lesson 2.2 exists!).
    let original = String::from("ping");
    let returned = echo_back(original);
    println!("Returned ownership: {returned}");
}

/// Takes ownership of `text` and drops it when the function ends.
pub fn consume_and_measure(text: String) -> usize {
    text.len()
}

/// Takes ownership and gives it back to the caller.
pub fn echo_back(text: String) -> String {
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_owned_string() {
        let s = String::from("ownership");
        assert_eq!(consume_and_measure(s), 9);
    }

    #[test]
    fn returns_ownership() {
        let s = String::from("pong");
        assert_eq!(echo_back(s), "pong");
    }
}
