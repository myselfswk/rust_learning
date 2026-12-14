//! Lesson 7.1: `Box<T>` (Heap Allocation & Recursive Types)
//!
//! Key takeaways:
//! 1. `Box<T>` allocates `T` on the **heap** and keeps a single owning pointer on the stack.
//! 2. `Box<T>` implements `Deref` (use `*b` or method calls directly) and `Drop`
//!    (heap memory is freed automatically when the `Box` goes out of scope).
//! 3. **Recursive types** (like linked lists or trees) have unknown compile-time size unless
//!    broken by indirection (`Box<Self>`), which has a fixed pointer size.

/// A recursive singly-linked list using `Box<IntList>` for finite size.
#[derive(Debug, PartialEq, Eq)]
pub enum IntList {
    Cons(i32, Box<IntList>),
    Nil,
}

impl IntList {
    pub fn empty() -> Self {
        Self::Nil
    }

    pub fn prepend(self, value: i32) -> Self {
        Self::Cons(value, Box::new(self))
    }

    pub fn sum(&self) -> i32 {
        match self {
            Self::Cons(head, tail) => head + tail.sum(),
            Self::Nil => 0,
        }
    }

    pub fn len(&self) -> usize {
        match self {
            Self::Cons(_, tail) => 1 + tail.len(),
            Self::Nil => 0,
        }
    }

    pub fn is_empty(&self) -> bool {
        matches!(self, Self::Nil)
    }
}

pub fn run() {
    println!("--- 7.1 Box<T> & Recursive Types ---");

    // 1. Heap allocation with `Box::new`
    let boxed_num = Box::new(42);
    println!("Boxed value: {boxed_num} (deref: {})", *boxed_num);

    // 2. Recursive cons list
    let list = IntList::empty().prepend(30).prepend(20).prepend(10);
    println!("IntList: {list:?}");
    println!("List len: {}, sum: {}", list.len(), list.sum());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_and_sums_recursive_list() {
        let empty = IntList::empty();
        assert!(empty.is_empty());

        let list = empty.prepend(3).prepend(2).prepend(1);
        assert!(!list.is_empty());
        assert_eq!(list.len(), 3);
        assert_eq!(list.sum(), 6);
    }
}
