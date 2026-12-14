//! Lesson 8.4: Safe Abstractions over `unsafe` Rust
//!
//! Key takeaways:
//! 1. `unsafe { ... }` does **not** turn off the borrow checker; it only unlocks 5 abilities:
//!    - Dereferencing raw pointers (`*const T`, `*mut T`)
//!    - Calling `unsafe fn` (e.g., FFI / C bindings or low-level std intrinsics)
//!    - Accessing or modifying `static mut`
//!    - Implementing an `unsafe trait` (e.g., `Send`, `Sync`)
//!    - Accessing fields of a `union`
//! 2. **Best practice**: Keep `unsafe` blocks tiny, validate all invariants *before*
//!    entering `unsafe`, document why it is sound with `// SAFETY:`, and expose a
//!    **100% safe** public API.

use std::slice;

/// Safely splits a mutable slice into two disjoint mutable slices at `mid`.
///
/// Returns `None` if `mid > values.len()` instead of causing undefined behavior.
/// (This is the same pattern `slice::split_at_mut` in `std` uses!)
pub fn safe_split_at_mut<T>(values: &mut [T], mid: usize) -> Option<(&mut [T], &mut [T])> {
    let len = values.len();
    if mid > len {
        return None;
    }

    let ptr = values.as_mut_ptr();

    // SAFETY:
    // 1. `mid <= len`, so both `[0..mid)` and `[mid..len)` lie within `values`'s allocation.
    // 2. The two slices are strictly non-overlapping, preserving Rust's aliasing XOR mutability rule.
    // 3. Both returned lifetimes are tied to `&mut [T]` (`values`), preventing dangling pointers.
    unsafe {
        let left = slice::from_raw_parts_mut(ptr, mid);
        let right = slice::from_raw_parts_mut(ptr.add(mid), len - mid);
        Some((left, right))
    }
}

pub fn run() {
    println!("\n--- 8.4 Safe Abstractions over unsafe Rust ---");

    let mut data = [10, 20, 30, 40, 50];
    if let Some((left, right)) = safe_split_at_mut(&mut data, 2) {
        left[0] += 1;
        right[0] += 5;
    }
    println!("After safe_split_at_mut(&mut data, 2): {data:?}");
    println!("Out-of-bounds split returns: {:?}", safe_split_at_mut(&mut data, 99));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_mut_slice_safely_and_rejects_out_of_bounds() {
        let mut nums = [1, 2, 3, 4];
        let (left, right) = safe_split_at_mut(&mut nums, 2).expect("valid midpoint");
        left[1] = 20;
        right[0] = 30;
        assert_eq!(nums, [1, 20, 30, 4]);

        assert!(safe_split_at_mut(&mut nums, 5).is_none());
    }
}
