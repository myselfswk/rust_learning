//! Lesson 6.1: Closures & Capture Traits (`Fn`, `FnMut`, `FnOnce`)
//!
//! Key takeaways:
//! 1. **Closures** (`|x| x + 1`) are anonymous functions that can capture variables from
//!    their enclosing scope.
//! 2. Rust infers the least-restrictive capture mode automatically:
//!    - `Fn`: borrows captured variables immutably (can be called many times).
//!    - `FnMut`: borrows captured variables mutably (can mutate state across calls).
//!    - `FnOnce`: takes ownership of captured variables (can only be called once).
//! 3. Use `move |...|` to force a closure to take ownership of captured values (common
//!    when returning closures or spawning threads).

/// Accepts an `Fn` closure (immutable capture, callable repeatedly).
pub fn apply_twice<F>(value: i32, f: F) -> i32
where
    F: Fn(i32) -> i32,
{
    f(f(value))
}

/// Accepts an `FnMut` closure that can mutate its captured environment on each call.
pub fn repeat_action<F>(times: usize, mut action: F)
where
    F: FnMut(usize),
{
    for step in 0..times {
        action(step);
    }
}

/// Accepts an `FnOnce` closure that consumes a captured value when invoked.
pub fn run_once<F, R>(task: F) -> R
where
    F: FnOnce() -> R,
{
    task()
}

pub fn run() {
    println!("--- 6.1 Closures & Capture Traits (Fn, FnMut, FnOnce) ---");

    // 1. `Fn`: captures `offset` by immutable reference
    let offset = 10;
    let add_offset = |x| x + offset;
    println!("apply_twice(5, |x| x + 10) = {}", apply_twice(5, add_offset));

    // 2. `FnMut`: captures `log` by mutable reference
    let mut log = Vec::new();
    repeat_action(3, |step| {
        log.push(format!("step-{step}"));
    });
    println!("FnMut captured log: {log:?}");

    // 3. `FnOnce` + `move`: consumes `owned_name`
    let owned_name = String::from("Rustacean");
    let greeting = run_once(move || format!("Welcome, {owned_name}!"));
    // `owned_name` was moved into the closure and consumed.
    println!("FnOnce result: {greeting}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invokes_fn_fnmut_and_fnonce() {
        let factor = 2;
        assert_eq!(apply_twice(3, |n| n * factor), 12);

        let mut total = 0;
        repeat_action(4, |i| total += i);
        assert_eq!(total, 6); // 0 + 1 + 2 + 3

        let s = String::from("done");
        let moved = run_once(move || s.len());
        assert_eq!(moved, 4);
    }
}
