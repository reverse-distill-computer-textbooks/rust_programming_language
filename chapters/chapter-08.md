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

## Exam practice and answers

1. **What is the difference between vector length and capacity?**

   **Answer:** Length counts actual elements; capacity is reserved space.

2. **Why does String::len differ from chars().count()?**

   **Answer:** UTF-8 uses variable-width encoding.

3. **How to count words without repeated separate lookups?**

   **Answer:** Use entry(key).or_insert(0) and increment.
