# 4. Understanding Ownership

**Study goal:** explain the underlying mechanisms, predict program behavior, and implement small solutions without relying on memorized syntax. Examples marked `rust` are standalone; `rust,ignore` indicates a fragment or external setup.

## 4.1 What Is Ownership?

Ownership ties resource cleanup to a controlling value. Moving a String transfers its handle and invalidates the source binding; the heap allocation is not duplicated. Dropping the owner releases the resource. Copy types such as i32 duplicate implicitly; clone explicitly duplicates according to the type's implementation. These rules prevent ordinary double-free and use-after-free without tracing garbage collection. Stack/heap is a useful conceptual model but placement can be optimized. A String handle conceptually stores a pointer, length and capacity.

![Moving a String](../images/ownership.svg)

```rust
fn main() {
    let a = String::from("cache");
    let b = a;
    // println!("{a}"); // E0382: moved value
    let c = b.clone();
    assert_eq!(b, c);
    let x = 8;
    let y = x;
    assert_eq!(x + y, 16);
}
```

**Why this feature exists.** Ownership addresses a core problem of native systems software: someone must know when a resource can be destroyed, and nobody may use it afterward. C makes this a programmer convention (`malloc`/`free`); many managed languages make memory reclamation a runtime service. Rust instead associates destruction with ownership and checks transfers statically. This also applies to files, sockets, locks and other resources with destructors, not just heap bytes. Moves are ordinarily cheap transfers of a representation, not deep copies; exact optimizations and layout are not language promises.

**When to use it.** Accept owned `String`, `Vec<T>`, or a custom resource type when your function must store it, pass it elsewhere, or consume it. Take `&str` or `&T` if you only inspect it; use `&mut T` when you must edit the caller's value. Clone when you truly need two independent logical values, or use shared ownership when several independent lifetimes must keep a resource alive. Do not clone every time the borrow checker complains: first decide who should own the data.

**How Rust compares with earlier languages.** Modern C++ RAII and move semantics are Rust's closest mainstream predecessors: `std::unique_ptr` expresses exclusive ownership and destructors release resources deterministically. C++ still permits general dangling pointers and continued use of many moved-from objects. Rust normally rejects use of a moved non-Copy binding and tracks ordinary borrowed references. Java and Python use managed object references and garbage collection or reference counting; Rust's ownership system avoids a mandatory tracing collector and makes many invalid memory relationships compile-time errors. It does not prevent leaks, deadlocks, or every logical bug.

## 4.2 References and Borrowing

Borrowing permits access without moving ownership. &T grants shared access, &mut T exclusive access. Overlapping live mutable and shared borrows conflict. Disjoint fields can sometimes be borrowed separately. Non-lexical lifetimes often end a borrow after its last use, not at the closing brace. References must never outlive referents. A mutable reference can be reborrowed, temporarily suspending the original. Interior mutability is a controlled exception to usual shared-reference mutation.

![Borrowing rules](../images/borrowing.svg)

```rust
fn length(s: &str) -> usize { s.len() }
fn append(s: &mut String) { s.push('!'); }
fn main() {
    let mut word = String::from("rust");
    let r = &word;
    assert_eq!(length(r), 4); // last use of r
    append(&mut word);
    assert_eq!(word, "rust!");
}
```

**Why this feature exists.** Borrowing is the solution to an apparent problem introduced by ownership: if every function had to take an owned value, inspecting data would repeatedly transfer ownership or require costly clones. A shared borrow gives access without owning the resource; an exclusive borrow permits mutation without overlapping access. This is often described as aliasing XOR mutability for ordinary references, with controlled exceptions such as interior mutability. It helps avoid iterator invalidation and data races, while giving the compiler useful guarantees for optimization.

**When to use it.** Use `&T` for read-only API inputs and `&mut T` for in-place transformations. Prefer a small borrow scope and return owned data when the result needs to outlive the source. If you need mutable access to separate vector regions, use safe splitting APIs such as `split_at_mut`; the compiler does not generally prove arbitrary runtime indices are distinct. When the design requires mutation through shared ownership, consider `Cell`, `RefCell`, `Mutex`, or atomics based on the concurrency requirements, not raw pointers as the first resort.

**How Rust compares with earlier languages.** C++ references and `const` references are similar in syntax but generally do not enforce a global lifetime or exclusivity discipline. Java `final` references do not prevent aliasing or mutation of the referenced object. Rust's borrow checker rejects references that may outlive an owner and conflicting ordinary borrows before execution. The trade-off is that some genuinely valid designs need restructuring or safe abstractions to make the guarantee visible to the compiler.

## 4.3 The Slice Type

A slice borrows contiguous elements and conceptually stores a pointer and length. &str views UTF-8 text; &[T] views arrays or vector elements. Bounds must be in range; string bounds must be at UTF-8 code-point boundaries. Returning a slice ties the result to input validity, unlike a separate index that might become stale. Prefer &str over &String for text-reading interfaces because it accepts more callers.

```rust
fn prefix(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}
fn main() {
    let text = String::from("hello world");
    assert_eq!(prefix(&text), "hello");
    let values = [10, 20, 30];
    assert_eq!(&values[1..], &[20, 30]);
}
```

**Why this feature exists.** Slices let a callee operate on a region without owning the allocation and without losing its bounds. A pointer by itself says where memory begins, but not how much may be accessed; a slice combines those facts and carries borrow constraints. For text, the `str` type also promises valid UTF-8. Returning a slice is a compact way to keep the result connected to the data it describes.

**When to use it.** Choose `&[T]` for functions that read contiguous sequences, since arrays, vectors and other buffers can all supply slices. Use `&mut [T]` to update a region without changing collection length. Choose `&str` for text input instead of unnecessarily requiring `String`. Return owned buffers if the caller must retain results after input destruction or independent mutation. For binary data, use byte slices rather than pretending arbitrary bytes are Unicode.

**How Rust compares with earlier languages.** C arrays frequently decay to pointers, so APIs often take a separate pointer and length, and callers must uphold their relationship. C++ `std::span` and `std::string_view` package a pointer and size but do not generally prevent dangling views. Python slices often allocate new containers or strings; `memoryview` provides a non-owning alternative. Rust slices combine bounds-aware views, static lifetimes and ordinary borrowing rules, enabling cheap subranges without exposing unsafe pointer arithmetic.

## Exam practice and answers

1. **Why does let b = a invalidate a for String but not i32?**

   **Answer:** String is not Copy; i32 is.

2. **Can a vector be pushed while an element reference will be used afterward?**

   **Answer:** No; it conflicts with the borrow and may reallocate.

3. **Why can &s[0..1] panic for é?**

   **Answer:** Byte 1 lies within a multibyte code point.

4. **Fix a function returning a reference to a local String.**

   **Answer:** Return the owned String or borrow caller-provided data.
