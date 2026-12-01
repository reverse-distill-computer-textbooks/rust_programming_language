//! @title Closures, Fn / FnMut / FnOnce Hierarchy & Edition 2021 Disjoint Captures
//! @chapter Ch. 13.1 (Closures: Anonymous Functions That Capture Their Environment)
//! @editions 2018, 2021, 2024
//! @summary Contrast the three ways closures capture variables (`&T`, `&mut T`, `T`), trace `FnOnce ⊇ FnMut ⊇ Fn`, `move` closures, and Rust 2021+ disjoint field capture.
//! @order 2

use crate::outln;

/// Demonstrates `FnOnce`: called once because the closure consumes captured `buffer`.
pub fn apply_once<F, R>(f: F) -> R
where
    F: FnOnce() -> R,
{
    f()
}

/// Demonstrates `FnMut`: called repeatedly with `&mut self` mutating captured state.
pub fn repeat_mut<F: FnMut(i32) -> i32>(times: usize, mut f: F) -> Vec<i32> {
    (0..times as i32).map(|i| f(i)).collect()
}

/// Rust 2021/2024 Disjoint Closure Capturing:
/// Modifying `pair.a` inside a closure ONLY borrows `pair.a`, leaving `pair.b`
/// free for reading/borrowing outside! (In Rust 2018, the closure borrowed *all* of `pair`!)
#[derive(Debug)]
pub struct TwoFields {
    pub a: i32,
    pub b: String,
}

pub fn disjoint_field_capture_demo() -> (i32, usize) {
    let mut pair = TwoFields {
        a: 10,
        b: String::from("untouched"),
    };
    let mut bump_a = || pair.a += 5; // Captures ONLY `&mut pair.a` (2021+ edition!)
    let b_len = pair.b.len();        // Legal simultaneously because `pair.b` is NOT captured!
    bump_a();
    (pair.a, b_len)
}

/// Minimal `Option::unwrap_or_else`-equivalent showcasing lazy closure evaluation via `FnOnce`.
pub fn unwrap_or_compute<T, F: FnOnce() -> T>(opt: Option<T>, fallback: F) -> T {
    match opt {
        Some(v) => v,
        None => fallback(),
    }
}

pub fn demo() -> String {
    let mut buf = String::new();

    // 1. Immutable borrow capture -> implements Fn + FnMut + FnOnce
    let threshold = 100;
    let is_big = |n: i32| n > threshold;
    outln!(buf, "Fn borrow closure is_big(150)={}, is_big(20)={}", is_big(150), is_big(20));

    // 2. Mutable borrow capture -> implements FnMut + FnOnce (NOT Fn)
    let mut acc = 0;
    let steps = repeat_mut(4, |i| {
        acc += i + 1;
        acc
    });
    outln!(buf, "FnMut running sum: {steps:?} (final acc={acc})");

    // 3. Move/consuming capture -> implements ONLY FnOnce
    let owned = String::from("moved-into-closure");
    let moved_len = apply_once(move || {
        let s = owned; // consumes `owned`
        s.len()
    });
    outln!(buf, "FnOnce consumed moved String of len={moved_len}");

    let (a, blen) = disjoint_field_capture_demo();
    outln!(buf, "Disjoint 2021+ field capture => pair.a={a}, pair.b.len={blen}");
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fn_once_can_consume_captured_value() {
        let v = vec![1, 2, 3];
        let sum = apply_once(|| v.into_iter().sum::<i32>());
        assert_eq!(sum, 6);
    }

    #[test]
    fn fn_mut_retains_state_across_invocations() {
        let mut count = 10;
        let out = repeat_mut(3, |x| {
            count += x;
            count
        });
        assert_eq!(out, vec![10, 11, 13]);
    }

    #[test]
    fn disjoint_capture_works_cleanly() {
        assert_eq!(disjoint_field_capture_demo(), (15, 9));
        assert_eq!(unwrap_or_compute(None, || 42), 42);
        assert_eq!(unwrap_or_compute(Some(7), || panic!("must not evaluate")), 7);
    }
}
