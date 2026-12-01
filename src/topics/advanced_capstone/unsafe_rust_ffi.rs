//! @title Unsafe Rust: Five Superpowers & Safe Abstraction Invariants
//! @chapter Ch. 19.1 (2018/2021) / Ch. 20.1 (3rd Ed. 2024: Unsafe Rust)
//! @editions 2018, 2021, 2024
//! @summary Examine raw pointers (`*const T`/`*mut T`), safe wrappers over `unsafe` (`split_at_mut`), `unsafe fn` / `unsafe trait`, mutable statics, and Rust 2024 unsafe tightening.
//! @order 2

use crate::outln;
use std::slice;

/// Classic Ch. 19.1 / 20.1 safe abstraction built cleanly atop an `unsafe` block:
/// `split_at_mut_custom` splits one `&mut [T]` into two non-overlapping `&mut [T]` slices.
/// Safe Rust alone cannot prove disjointness, so we verify `mid <= len` first and uphold the invariant!
pub fn split_at_mut_custom<T>(values: &mut [T], mid: usize) -> (&mut [T], &mut [T]) {
    let len = values.len();
    assert!(mid <= len, "split index {mid} out of bounds for len {len}");
    let ptr = values.as_mut_ptr();

    // SAFETY:
    // 1. `ptr` comes from valid mutable slice `values` of length `len`.
    // 2. `mid <= len`, so `[0..mid)` and `[mid..len)` lie inside the same allocated object
    //    and are completely non-overlapping!
    unsafe {
        (
            slice::from_raw_parts_mut(ptr, mid),
            slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}

/// Pure-Rust illustration of calling an `unsafe fn` inside an explicit `unsafe` block.
///
/// # Safety
/// Caller must ensure `p` points to an initialized, properly aligned `i32` for the call duration.
pub unsafe fn read_plus_offset(p: *const i32, delta: i32) -> i32 {
    // Note: Under Rust 2024 (`unsafe_op_in_unsafe_fn`), `unsafe fn` bodies NO LONGER
    // silently allow unsafe operations without an explicit `unsafe { ... }` block!
    unsafe { *p + delta }
}

pub fn demo() -> String {
    let mut buf = String::new();
    let mut num = 5i32;
    let r1 = &raw const num; // Rust 1.82+ safe raw borrow syntax (avoids creating intermediate `&num`!)
    let r2 = &raw mut num;
    // Notice creating raw pointers `r1` & `r2` simultaneously is SAFE; ONLY dereferencing is `unsafe`!
    let val = unsafe {
        *r2 += 10;
        *r1
    };
    outln!(buf, "Raw pointers aliasing `num` updated via *r2 => *r1 = {val}");

    let mut data = [1, 2, 3, 4, 5, 6];
    let (left, right) = split_at_mut_custom(&mut data, 3);
    left[0] = 100;
    right[2] = 600;
    outln!(buf, "Safe wrapper split_at_mut_custom => {data:?}");

    let added = unsafe { read_plus_offset(data.as_ptr(), 7) };
    outln!(buf, "unsafe fn read_plus_offset(data[0], 7) = {added}");
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_split_at_mut_modifies_both_halves() {
        let mut arr = [10, 20, 30, 40];
        let (a, b) = split_at_mut_custom(&mut arr, 2);
        a[1] += 1;
        b[0] += 2;
        assert_eq!(arr, [10, 21, 32, 40]);
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn safe_split_at_mut_rejects_bad_mid() {
        let mut arr = [1, 2];
        let _ = split_at_mut_custom(&mut arr, 5);
    }

    #[test]
    fn raw_pointer_read_works() {
        let x = 35;
        let p = &raw const x;
        assert_eq!(unsafe { read_plus_offset(p, 7) }, 42);
    }
}
