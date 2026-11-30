# 15. Smart Pointers

**Study goal:** explain the mechanisms, trace examples, and predict errors. Blocks marked `rust` are standalone; `rust,ignore` requires external setup or is a fragment.

## 15.1 Using Box&lt;T&gt; to Point to Data on the Heap

Box&lt;T&gt; uniquely owns a heap allocation and frees it on drop. Moving the box moves its handle, not the underlying allocation. Boxes make recursive data structures finite-sized: each recursive link is an indirection rather than an inline copy of the entire type. Use Box for ownership and stable allocation, not merely to borrow a value. A box can also contain dynamically sized data, such as a trait object or slice.

```rust
enum List { Node(i32, Box<List>), End }
fn sum(list: &List) -> i32 {
    match list { List::Node(n, tail) => n + sum(tail), List::End => 0 }
}
fn main() {
    let list = List::Node(3, Box::new(List::Node(4, Box::new(List::End))));
    assert_eq!(sum(&list), 7);
}
```

**Why this feature exists.** Recursive data types and dynamically sized values need an indirection because an inline value must have a known finite representation. `Box<T>` provides unique ownership of heap storage, and its destructor releases the allocation. The pointer representation has a known size even when the pointed-to type is recursively defined. Boxing also lets an owned value be moved between contexts without moving the contents of its allocation.

**When to use it.** Use `Box` for recursive lists and trees, large values whose movement would otherwise be expensive, and uniquely owned trait objects. Prefer storing an ordinary small value inline when allocation and indirection add no benefit. Choose `&T` if you only need to borrow, `Rc` if several single-threaded owners must keep the allocation alive, and `Arc` when shared ownership crosses threads. A box is not itself a guarantee that a value is immovable: use pinning when immovability is part of a safety invariant.

**How Rust compares with earlier languages.** C uses explicit allocation and release, and C++ offers `std::unique_ptr` with deterministic destruction. Rust's box is closely related to a unique pointer, but moves and borrows participate in the same compiler-enforced rules as ordinary values. Java and Python commonly allocate objects through managed references; Rust makes heap allocation and ownership a deliberate choice, while still offering safe abstractions over native storage.

## 15.2 Treating Smart Pointers Like Regular References

Deref defines a target type and a method returning a reference to it. The unary * operator and deref coercion allow smart pointers to behave like references when appropriate. Rust can repeatedly coerce &String to &str or &Box&lt;T&gt; to &T. DerefMut permits mutable dereferencing when the receiver provides mutable access. Implement Deref for pointer-like types; arbitrary implicit conversions can make APIs confusing.

```rust
use std::ops::Deref;
struct Wrapper<T>(T);
impl<T> Deref for Wrapper<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
fn size(s: &str) -> usize { s.len() }
fn main() {
    let w = Wrapper(String::from("rust"));
    assert_eq!(size(&w), 4);
}
```

**Why this feature exists.** Smart pointers need to expose access to the value they manage. `Deref` defines how a pointer-like abstraction provides a shared reference to its target; `DerefMut` supplies a mutable reference when appropriate. Deref coercions make common APIs ergonomic, for example by allowing a borrowed owned string to be used where a string slice is expected. The compiler can apply these conversions in appropriate contexts without cloning the target.

**When to use it.** Implement `Deref` only when a type genuinely behaves like a transparent pointer or wrapper and users will reasonably expect target methods to be available. Prefer explicit conversion methods or `AsRef` for ordinary domain conversions. Use `&str` and slices as parameter types when several owned or borrowed representations should be accepted. Be aware that adding target methods can create name collisions, and dereferencing does not transfer ownership of the underlying value.

**How Rust compares with earlier languages.** C++ overloads operators such as `*` and `->` for smart pointers, while managed languages often make reference access implicit. Rust exposes a trait-based mechanism for pointer ergonomics but distinguishes owned access, shared references, and exclusive references. Unlike unrestricted implicit conversions, deref coercion has specific reference-oriented rules. A smart pointer can participate in ordinary Rust borrowing without exposing raw pointer arithmetic to the caller.

## 15.3 Running Code on Cleanup with the Drop Trait

Drop is called when a value's ownership ends; Rust then drops fields automatically. It can release resources like handles or locks. Local variables normally drop in reverse declaration order. Calling an object's destructor directly is forbidden; std::mem::drop consumes the value and lets ordinary destruction occur. Drop is not guaranteed when a process aborts or ownership is leaked, so do not rely on destructors for indispensable external transactions.

```rust
struct Guard(&'static str);
impl Drop for Guard {
    fn drop(&mut self) { println!("release {}", self.0); }
}
fn main() {
    let g = Guard("resource");
    drop(g);
    println!("after release");
}
```

**Why this feature exists.** Resources often need to be released at a predictable point: file descriptors must close, locks must unlock, memory must be freed, and temporary handles may need cleanup. `Drop` attaches cleanup behavior to ownership, so it occurs when values are destroyed, including many early returns and unwinding paths. This centralizes resource management instead of requiring callers to repeat cleanup on every branch.

**When to use it.** Use `Drop` for cleanup that naturally follows the lifetime of an owned resource. Use a scoped guard to represent a held lock or temporary state; explicitly call `drop(guard)` when access should end before its normal scope ends. Provide an explicit fallible `close`, `finish`, or `flush` operation when failure needs to reach the caller: a destructor cannot return a `Result`. Avoid panicking during cleanup, especially while already unwinding. Do not assume destructors always execute in an abort, a leaked value, or process termination.

**How Rust compares with earlier languages.** C requires disciplined cleanup functions and often uses goto-based cleanup paths; C++ RAII is the direct conceptual precedent for deterministic destruction. Java try-with-resources and Python context managers similarly make cleanup explicit through scoped constructs. Rust combines RAII with ownership checking and a consistent destructor trait, so resource transfer changes who is responsible for cleanup. Garbage collection is not required for this mechanism, but Rust still permits memory and resource leaks in safe code.

## 15.4 Rc&lt;T&gt;, the Reference Counted Smart Pointer

Rc provides shared ownership on one thread. Rc::clone increments a strong count and shares the allocation; it does not deep-copy the payload. The last strong owner dropping destroys the payload. Rc alone gives shared access, not unrestricted mutation. Rc is not Send or Sync; use Arc when thread-safe reference counting is necessary.

![Shared owners and reference counts](../images/smart-pointers.svg)

```rust
use std::rc::Rc;
fn main() {
    let a = Rc::new(vec![1, 2]);
    let b = Rc::clone(&a);
    assert_eq!(Rc::strong_count(&a), 2);
    assert!(Rc::ptr_eq(&a, &b));
    drop(b);
    assert_eq!(Rc::strong_count(&a), 1);
}
```

**Why this feature exists.** Exclusive ownership is too restrictive when independent parts of a program need the same allocation and none naturally owns it for the entire duration. Reference counting lets several owning handles contribute to the allocation's lifetime: the inner value is dropped when the last strong owner disappears. Cloning a handle increases the count rather than cloning the entire payload, giving sharing a different cost model from deep duplication.

**When to use it.** Use `Rc<T>` for single-threaded graphs, immutable shared configuration, GUI models, and persistent data structures whose nodes have several owners. Prefer a plain reference when the owner already clearly outlives the consumer; reference counting otherwise adds allocation and counting overhead. Use `Weak<T>` for non-owning links. If threads must share the allocation, switch to `Arc<T>` and separately choose a synchronization strategy if the payload changes. Cloning an `Rc` does not create independent mutable data.

**How Rust compares with earlier languages.** C++ `shared_ptr` provides a similar ownership model; Python implementations such as CPython use reference counting extensively alongside cycle collection. Rust makes counting a local, opt-in abstraction rather than the universal representation of objects. Its single-threaded `Rc` avoids atomic count operations, while `Arc` uses thread-safe counting. The type system distinguishes these choices and prevents accidentally sending an `Rc` to another thread through safe APIs.

## 15.5 RefCell&lt;T&gt; and the Interior Mutability Pattern

RefCell allows mutation through shared access by enforcing borrowing at runtime rather than compile time. borrow returns a shared guard; borrow_mut returns an exclusive guard. Incompatible simultaneous borrows panic, or return errors with try_borrow and try_borrow_mut. Guards release their borrow on drop. Rc&lt;RefCell&lt;T&gt;&gt; combines single-threaded shared ownership with runtime-checked mutation. Cell works by moving or copying values rather than exposing borrowed contents.

```rust
use std::{cell::RefCell, rc::Rc};
fn main() {
    let a = Rc::new(RefCell::new(1));
    let b = Rc::clone(&a);
    *b.borrow_mut() += 2;
    let read = a.borrow();
    assert_eq!(*read, 3);
    assert!(a.try_borrow_mut().is_err());
}
```

**Why this feature exists.** Some useful interfaces need to update state even when callers hold only shared references, such as a memoization cache, mock object, or lazily initialized value. Interior mutability moves the enforcement of certain access rules into a controlled abstraction. `RefCell<T>` tracks shared and exclusive borrows dynamically and rejects conflicting ones at runtime. Its guard values maintain the borrow state until they are dropped.

**When to use it.** Use `Cell` for suitable small values that can be copied or replaced, `RefCell` for single-threaded runtime-checked borrowing, `OnceCell` for initialize-once patterns, and synchronized types such as `Mutex`, `RwLock`, or atomics for shared state across threads. Prefer ordinary `&mut` access when the compiler can enforce exclusivity statically. Keep dynamic borrow scopes short and use `try_borrow` when a conflict is a recoverable event. Remember that `Rc<RefCell<T>>` can form cycles and that nested callbacks may create surprising runtime borrow conflicts.

**How Rust compares with earlier languages.** C++ supports mutable members and const-related escape mechanisms, but ordinary pointer aliasing is not governed by Rust's borrowing discipline. Java and Python normally allow mutation through multiple object references and rely on conventions or locks for consistency. Rust's interior mutability is a deliberately bounded exception to ordinary shared-reference rules, implemented through `UnsafeCell` and safe APIs that enforce the relevant invariants. This preserves memory safety while allowing flexibility, though it can trade a compile-time rejection for a runtime panic.

## 15.6 Reference Cycles Can Leak Memory

A cycle of strong Rc links can keep strong counts positive forever, even when no external owner remains. This is a memory leak, not memory unsafety. Weak links do not contribute to the strong count and can be upgraded to Option&lt;Rc&lt;T&gt;&gt; only while the payload exists. Model a tree with strong child links and weak parent links. Design ownership graphs deliberately instead of assuming reference counting collects cycles.

```rust
use std::rc::Rc;
fn main() {
    let owner = Rc::new(7);
    let observer = Rc::downgrade(&owner);
    assert_eq!(*observer.upgrade().unwrap(), 7);
    drop(owner);
    assert!(observer.upgrade().is_none());
}
```

**Why this feature exists.** Reference counting tracks how many strong owners exist, not whether an allocation is reachable from a program root. If nodes own one another in a cycle, their counts may never fall to zero even after outside handles disappear. Weak references break ownership cycles by distinguishing a relationship that observes an object from one that keeps it alive. Upgrading a weak handle returns an optional strong owner because the object may already have been destroyed.

**When to use it.** Design graphs around clear ownership directions: a parent may strongly own its children, while children hold weak links back to the parent. Use weak observers in caches and registries whose entries should not prolong object lifetime. If graph ownership is complex or cyclic by nature, consider a central arena that owns nodes and uses identifiers for edges. Test that important destructors execute when expected; do not assume reference counts automatically collect arbitrary cyclic graphs.

**How Rust compares with earlier languages.** Tracing garbage collectors in Java can usually reclaim unreachable cycles. C++ `shared_ptr` and plain reference counting have the same cycle issue as Rust's `Rc` or `Arc`; CPython supplements counting with a cycle collector for many objects. Rust chooses explicit ownership and local resource-management mechanisms rather than requiring tracing collection. A leaked cycle is a resource-management defect, but it does not by itself violate Rust's memory-safety guarantees.

## Exam practice and answers

1. **Why use Box in a recursive enum?**

   **Answer:** Indirection gives a finite representation.

2. **Does Rc::clone duplicate the payload?**

   **Answer:** No, it increments the strong count.

3. **What happens with overlapping RefCell mutable borrows?**

   **Answer:** borrow_mut panics; try_borrow_mut returns Err.

4. **Why are weak parent links useful?**

   **Answer:** They avoid strong reference cycles.
