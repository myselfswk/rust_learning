//! Lesson 6.2: The `Iterator` Trait & Lazy Evaluation
//!
//! Key takeaways:
//! 1. Every iterator implements `std::iter::Iterator`, which only requires `type Item`
//!    and `fn next(&mut self) -> Option<Self::Item>`.
//! 2. Three standard ways to iterate a collection:
//!    - `.iter()`: yields `&T` (shared borrow)
//!    - `.iter_mut()`: yields `&mut T` (mutable borrow)
//!    - `.into_iter()`: yields `T` (takes ownership)
//! 3. **Lazy evaluation**: Iterator adaptors (like `.map()`) do *nothing* until a
//!    consuming adaptor (like `.collect()`, `.sum()`, or `.count()`) drives `.next()`.

/// Custom iterator that counts down from `current` to `1`.
pub struct Countdown {
    current: u32,
}

impl Countdown {
    pub fn new(start: u32) -> Self {
        Self { current: start }
    }
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current == 0 {
            return None;
        }
        let value = self.current;
        self.current -= 1;
        Some(value)
    }
}

pub fn run() {
    println!("\n--- 6.2 The Iterator Trait & Lazy Evaluation ---");

    // 1. Custom `Iterator` implementation
    let launch: Vec<u32> = Countdown::new(5).collect();
    println!("Countdown(5) collected: {launch:?}");

    // 2. `.iter()`, `.iter_mut()`, and `.into_iter()`
    let mut nums = vec![1, 2, 3];
    for n in nums.iter_mut() {
        *n *= 10;
    }
    println!("After .iter_mut(): {nums:?}");

    // 3. Lazy evaluation demonstration:
    // Nothing executes until `.collect()` consumes the iterator.
    let mut evaluated = 0;
    let doubled: Vec<i32> = [1, 2, 3]
        .iter()
        .map(|&x| {
            evaluated += 1;
            x * 2
        })
        .take(2)
        .collect();
    println!("Lazy .take(2) result: {doubled:?} (closure ran only {evaluated} times)");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_countdown_yields_descending_values() {
        let items: Vec<u32> = Countdown::new(3).collect();
        assert_eq!(items, vec![3, 2, 1]);
        assert_eq!(Countdown::new(0).next(), None);
    }

    #[test]
    fn lazy_iterator_only_evaluates_consumed_items() {
        let mut calls = 0;
        let first_two: Vec<i32> = [10, 20, 30, 40]
            .iter()
            .map(|&x| {
                calls += 1;
                x + 1
            })
            .take(2)
            .collect();

        assert_eq!(first_two, vec![11, 21]);
        assert_eq!(calls, 2);
    }
}
