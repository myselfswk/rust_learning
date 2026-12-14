//! Lesson 2.3: Slices (`&str` and `&[T]`)
//!
//! Key takeaways:
//! 1. A **slice** is a fat pointer (`pointer + length`) borrowing a contiguous view into
//!    a `String`, array, or `Vec<T>`—zero allocations, zero copies.
//! 2. String literals (`"hello"`) have type `&'static str`—they are slices into the binary.
//! 3. **Idiomatic API rule**: Prefer `&str` over `&String` and `&[T]` over `&Vec<T>` in
//!    function parameters, because `&String` automatically derefs to `&str` (and `&Vec<T>` to `&[T]`).
//! 4. String slicing operates on **UTF-8 byte boundaries** (panics if you split a multi-byte char).

pub fn run() {
    println!("\n--- 2.3 Slices (&str and &[T]) ---");

    // 1. String slices (`&str`)
    let full = String::from("Rust Programming");
    let first = first_word(&full); // `&String` coerces to `&str` automatically!
    let second = &full[5..];       // Slice from byte 5 to the end
    println!("Full: '{full}' -> first: '{first}', second: '{second}'");

    // Works seamlessly with string literals too (`&str`), unlike `&String`.
    let literal = "Zero Copy";
    println!("First word of literal: '{}'", first_word(literal));

    // 2. Array / Vector slices (`&[T]`)
    let numbers = [10, 20, 30, 40, 50];
    let middle = &numbers[1..4]; // &[20, 30, 40]
    println!("Middle slice: {middle:?}, sum: {}", sum_slice(middle));

    let vec_nums = vec![1, 2, 3, 4];
    println!("Sum of Vec via &[i32]: {}", sum_slice(&vec_nums));

    // 3. Mutable slices (`&mut [T]`) let you modify a sub-range in place.
    let mut scores = [50, 60, 70, 80];
    double_all(&mut scores[1..3]); // Only doubles 60 and 70
    println!("Scores after mutating middle slice: {scores:?}");
}

/// Returns the first space-delimited word as a `&str` slice tied to `s`'s lifetime.
pub fn first_word(s: &str) -> &str {
    for (i, byte) in s.bytes().enumerate() {
        if byte == b' ' {
            return &s[..i];
        }
    }
    s
}

/// Sums any slice of `i32` (works for arrays, sub-slices, and `Vec<i32>`).
pub fn sum_slice(values: &[i32]) -> i32 {
    values.iter().sum()
}

/// Doubles every element in a mutable slice in place.
pub fn double_all(values: &mut [i32]) {
    for val in values {
        *val *= 2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_first_word() {
        assert_eq!(first_word("hello world"), "hello");
        assert_eq!(first_word("single"), "single");
        assert_eq!(first_word(""), "");
    }

    #[test]
    fn sums_and_doubles_slices() {
        let mut data = [1, 2, 3, 4];
        assert_eq!(sum_slice(&data[1..3]), 5);
        double_all(&mut data);
        assert_eq!(data, [2, 4, 6, 8]);
    }
}
