//! Lesson 5.1: Generic Functions, Structs, and Enums (`<T>`)
//!
//! Key takeaways:
//! 1. **Generics** let you write code that works over many concrete types without duplication.
//! 2. Rust uses **monomorphization**: the compiler generates specialized machine code for each
//!    concrete type used, so generics have **zero runtime overhead**.
//! 3. You can write `impl<T> MyType<T>` for all `T`, or specialized `impl MyType<f64>` for one type.
//! 4. Standard library types like `Option<T>` and `Result<T, E>` are generic enums.

/// A generic 2D point where `x` and `y` can even have different types (`T` and `U`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point<T, U> {
    pub x: T,
    pub y: U,
}

impl<T, U> Point<T, U> {
    /// Combines `self.x` with `other.y` into a new `Point<T, W>`.
    pub fn mixup<V, W>(self, other: Point<V, W>) -> Point<T, W> {
        Point {
            x: self.x,
            y: other.y,
        }
    }
}

/// Specialized `impl` block available only when both coordinates are `f64`.
impl Point<f64, f64> {
    pub fn distance_from_origin(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

/// A generic enum modeling an API response payload.
#[derive(Debug, PartialEq)]
pub enum ApiResponse<T> {
    Ok(T),
    Empty,
    Err(String),
}

impl<T> ApiResponse<T> {
    pub fn is_ok(&self) -> bool {
        matches!(self, Self::Ok(_))
    }
}

/// Generic function returning a reference to the largest item in a non-empty slice.
pub fn largest<T: PartialOrd>(items: &[T]) -> Option<&T> {
    let mut best = items.first()?;
    for item in &items[1..] {
        if item > best {
            best = item;
        }
    }
    Some(best)
}

pub fn run() {
    println!("--- 5.1 Generics (<T>) ---");

    let nums = [10, 42, 7, 99, 23];
    let words = ["rust", "cargo", "traits"];
    println!("Largest number: {:?}", largest(&nums));
    println!("Largest word: {:?}", largest(&words));

    let p1 = Point { x: 5, y: 10.4 };
    let p2 = Point { x: "hello", y: 'c' };
    let mixed = p1.mixup(p2);
    println!("Mixed point: {mixed:?}");

    let origin_dist = Point { x: 3.0_f64, y: 4.0_f64 }.distance_from_origin();
    println!("Distance of (3.0, 4.0) from origin: {origin_dist:.1}");

    let resp: ApiResponse<u32> = ApiResponse::Ok(200);
    println!("ApiResponse: {resp:?} (is_ok={})", resp.is_ok());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_largest_across_types() {
        assert_eq!(largest(&[3, 9, 1]), Some(&9));
        assert_eq!(largest(&['a', 'z', 'm']), Some(&'z'));
        assert_eq!(largest::<i32>(&[]), None);
    }

    #[test]
    fn mixes_generic_points_and_computes_distance() {
        let p = Point { x: 1, y: 2.0 }.mixup(Point { x: "a", y: true });
        assert_eq!(p, Point { x: 1, y: true });
        assert_eq!(Point { x: 3.0, y: 4.0 }.distance_from_origin(), 5.0);
    }
}
