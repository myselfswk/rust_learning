//! Lesson 6.3: Iterator Combinators (`map`, `filter`, `fold`, `find`, `any`, `all`, `collect`)
//!
//! Key takeaways:
//! 1. **Transform & filter**: `.map()`, `.filter()`, and `.filter_map()` compose cleanly
//!    without intermediate allocations.
//! 2. **Search & predicates**: `.find()` short-circuits on the first match (`Option`),
//!    while `.any()` and `.all()` short-circuit to `bool`.
//! 3. **Reduce / fold**: `.fold(init, |acc, x| ...)` reduces an iterator to a single value.
//! 4. **`.collect()`** is generic over `FromIterator`—it can build `Vec<T>`, `HashMap<K, V>`,
//!    or even `Result<Vec<T>, E>` (short-circuiting on the first `Err`)!

use std::collections::HashMap;

pub fn run() {
    println!("\n--- 6.3 Iterator Combinators ---");

    let numbers = [1, 2, 3, 4, 5, 6];

    // 1. `filter` + `map` + `collect`
    let even_squares: Vec<i32> = numbers
        .iter()
        .copied()
        .filter(|n| n % 2 == 0)
        .map(|n| n * n)
        .collect();
    println!("Even squares: {even_squares:?}");

    // 2. `fold` (accumulate into a single value)
    let product = numbers.iter().copied().fold(1, |acc, n| acc * n);
    println!("Product via fold: {product}");

    // 3. `find`, `any`, `all` (short-circuiting)
    let first_gt_four = numbers.iter().find(|&&n| n > 4);
    let has_even = numbers.iter().any(|&n| n % 2 == 0);
    let all_positive = numbers.iter().all(|&n| n > 0);
    println!("find(>4)={first_gt_four:?}, any(even)={has_even}, all(>0)={all_positive}");

    // 4. `filter_map` + `collect::<Result<Vec<_>, _>>()`
    let raw_scores = ["90", "invalid", "85"];
    let valid_scores: Vec<i32> = raw_scores
        .iter()
        .filter_map(|s| s.parse::<i32>().ok())
        .collect();
    println!("filter_map valid scores: {valid_scores:?}");

    // Collecting `(key, value)` pairs directly into a `HashMap`
    let pairs = [("alice", 95), ("bob", 88)];
    let score_map: HashMap<&str, i32> = pairs.into_iter().collect();
    println!("Collected HashMap: {score_map:?}");
}

/// Squares only even numbers in `values`.
pub fn square_evens(values: &[i32]) -> Vec<i32> {
    values
        .iter()
        .copied()
        .filter(|n| n % 2 == 0)
        .map(|n| n * n)
        .collect()
}

/// Parses all items as `i32`, failing fast on the first invalid item via `collect::<Result<_, _>>()`.
pub fn parse_all_ints(items: &[&str]) -> Result<Vec<i32>, std::num::ParseIntError> {
    items.iter().map(|s| s.trim().parse::<i32>()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squares_only_even_numbers() {
        assert_eq!(square_evens(&[1, 2, 3, 4, 5]), vec![4, 16]);
    }

    #[test]
    fn collects_result_of_vec() {
        assert_eq!(parse_all_ints(&["1", " 2 ", "3"]), Ok(vec![1, 2, 3]));
        assert!(parse_all_ints(&["1", "bad", "3"]).is_err());
    }
}
