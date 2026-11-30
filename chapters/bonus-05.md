# Bonus 5. Choosing your guarantees: ownership, sharing, and enforcement costs

**Historical scope:** First online edition, §4.8 Choosing your Guarantees.

This optional chapter restores substantive material from an earlier online Rust Book; it teaches the feature using modern Rust 2024 idioms. It is not part of the official current textbook numbering.

## A design space, not a single pointer type

A systems language must support data that has one owner, several owners, shared readers, exclusive writers, and several threads. No universal smart pointer is cheapest or most useful in every situation. Rust's wrapper types encode different choices about when checks occur and who pays their cost. The important exam skill is to classify the resource relationship first, then choose the abstraction.

| Need | Mechanism | Guarantee and cost |
|---|---|---|
| Temporary shared read access | `&T` | Borrow validity checked statically |
| Temporary exclusive access | `&mut T` | Exclusive ordinary access checked statically |
| Unique owned indirection | `Box<T>` | Heap allocation and deterministic destruction |
| Shared ownership, one thread | `Rc<T>` | Nonatomic reference counting |
| Shared ownership across threads | `Arc<T>` | Atomic reference counting |
| Replace a value through shared access | `Cell<T>` | No ordinary borrowed inner reference |
| Shared access with dynamic borrows | `RefCell<T>` | Runtime borrow enforcement |
| Synchronized exclusive mutation | `Mutex<T>` | Runtime locking and guard |
| Synchronized multiple-reader access | `RwLock<T>` | Runtime reader/writer coordination |

## Runtime borrow versus compile-time borrow

```rust
use std::cell::{Cell, RefCell};
fn main() {
    let count = Cell::new(0_u32);
    count.set(count.get() + 1);
    assert_eq!(count.get(), 1);
    let list = RefCell::new(vec![1, 2]);
    list.borrow_mut().push(3);
    let guard = list.borrow();
    assert_eq!(guard.len(), 3);
    assert!(list.try_borrow_mut().is_err());
}
```


Cell avoids handing out normal references to a mutable inner value; its get method requires Copy, while replace can work with non-Copy values. RefCell exposes guards and dynamically checks access. If a conflict is predictable from the function's interface, an ordinary mutable borrow is usually preferable.

## Combining guarantees

```rust
use std::{rc::Rc, cell::RefCell, sync::{Arc, Mutex}, thread};
fn main() {
    let ui_state = Rc::new(RefCell::new(0));
    let other_view = Rc::clone(&ui_state);
    *other_view.borrow_mut() += 1;
    assert_eq!(*ui_state.borrow(), 1);

    let shared = Arc::new(Mutex::new(0));
    let copy = Arc::clone(&shared);
    thread::spawn(move || *copy.lock().unwrap() += 1).join().unwrap();
    assert_eq!(*shared.lock().unwrap(), 1);
}
```


Arc adds thread-safe ownership, not automatic synchronization of arbitrary payloads. Mutex provides access coordination, not automatic avoidance of deadlocks or logical races. Neither is required when independent workers can own separate state or exchange messages.

**Why:** This separation allows an engineer to trade runtime checks, atomic operations, contention and API flexibility against compile-time restrictions. In performance-sensitive code, retaining a simple ownership design can be cheaper than adopting universal shared mutable state.

**When:** Start with an owned value or borrow. Escalate to reference counting only when ownership really is shared; add interior mutability or synchronization only when mutation requires it. Use profiling for performance decisions and design tests around shutdown and lock invariants.

**Comparison:** C++ offers unique_ptr, shared_ptr and lock guards; managed languages commonly use shared object references by default. Rust makes these different ownership and access policies selectable and enforces their safe composition through types, including Send and Sync. No wrapper proves the full behavior of an algorithm.

## Exam practice and answers

1. **Why is Arc<RefCell<T>> generally not shareable across threads?**

   **Answer:** Atomic reference counting does not make RefCell's borrow state synchronized.

2. **Why prefer a mutable borrow over RefCell when possible?**

   **Answer:** It provides static enforcement without dynamic borrow tracking.

3. **Is a Mutex a proof that the program is deadlock-free?**

   **Answer:** No; the locking protocol must still be designed correctly.

## Why this material disappeared from the latest edition

**Which edition removed it?** The second online edition (2017–2018 rewrite, corresponding to the first printed edition) eliminated this standalone first-edition section. It was already absent as a separate heading in the Rust 1.25 archived second-edition contents (2018).

**Why was it removed?** No separate author explanation was found. The topic was substantially reorganized into current smart-pointer and concurrency chapters, which cover the individual abstractions. This bonus restores the old comparative design perspective.

**What replaced it?** No technology replaced the entire idea. Box, Rc, Arc, Cell, RefCell and synchronization primitives remain, supplemented by newer initialization and synchronization abstractions. Current chapters 15 and 16 are the primary replacements in the introductory sequence.

**Sources:** [Historical section](https://web.mit.edu/rust-lang_v1.25/arch/amd64_ubuntu1404/share/doc/rust/html/book/first-edition/choosing-your-guarantees.html) · [Cell](https://doc.rust-lang.org/std/cell/struct.Cell.html) · [Current smart pointers](https://doc.rust-lang.org/book/ch15-00-smart-pointers.html) · [Current concurrency](https://doc.rust-lang.org/book/ch16-00-concurrency.html) · [Second-edition contents](https://web.mit.edu/rust-lang_v1.25/arch/amd64_ubuntu1404/share/doc/rust/html/book/second-edition/index.html) · [Current Book](https://doc.rust-lang.org/stable/book/).
