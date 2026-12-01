//! @title References, Borrowing Rules & Non-Lexical Lifetimes (NLL)
//! @chapter Ch. 4.2 (References and Borrowing)
//! @editions 2018, 2021, 2024
//! @summary Formalize Aliasing XOR Mutability, trace Non-Lexical Lifetimes (NLL), reborrowing, and disjoint slice splitting.
//! @order 2

use crate::outln;

/// Demonstrates NLL: shared borrows `&s` end at their *last use*, allowing a subsequent `&mut s`
/// in the exact same lexical scope.
pub fn nll_borrow_handoff() -> String {
    let mut s = String::from("hello");
    let r1 = &s;
    let r2 = &s;
    let snapshot_len = r1.len() + r2.len();
    // `r1` and `r2` are NEVER used again after this line -> their NLL lifetime ends here.

    let r3 = &mut s; // Legal in Rust 2018/2021/2024 thanks to NLL!
    r3.push_str(" world");
    format!("{r3} (prior shared sum={snapshot_len})")
}

/// Demonstrates reborrowing (`&mut *r`): a function taking `&mut Vec<i32>` temporarily reborrows
/// the caller's `&mut` rather than consuming it permanently.
pub fn push_doubled(v: &mut Vec<i32>, val: i32) {
    v.push(val * 2);
}

/// Demonstrates split borrowing on disjoint fields / slices (`split_at_mut`).
pub fn swap_halves_via_split_borrows(data: &mut [i32]) {
    let mid = data.len() / 2;
    let (left, right) = data.split_at_mut(mid);
    for (l, r) in left.iter_mut().zip(right.iter_mut()) {
        std::mem::swap(l, r);
    }
}

pub fn demo() -> String {
    let mut buf = String::new();
    outln!(buf, "NLL borrow handoff: {}", nll_borrow_handoff());

    let mut nums = vec![1, 2, 3, 4];
    let mr = &mut nums;
    push_doubled(mr, 5); // automatic reborrow `&mut *mr`
    push_doubled(mr, 6); // `mr` is still usable here!
    outln!(buf, "After two reborrowed pushes: {nums:?}");

    swap_halves_via_split_borrows(&mut nums);
    outln!(buf, "After split_at_mut swap: {nums:?}");
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nll_allows_mut_after_last_shared_use() {
        assert_eq!(nll_borrow_handoff(), "hello world (prior shared sum=10)");
    }

    #[test]
    fn reborrow_keeps_mut_ref_usable() {
        let mut v = vec![1];
        let r = &mut v;
        push_doubled(r, 2);
        push_doubled(r, 3);
        assert_eq!(v, vec![1, 4, 6]);
    }

    #[test]
    fn split_at_mut_swaps_disjoint_slices() {
        let mut arr = [1, 2, 10, 20];
        swap_halves_via_split_borrows(&mut arr);
        assert_eq!(arr, [10, 20, 1, 2]);
    }
}
