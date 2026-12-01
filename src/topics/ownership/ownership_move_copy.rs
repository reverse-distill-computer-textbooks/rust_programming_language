//! @title Ownership, Stack vs Heap, Move Semantics & Copy
//! @chapter Ch. 4.1 (What Is Ownership?)
//! @editions 2018, 2021, 2024
//! @summary Master Rust's three ownership laws, move vs Copy, deep Clone, partial field moves, and deterministic RAII Drop ordering.
//! @order 1

use crate::outln;
use std::cell::RefCell;
use std::rc::Rc;

/// Custom resource recording its drop order so students can trace RAII deterministically.
#[derive(Debug)]
pub struct TrackedBuffer {
    pub label: &'static str,
    pub payload: String,
    log: Rc<RefCell<Vec<&'static str>>>,
}

impl TrackedBuffer {
    pub fn new(label: &'static str, payload: &str, log: Rc<RefCell<Vec<&'static str>>>) -> Self {
        Self {
            label,
            payload: payload.to_string(),
            log,
        }
    }
}

impl Drop for TrackedBuffer {
    fn drop(&mut self) {
        self.log.borrow_mut().push(self.label);
    }
}

/// Struct with two heap fields so we can demonstrate partial moves.
#[derive(Debug)]
pub struct Pair {
    pub first: String,
    pub second: String,
}

/// Demonstrates partial move: moving `p.first` leaves `p.second` usable, while `p` as a whole cannot be used.
pub fn partial_move_example() -> (String, String) {
    let p = Pair {
        first: String::from("stack-header-1"),
        second: String::from("stack-header-2"),
    };
    let moved_first = p.first; // moves only `first`; `p` is partially moved
    let extracted_second = p.second; // still legal! `p.second` was not moved
    (moved_first, extracted_second)
}

/// Traces deterministic LIFO drop order vs moving ownership to an outer scope.
pub fn trace_ownership_transfer() -> Vec<&'static str> {
    let log = Rc::new(RefCell::new(Vec::new()));
    let outer = TrackedBuffer::new("outer_first", "stays alive", log.clone());
    let moved_out = {
        let a = TrackedBuffer::new("inner_a", "dropped on scope exit", log.clone());
        let b = TrackedBuffer::new("inner_b", "returned by move!", log.clone());
        let _ = a.payload.len();
        b // moved out: NOT dropped at inner `}`!
    };
    let _ = (&outer, &moved_out);
    // Remaining bindings drop in reverse declaration order: `moved_out` then `outer`.
    drop(moved_out);
    drop(outer);
    let out = log.borrow().clone();
    out
}

pub fn demo() -> String {
    let mut buf = String::new();
    let s1 = String::from("hello");
    let ptr_addr = s1.as_ptr() as usize;
    let s2 = s1; // shallow stack copy (24B on 64-bit) + invalidation of `s1`
    outln!(
        buf,
        "Move String: s2={:?}, ptr=0x{:x} (same heap buffer as old s1!), size_of::<String>()={}B",
        s2,
        ptr_addr,
        std::mem::size_of::<String>()
    );
    let s3 = s2.clone();
    outln!(
        buf,
        "Clone String: s2_ptr=0x{:x} vs s3_ptr=0x{:x} (distinct heap allocations)",
        s2.as_ptr() as usize,
        s3.as_ptr() as usize
    );

    let x = 42i32; // Copy type
    let y = x;
    outln!(buf, "Copy i32: both x={x} and y={y} remain valid after assignment");

    let order = trace_ownership_transfer();
    outln!(buf, "Deterministic drop order: {order:?}");
    let (a, b) = partial_move_example();
    outln!(buf, "Partial move extracted: ({a}, {b})");
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clone_allocates_separate_heap_buffer() {
        let a = String::from("rustacean");
        let b = a.clone();
        assert_ne!(a.as_ptr(), b.as_ptr());
        assert_eq!(a, b);
    }

    #[test]
    fn moved_value_is_not_dropped_until_new_owner_exits() {
        let drops = trace_ownership_transfer();
        assert_eq!(drops, vec!["inner_a", "inner_b", "outer_first"]);
    }

    #[test]
    fn partial_move_preserves_unmoved_fields() {
        assert_eq!(
            partial_move_example(),
            ("stack-header-1".to_string(), "stack-header-2".to_string())
        );
    }
}
