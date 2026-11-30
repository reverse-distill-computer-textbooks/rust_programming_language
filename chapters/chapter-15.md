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

## Exam practice and answers

1. **Why use Box in a recursive enum?**

   **Answer:** Indirection gives a finite representation.

2. **Does Rc::clone duplicate the payload?**

   **Answer:** No, it increments the strong count.

3. **What happens with overlapping RefCell mutable borrows?**

   **Answer:** borrow_mut panics; try_borrow_mut returns Err.

4. **Why are weak parent links useful?**

   **Answer:** They avoid strong reference cycles.
