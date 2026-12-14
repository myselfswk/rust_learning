//! Lesson 2.2: References & Borrowing (`&T` and `&mut T`)
//!
//! Key takeaways:
//! 1. **Borrowing** lets a function read or mutate data *without* taking ownership.
//! 2. **Aliasing XOR Mutability** (The Golden Rule of Borrowing):
//!    - You can have **any number of immutable references (`&T`)** at the same time, OR
//!    - **Exactly one mutable reference (`&mut T`)** at a time—never both simultaneously.
//! 3. **Non-Lexical Lifetimes (NLL)**: A borrow ends at its *last use*, not necessarily at `}`.
//! 4. **No dangling references**: Rust guarantees a reference never outlives the data it points to.

pub fn run() {
    println!("\n--- 2.2 References & Borrowing ---");

    // 1. Immutable borrow (`&T`): read without taking ownership.
    let title = String::from("The Rust Book");
    let len = measure_borrowed(&title);
    println!("Borrowed '{title}' without moving it -> len: {len}");

    // 2. Multiple simultaneous immutable borrows are completely fine.
    let r1 = &title;
    let r2 = &title;
    println!("Multiple shared borrows: '{r1}' & '{r2}'");

    // 3. Mutable borrow (`&mut T`): modify data in place.
    let mut message = String::from("Hello");
    append_world(&mut message);
    println!("After mutable borrow: '{message}'");

    // 4. Non-Lexical Lifetimes (NLL) in action:
    // `read_ref` is last used in `println!`, so its borrow ends there,
    // allowing `write_ref` to mutably borrow `message` immediately after.
    let read_ref = &message;
    println!("Last read via shared ref: '{read_ref}'");

    let write_ref = &mut message;
    write_ref.push('!');
    println!("Updated via exclusive mut ref: '{write_ref}'");
}

/// Borrows `text` immutably (`&String`)—cannot modify it, does not own it.
/// (In Lesson 2.3 we'll see why `&str` is even more idiomatic than `&String`.)
#[allow(clippy::ptr_arg)]
pub fn measure_borrowed(text: &String) -> usize {
    text.len()
}

/// Borrows `text` mutably (`&mut String`) to append in place.
pub fn append_world(text: &mut String) {
    text.push_str(", World");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn borrows_without_moving() {
        let s = String::from("borrow");
        assert_eq!(measure_borrowed(&s), 6);
        assert_eq!(s, "borrow"); // Still valid!
    }

    #[test]
    fn mutates_through_mut_ref() {
        let mut s = String::from("Hi");
        append_world(&mut s);
        assert_eq!(s, "Hi, World");
    }
}
