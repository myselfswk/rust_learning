//! Lesson 1.2: Functions, Statements, and Expressions
//!
//! Key takeaways:
//! 1. **Statements** perform an action and end with `;` (they evaluate to `()`, the unit type).
//! 2. **Expressions** evaluate to a value and do **not** have a trailing semicolon.
//! 3. A block `{ ... }` is itself an expression whose value is its final expression.
//! 4. Functions use `-> Type` for return values; the final expression is returned implicitly.

pub fn run() {
    println!("\n--- 1.2 Functions & Expressions ---");

    let area = rectangle_area(5, 8);
    println!("Rectangle area (5 x 8): {area}");

    // A `{ ... }` block can compute a value inline and assign it directly.
    let discounted_price = {
        let base_price = 120;
        let discount = 20;
        base_price - discount // No semicolon -> this is the block's return value
    };
    println!("Discounted price from block expression: {discounted_price}");

    // Early return with `return` is idiomatic for guard clauses.
    println!("Safe divide 10 / 2 = {:?}", safe_divide(10, 2));
    println!("Safe divide 10 / 0 = {:?}", safe_divide(10, 0));
}

/// Implicit return: no `return` keyword and no semicolon on the final line.
pub fn rectangle_area(width: u32, height: u32) -> u32 {
    width * height
}

/// Early return using `return` for an edge case (division by zero).
/// Returns `Option<i32>`—we will cover `Option` deeply in Phase 3.
pub fn safe_divide(numerator: i32, denominator: i32) -> Option<i32> {
    if denominator == 0 {
        return None;
    }
    Some(numerator / denominator)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_area() {
        assert_eq!(rectangle_area(6, 7), 42);
    }

    #[test]
    fn handles_division_safely() {
        assert_eq!(safe_divide(20, 4), Some(5));
        assert_eq!(safe_divide(20, 0), None);
    }
}
