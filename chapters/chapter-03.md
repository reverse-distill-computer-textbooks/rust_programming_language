# 3. Common Programming Concepts

**Study goal:** explain the underlying mechanisms, predict program behavior, and implement small solutions without relying on memorized syntax. Examples marked `rust` are standalone; `rust,ignore` indicates a fragment or external setup.

## 3.1 Variables and Mutability

Bindings are immutable by default. mut permits assigning a new value of the same type. Shadowing declares a new binding, potentially a different type. A constant needs a type and a compile-time evaluable initializer. Block scope controls visibility. Shadowing is not mutation and does not change an earlier binding's value.

```rust
const LIMIT: usize = 16;
fn main() {
    let mut count = 2;
    count += 1;
    let count = count.to_string();
    assert_eq!(count, "3");
    assert_eq!(LIMIT, 16);
}
```

## 3.2 Data Types

Scalars include signed and unsigned integers, floats, bool and char. usize is pointer-width and used for indexing. char is a Unicode scalar value, not necessarily a displayed grapheme. Tuples group heterogeneous types; arrays store a fixed number of homogeneous elements. Integer overflow generally panics in debug and wraps in default release builds; checked_add and wrapping_add express intent. Indexing performs bounds checks.

```rust
fn main() {
    let pair: (i32, bool) = (8, true);
    let samples = [3_u8; 4];
    let (x, valid) = pair;
    assert!(valid && x == 8);
    assert_eq!(samples[2], 3);
    assert_eq!(255_u8.checked_add(1), None);
}
```

## 3.3 Functions

Parameters require type annotations; return types follow -&gt;. Expressions produce values; statements ordinarily do not produce a usable value. A block's last expression without a semicolon is its result. Adding a semicolon changes that result to unit (). return exits early. Rust has no general implicit numeric conversions.

```rust
fn clamp_low(x: i32) -> i32 {
    if x < 0 { return 0; }
    x
}
fn main() {
    let y = { let x = 7; x * 2 };
    assert_eq!(clamp_low(-4), 0);
    assert_eq!(y, 14);
}
```

## 3.4 Comments

// begins a line comment, /* ... */ is a nestable block comment, /// documents the next item, and //! documents the enclosing module or crate. Good comments explain why and state invariants rather than restating obvious operations. rustdoc renders documentation and can execute examples as doctests.

```rust
/// Converts a positive page number to a zero-based index.
fn index(page: usize) -> Option<usize> { page.checked_sub(1) }
fn main() { assert_eq!(index(1), Some(0)); }
```

## 3.5 Control Flow

if needs a bool; branches must have compatible result types when used as an expression. loop can yield a value through break; while tests before each iteration. for uses IntoIterator and avoids manual index management. 0..n excludes n; 0..=n includes it. Labels let a break target an outer loop.

```rust
fn main() {
    let mut n = 0;
    let answer = loop {
        n += 1;
        if n == 4 { break n * 2; }
    };
    let sum: i32 = (1..=4).sum();
    assert_eq!((answer, sum), (8, 10));
}
```

## Exam practice and answers

1. **Why does x; fail as the final line of an i32 function?**

   **Answer:** Its block returns ().

2. **How many elements in [5; 8]?**

   **Answer:** Eight.

3. **Does if 1 compile?**

   **Answer:** No: the condition must be bool.
