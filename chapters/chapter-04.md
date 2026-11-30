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

## Exam practice and answers

1. **Why does let b = a invalidate a for String but not i32?**

   **Answer:** String is not Copy; i32 is.

2. **Can a vector be pushed while an element reference will be used afterward?**

   **Answer:** No; it conflicts with the borrow and may reallocate.

3. **Why can &s[0..1] panic for é?**

   **Answer:** Byte 1 lies within a multibyte code point.

4. **Fix a function returning a reference to a local String.**

   **Answer:** Return the owned String or borrow caller-provided data.
