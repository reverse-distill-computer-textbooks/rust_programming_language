# Enums, Niche Optimization, Exhaustive Match, if let & let-else

*Covers Ch. 6 and Ch. 18/19 (Patterns & Refutability) across Rust 2018, 2021, and 2024 editions.*

## What It Is & Why It Exists

In C, a `union` lets you reinterpret raw bytes without tracking which variant is currently active (causing classic type-confusion bugs). Rust's `enum` is a **tagged union (Sum Type / Algebraic Data Type)**: the compiler stores a hidden discriminant tracking the active variant and refuses to let you read payload data without checking the tag first.

Why is `Option<T>` superior to `null`?
Because `Option<T>` (`Some(T)` | `None`) and `T` are **different types**! The compiler rejects calling a `T` method on an `Option<T>` until you explicitly handle the `None` case.

## Formal Rules & Niche Optimization

### Niche Optimization (Zero-Overhead `Option`)
Normally, an enum's size is `(discriminant + padding + largest variant)`. However, when a type has forbidden bit patterns ("niches" — e.g., `&T` / `Box<T>` can never be `0x0`, `bool` only uses `0`/`1`, `NonZeroU32` forbids `0`), `rustc` stores `None` using that invalid bit pattern:

```diagram
  Option<&u64> (8 bytes total — SAME size as raw &u64!)
  ┌────────────────────────────────────────────┐
  │ 0x0000000000000000  ──▶  None              │
  │ 0x00007ffc...       ──▶  Some(&u64)        │
  └────────────────────────────────────────────┘
```

Result tested in our demo: `size_of::<Option<&u64>>() == 8`, and `size_of::<Option<bool>>() == 1`!

### Exhaustive `match`, `if let`, and `let ... else` (Rust 2021+ / 3e Ch. 6.3)
- **`match` is exhaustive:** Every possible value of the scrutinee must be covered (checked statically). Catch-all patterns: `other` (binds value) vs `_` (ignores without moving).
- **Match Guards (`if cond`):** Extra boolean condition evaluated *after* pattern match; compiler does **not** count guarded arms toward exhaustiveness unless an unguarded fallback exists.
- **`@` Bindings (`x @ 1..=10`):** Test a value against a range/subpattern AND bind the matched value to `x` in the same step.
- **Refutable vs Irrefutable Patterns:**
  - `let x = 5;` and function parameters require **irrefutable** patterns (always match).
  - `if let`, `while let`, and `let ... else` accept **refutable** patterns (might fail to match).
- **`let Some(x) = opt else { return ...; };` (3rd Edition Ch. 6.3):** Binds `x` directly into the **enclosing** scope on match; the `else` block **must diverge** (`return`, `break`, `continue`, `panic!`, i.e., type `!`). Avoids nested `if let` pyramid indentation!

## Worked Walkthrough (`enums_pattern_matching.rs`)

In [the source module](#/enums_pattern_matching?tab=source):
1. `describe_command` matches `&Command` cleanly — notice matching `&Command` avoids moving `String` out of `Command::Write(msg)` (*match ergonomics* auto-binds `msg: &String`!).
2. `Command::Move { x: x @ 0..=10, y } if *y >= 0` combines `@` range binding with a guard, then falls back to `Command::Move { x, y }`.
3. `parse_positive_pair()` chains three `let ... else` guards cleanly in flat control flow.

See [Error Handling](#/error_handling) for `Result<T, E>` (the second core Rust enum) and [Generics & Monomorphization](#/generics_monomorphization) for generic enum bounds.

## Common Exam Pitfalls ("Will It Compile?")

```rust
// TRAP 1: Moving out of an Option inside `match` or `if let`
let opt = Some(String::from("exam"));
if let Some(s) = opt { /* moves String into s */ }
println!("{opt:?}"); // ERROR: `opt` was partially moved! (Fix: `if let Some(ref s) = opt` or `if let Some(s) = &opt`)

// TRAP 2: `let ... else` block that falls through instead of diverging
let Some(v) = opt else {
    println!("missing"); // ERROR: `else` clause of `let...else` must diverge (`!`)
};

// TRAP 3: Expecting `if y == 0` guard to satisfy exhaustiveness without `_`
match n {
    x if x >= 0 => 1,
    x if x < 0 => -1, // ERROR: compiler treats guarded arms as potentially failing! Needs `_ => -1`.
}
```

## Exam Practice Questions

1. **Question:** What happens if you write `let Some(x) = maybe_num;` (without `else`) as a standalone statement in a Rust function?
<details><summary>Show Answer &amp; Explanation</summary>

**Compile error (`refutable pattern in local binding`).** `let` bindings require *irrefutable* patterns because execution cannot safely continue with an uninitialized `x` when `maybe_num` is `None`. You must either use `if let Some(x) = maybe_num { ... }`, `match`, or `let Some(x) = maybe_num else { return ...; };`.

</details>

2. **Question:** Why is `std::mem::size_of::<Option<Box<i32>>>()` equal to `8` bytes (on 64-bit) instead of `16` bytes?
<details><summary>Show Answer &amp; Explanation</summary>

`Box<i32>` wraps a `NonNull` pointer, which is guaranteed never to be address `0` (null). Through **niche optimization**, `rustc` encodes `Option::None` as the all-zero bit pattern (`0x0`) inside the same 8-byte pointer slot, eliminating any separate discriminant tag byte or alignment padding.

</details>
