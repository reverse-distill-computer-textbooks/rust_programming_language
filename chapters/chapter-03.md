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

**Why this feature exists.** Default immutability reduces the amount of program state you must track while reasoning about correctness. A binding that does not change can safely be read repeatedly; `mut` signals where state evolves. Shadowing supports a pipeline from raw input to validated data without forcing unrelated stages to share a type. Constants are useful when an invariant is independent of runtime state.

**When to use it.** Start with `let`. Add `mut` only when the algorithm actually evolves a value, such as an accumulator, iterator, or state machine. Use shadowing for transformations such as a parsed number replacing a string, but use distinct names if readers need to distinguish stages. Use `const` for compile-time configuration and named mathematical values; use a normal binding for computed runtime settings. Remember that an immutable binding containing a `Cell` can still expose controlled interior mutation.

**How Rust compares with earlier languages.** C and C++ variables are mutable unless marked `const`. Java uses `final` for a non-reassignable variable but objects can still mutate. Python names can usually be rebound freely. Rust defaults to immutable bindings and integrates mutation permissions with reference aliasing. This design draws on functional languages rather than inventing immutability, but makes the default useful in native code with predictable resource lifetimes.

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

**Why this feature exists.** The type system supplies guarantees about valid values and operations. Fixed-width integers are essential for binary formats, bit fields and hardware interfaces; pointer-width sizes support memory indexing. Unicode text is not identical to a sequence of bytes, so `char` and UTF-8 strings are distinct. Arrays encode their length in the type, allowing functions to require a fixed shape.

**When to use it.** Choose explicit widths when parsing a wire format or representing a hardware register; use `usize` for sizes and indexing, and choose checked, saturating, or wrapping arithmetic according to your requirements. Use tuples for short, obvious groupings and named structs when fields need domain meaning. Use arrays for known sizes and vectors for runtime-variable lengths. Do not use `as` casually for conversions that might truncate; use `TryFrom` for fallible narrowing.

**How Rust compares with earlier languages.** C leaves the size of several integer types implementation-dependent and signed overflow can be undefined. Rust provides explicit widths, makes default overflow behavior more constrained, and bounds-checks ordinary indexing. Java has fixed-width primitives but no general native unsigned primitive family; Python integers normally grow to arbitrary precision. Rust favors explicit, machine-relevant representation while retaining static safety checks.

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

**Why this feature exists.** Expression-oriented syntax keeps computations local and composable: an `if`, `match`, or block can directly produce the result of a function rather than assigning into an intermediate mutable variable. Explicit parameter and return types make function interfaces stable boundaries for type checking and documentation, even when the implementation uses inference.

**When to use it.** Use a final expression for simple computed results and `return` for guard clauses or early exits. Prefer pure functions for transformations that are easy to test; choose references when a function need not own its input and `Result` when failure is part of its contract. If a compiler reports expected `i32` but found `()`, inspect the last semicolon before changing types.

**How Rust compares with earlier languages.** C and Java generally distinguish statement control flow from value-producing expressions, with conditional-expression exceptions. Ruby and functional languages also use implicit final-expression returns. Rust combines this style with explicit static signatures and ownership-aware parameter types. The signature can communicate not only what value is produced but whether a resource is borrowed, mutated, or consumed.

## 3.4 Comments

// begins a line comment, /* ... */ is a nestable block comment, /// documents the next item, and //! documents the enclosing module or crate. Good comments explain why and state invariants rather than restating obvious operations. rustdoc renders documentation and can execute examples as doctests.

```rust
/// Converts a positive page number to a zero-based index.
fn index(page: usize) -> Option<usize> { page.checked_sub(1) }
fn main() { assert_eq!(index(1), Some(0)); }
```

**Why this feature exists.** Rust documentation is part of the compilation and tooling workflow. A doc comment can express public contracts, usage examples, panic conditions and safety preconditions. Executable documentation examples reduce drift between a library's interface and the explanations students read. A normal comment is still useful when reasoning is local to an implementation.

**When to use it.** Use `///` on public types, methods and functions; include an example for nonobvious APIs. Use `//!` for crate-wide or module-wide orientation. Explain why a lock is acquired in a particular order, why a conversion cannot fail, or what an unsafe operation requires. Avoid comments that merely repeat the next line. For fallible APIs, describe errors; for unsafe APIs, include a `# Safety` section.

**How Rust compares with earlier languages.** Javadoc and Python docstrings similarly support documentation generation, and doctest systems exist elsewhere. Rust's rustdoc is shipped with the normal toolchain and Cargo can run embedded examples alongside tests. A doc comment is an attribute interpreted by tooling, not a runtime string attached to a function by default.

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

**Why this feature exists.** Rust treats control flow as a part of type and ownership reasoning. An `if` expression must have a coherent result type, and a loop can explicitly produce a result through `break`. Iteration abstracts traversal through `IntoIterator`, avoiding common index and termination mistakes. An exhaustive `match` (chapter 6) provides an even stronger guarantee for branching over enums.

**When to use it.** Use `for` when processing a collection or range, `while` when a condition is checked each iteration, and `loop` for a state machine that exits through a specific event. Prefer returning a loop's result instead of maintaining a separate optional accumulator when possible. When iterating a vector, decide whether you want to consume it (`for x in v`), borrow it (`for x in &v`), or mutate its elements (`for x in &mut v`).

**How Rust compares with earlier languages.** C permits integer truthiness and requires explicit loop bounds in many traversal patterns. Python also has iterable-based `for`, but its variable types and ownership are generally dynamic. Rust combines high-level traversal with static item types, explicit ownership and compile-time checking. This can rule out using a moved vector or conflicting reference during iteration, errors outside the reach of simple loop syntax alone.

## Exam practice and answers

1. **Why does x; fail as the final line of an i32 function?**

   **Answer:** Its block returns ().

2. **How many elements in [5; 8]?**

   **Answer:** Eight.

3. **Does if 1 compile?**

   **Answer:** No: the condition must be bool.
