//! Lesson 4.1: `Vec<T>` and `String` (UTF-8 Internals)
//!
//! Key takeaways:
//! 1. `Vec<T>` is a growable, heap-allocated contiguous array (`ptr + len + capacity`).
//! 2. Prefer `.get(index)` (returns `Option<&T>`) over `[index]` (panics if out of bounds).
//! 3. `String` is an owned, growable UTF-8 byte buffer (`Vec<u8>` under the hood);
//!    `&str` is a borrowed UTF-8 slice.
//! 4. Because UTF-8 is variable-width (1–4 bytes per character), Rust forbids `s[0]`
//!    indexing—use `.chars()` for Unicode scalar values or `.bytes()` for raw bytes.

pub fn run() {
    println!("--- 4.1 Vec<T> & String (UTF-8 Internals) ---");

    // 1. Creating and mutating a `Vec<T>`
    let mut scores: Vec<i32> = Vec::new();
    scores.push(85);
    scores.push(92);
    scores.push(78);

    // Or with the `vec!` macro
    let mut bonuses = vec![5, 10, 0];
    println!("Scores: {scores:?} (len={}, cap={})", scores.len(), scores.capacity());

    // 2. Safe indexing with `.get()` vs. panicking `[idx]`
    println!("scores.get(1) = {:?}, scores.get(99) = {:?}", scores.get(1), scores.get(99));

    // Mutating elements in place via `&mut Vec<i32>`
    apply_bonus(&mut scores, &bonuses);
    println!("Scores after bonuses: {scores:?}");

    // `.pop()` removes and returns `Option<T>` from the end
    if let Some(last) = bonuses.pop() {
        println!("Popped last bonus: {last}");
    }

    // 3. `String` vs. `&str` and UTF-8 internals
    let mut greeting = String::from("Salam");
    greeting.push_str(", Rust");
    greeting.push('!');
    println!("Built String: '{greeting}'");

    // Multi-byte UTF-8 example: "नमस्ते" or "🦀" (4 bytes in UTF-8)
    let crab = "🦀 Rust";
    println!(
        "'{crab}' -> byte len: {}, char count: {}",
        crab.len(),
        crab.chars().count()
    );
    // `crab[0]` would NOT compile—use `.chars().nth(0)` or `.chars().next()` instead.
    println!("First char of '{crab}': {:?}", first_char(crab));
}

/// Adds each bonus to the corresponding score in place (stops at the shorter slice).
pub fn apply_bonus(scores: &mut [i32], bonuses: &[i32]) {
    for (score, bonus) in scores.iter_mut().zip(bonuses.iter()) {
        *score += bonus;
    }
}

/// Safely returns the first Unicode scalar value (`char`) of a string slice.
pub fn first_char(text: &str) -> Option<char> {
    text.chars().next()
}

/// Counts both UTF-8 bytes and Unicode scalar values (`char`s) in `text`.
pub fn utf8_lengths(text: &str) -> (usize, usize) {
    (text.len(), text.chars().count())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_bonuses_safely() {
        let mut scores = vec![80, 90, 70];
        apply_bonus(&mut scores, &[5, 10]);
        assert_eq!(scores, vec![85, 100, 70]);
    }

    #[test]
    fn inspects_utf8_bytes_vs_chars() {
        assert_eq!(utf8_lengths("Rust"), (4, 4));
        assert_eq!(utf8_lengths("🦀"), (4, 1));
        assert_eq!(first_char("🦀 Rust"), Some('🦀'));
        assert_eq!(first_char(""), None);
    }
}
