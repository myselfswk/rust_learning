//! Lesson 6.4: Zero-Cost Abstractions vs. Manual Index Loops
//!
//! Key takeaways:
//! 1. **Zero-cost abstractions**: High-level iterator chains compile down to the same
//!    (or faster!) machine code as hand-written C-style loops.
//! 2. Manual `for i in 0..slice.len()` loops perform bounds checks on `slice[i]` unless
//!    the optimizer can prove `i` is in range. Iterators guarantee in-bounds access by
//!    construction, enabling LLVM auto-vectorization (SIMD).
//! 3. Slice iterators like `.windows(n)` and `.zip()` express algorithms declaratively
//!    without off-by-one bugs.

/// Manual index-loop dot product (must be careful with lengths and indexing).
pub fn dot_product_manual(a: &[i32], b: &[i32]) -> i32 {
    let len = a.len().min(b.len());
    let mut sum = 0;
    for i in 0..len {
        sum += a[i] * b[i];
    }
    sum
}

/// Idiomatic iterator dot product: no index variables, no bounds checks, same speed.
pub fn dot_product_iter(a: &[i32], b: &[i32]) -> i32 {
    a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
}

/// Computes step-by-step differences between adjacent readings using `.windows(2)`.
pub fn consecutive_deltas(readings: &[i32]) -> Vec<i32> {
    readings.windows(2).map(|pair| pair[1] - pair[0]).collect()
}

pub fn run() {
    println!("\n--- 6.4 Zero-Cost Abstractions vs. Manual Loops ---");

    let a = [1, 2, 3, 4];
    let b = [10, 20, 30, 40];
    println!(
        "Dot product -> manual: {}, iterator: {}",
        dot_product_manual(&a, &b),
        dot_product_iter(&a, &b)
    );

    let temps = [20, 23, 21, 25];
    println!(
        "Temperature readings {temps:?} -> deltas: {:?}",
        consecutive_deltas(&temps)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manual_and_iterator_dot_product_match() {
        let a = [2, 3, 4];
        let b = [5, 6, 7, 99];
        assert_eq!(dot_product_manual(&a, &b), 56);
        assert_eq!(dot_product_iter(&a, &b), 56);
    }

    #[test]
    fn computes_deltas_with_windows() {
        assert_eq!(consecutive_deltas(&[10, 15, 12, 20]), vec![5, -3, 8]);
        assert_eq!(consecutive_deltas(&[42]), Vec::<i32>::new());
        assert_eq!(consecutive_deltas(&[]), Vec::<i32>::new());
    }
}
