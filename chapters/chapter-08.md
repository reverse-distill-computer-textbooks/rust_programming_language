# 8. Common Collections

**Study goal:** explain the mechanisms, trace examples, and predict errors. Blocks marked `rust` are standalone; `rust,ignore` requires setup or is a fragment.

## 8.1 Storing Lists of Values with Vectors

Vec&lt;T&gt; owns a growable contiguous buffer. Length counts initialized elements; capacity counts elements that fit without reallocating. push can invalidate element addresses, so a live reference into the vector conflicts with mutation. Indexing panics when invalid, while get returns Option&lt;&T&gt;. Iterating over &v borrows, &mut v permits modifying elements, and v consumes the vector. All elements share one type; use an enum for different payloads.

```rust
fn main() {
    let mut v = vec![2, 4, 6];
    v.push(8);
    for x in &mut v { *x += 1; }
    assert_eq!(v.get(2), Some(&7));
    assert_eq!(v.get(9), None);
}
```

**Why this feature exists.** A vector is the standard growable contiguous sequence because applications rarely know their final element count at compile time. It separates logical length from allocated capacity and retains the element type, so the compiler knows how to move, drop, and access elements. Contiguous storage generally favors cache locality. Reallocation is permitted when the current capacity cannot accommodate growth; a borrow into that storage must therefore restrict operations that could invalidate it.

**When to use it.** Use `Vec<T>` for ordered collections with runtime-variable length, append-heavy workloads, and contiguous data processing. Use arrays for compile-time-fixed sizes, slices for non-owning views, `VecDeque` for efficient operations at both ends, and maps when access is keyed rather than positional. Reserve capacity if the expected length is known and allocation cost matters. Choose indexing when bounds are established by an invariant and `get` when an invalid index is a normal possibility. Do not retain a reference into a vector across a potentially reallocating push.

**How Rust compares with earlier languages.** C uses manually resized arrays, often with `realloc`, and callers must keep length, capacity, and pointers consistent. C++ `std::vector` provides a comparable owning abstraction but iterator invalidation remains a common source of errors. Java `ArrayList` and Python lists provide growable collections of references or boxed values in typical implementations; Rust can store primitive values directly in contiguous memory. Its borrow checker prevents many invalidated references rather than merely documenting the conditions under which they become invalid.

## 8.2 Storing UTF-8 Encoded Text with Strings

String owns growable UTF-8 data; &str borrows text. len counts bytes, chars iterates Unicode scalar values, and grapheme clusters may require a library. Rust disallows integer string indexing because Unicode characters vary in byte length. push appends a char; push_str appends a slice. The + operator consumes the left String and borrows the right text. format! is convenient for multiple values. get on a string range returns None for invalid byte boundaries instead of panicking.

```rust
fn main() {
    let mut s = String::from("é"); s.push_str("!");
    assert_eq!(s.len(), 3);
    assert_eq!(s.chars().count(), 2);
    assert_eq!(s.get(..1), None);
    assert_eq!(format!("{s} done"), "é! done");
}
```

**Why this feature exists.** Text is not merely a list of independently indexable characters. Unicode code points occupy different numbers of UTF-8 bytes, and a visible grapheme may comprise several code points. Rust requires `String` and `str` to contain valid UTF-8, so operations on them can rely on that invariant. Ownership and view types also separate the growable allocated representation from a borrowed read-only range.

**When to use it.** Accept `&str` when reading text, use `String` when constructing or storing owned text, and use `Vec<u8>` or `&[u8]` for arbitrary bytes. Use `bytes()` for byte protocols, `chars()` for Unicode scalar values, and a grapheme segmentation library for human-facing cursor or character-count behavior. Use `get` to validate proposed byte ranges. Repeatedly locating the nth character may require a scan; choose a representation according to the algorithm rather than forcing integer indexing.

**How Rust compares with earlier languages.** C strings are conventionally NUL-terminated byte arrays with no built-in encoding or bounds guarantee. C++ `std::string` is an owning byte sequence and does not itself require UTF-8. Java strings have UTF-16-oriented indexing, while Python's `str` abstracts Unicode code points. Rust makes the encoding invariant explicit, refuses ambiguous integer indexing, and ties borrowed string slices to the lifetime of their owner. This trades some convenience for predictable memory representation and fewer invalid string boundaries.

## 8.3 Storing Keys with Associated Values in Hash Maps

HashMap&lt;K,V&gt; associates unique keys with values using hashing and equality. Lookup is expected constant time under usual assumptions; traversal order is unspecified. Inserting owned non-Copy keys or values moves them into the map. Inserting an existing key replaces its value. entry allows conditional initialization and mutation in one lookup. Borrowed key lookup often avoids allocation. Hash and Eq implementations must agree.

```rust
use std::collections::HashMap;
fn main() {
    let mut counts = HashMap::new();
    for word in "red blue red".split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    assert_eq!(counts.get("red"), Some(&2));
}
```

**Why this feature exists.** A hash map represents an association rather than a position. Hashing narrows the possible locations of a key and equality confirms a match. A key must remain logically stable while stored: otherwise its hash and equality could become inconsistent with the location chosen at insertion. The entry API exists to represent the choice between occupied and vacant entries in a single operation, avoiding a separate lookup followed by insertion.

**When to use it.** Choose `HashMap` for fast lookup by key when sorted order is unnecessary. Use `BTreeMap` for ordered iteration and range queries, a `Vec` for dense integer indexing, or a `HashSet` when only membership matters. Use `entry` for counting, caching and conditional initialization. Prefer borrowed lookups where possible to avoid allocating a temporary owned key. Never write tests that depend on hash map iteration order; sort results if the output requires a stable order.

**How Rust compares with earlier languages.** C programmers often choose an external hash-table library or implement allocation and collision management themselves. C++ unordered maps, Java HashMap and Python dictionaries offer similar key/value facilities; Python dictionaries also preserve insertion order. Rust's map integrates ownership, generic types, `Hash` and `Eq` trait contracts, and borrowing, so a lookup can return a safe reference without copying a value or allowing mutation that would invalidate that reference.

## Exam practice and answers

1. **What is the difference between vector length and capacity?**

   **Answer:** Length counts actual elements; capacity is reserved space.

2. **Why does String::len differ from chars().count()?**

   **Answer:** UTF-8 uses variable-width encoding.

3. **How to count words without repeated separate lookups?**

   **Answer:** Use entry(key).or_insert(0) and increment.
