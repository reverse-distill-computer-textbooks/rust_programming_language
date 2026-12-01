//! @title Extensible Concurrency: Send and Sync Marker Traits
//! @chapter Ch. 16.4 (Extensible Concurrency with the Send and Sync Traits)
//! @editions 2018, 2021, 2024
//! @summary Formalize the `Send` (ownership transfer) and `Sync` (shared reference access: `T: Sync ⇔ &T: Send`) marker traits and why Rc/RefCell vs Arc/Mutex differ.
//! @order 2

use crate::outln;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Arc, Mutex, RwLock};

/// Compile-time helper asserting both `Send` and `Sync` bounds in zero runtime instructions.
pub fn assert_send<T: Send>() {}
pub fn assert_sync<T: Sync>() {}

/// Struct composed entirely of `Send + Sync` fields is AUTOMATICALLY `Send + Sync`.
#[derive(Debug, Clone)]
pub struct ThreadSafePacket {
    pub id: u64,
    pub payload: String,
    pub shared_flag: Arc<Mutex<bool>>,
}

/// Struct containing `Rc<T>` is automatically `!Send` and `!Sync` (compile-time prevention of refcount races!).
#[derive(Debug)]
pub struct SingleThreadOnly {
    pub handle: Rc<RefCell<Vec<i32>>>,
}

/// Summary table classifying standard library concurrency marker properties.
pub fn marker_classification() -> Vec<(&'static str, bool, bool)> {
    vec![
        ("i32 / String / Vec<u8>", true, true),
        ("Arc<Mutex<T>> (for T: Send)", true, true),
        ("Arc<RwLock<T>> (for T: Send+Sync)", true, true),
        ("Mutex<T> (for T: Send)", true, true),
        ("Cell<T> / RefCell<T>", true, false), // Send if T: Send, NEVER Sync!
        ("Rc<T>", false, false),               // Neither Send nor Sync!
        ("*const T / *mut T", false, false),   // Raw pointers opt out of Send & Sync
    ]
}

pub fn demo() -> String {
    let mut buf = String::new();
    // Compile-time proofs! If any bound failed, compilation would abort right here:
    assert_send::<ThreadSafePacket>();
    assert_sync::<ThreadSafePacket>();
    assert_send::<Arc<Mutex<i32>>>();
    assert_sync::<Arc<RwLock<String>>>();
    assert_send::<RefCell<i32>>(); // Notice RefCell IS Send (`&mut` / owned move is safe!), just NOT Sync!
    let _st = SingleThreadOnly { handle: Rc::new(RefCell::new(vec![1])) };

    outln!(buf, "Compile-time marker proofs passed (`ThreadSafePacket: Send + Sync`).");
    for (ty, is_send, is_sync) in marker_classification() {
        outln!(buf, "  {ty:<36} | Send={is_send:<5} | Sync={is_sync}");
    }
    let _ = Cell::new(0);
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marker_bounds_verified_at_compile_time() {
        assert_send::<i32>();
        assert_sync::<i32>();
        assert_send::<Mutex<Vec<u8>>>();
        assert_sync::<Mutex<Vec<u8>>>();
        assert_send::<ThreadSafePacket>();
        assert_sync::<ThreadSafePacket>();
        assert_send::<RefCell<i32>>();
    }
}
