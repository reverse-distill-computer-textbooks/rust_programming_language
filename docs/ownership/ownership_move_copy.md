# Ownership, Stack vs Heap, Move Semantics & Copy

*Covers Ch. 4.1 (What Is Ownership?) across Rust 2018, 2021, and 2024 editions.*

## What It Is & Why It Exists

Programming languages solve heap deallocation in three classic ways:
- **Manual (`free`/`delete` in C/C++):** Fast, zero overhead, but risks *double-free*, *use-after-free*, and leaks.
- **Garbage Collection (Java/Python/Go):** Safe, but pauses execution and adds runtime memory overhead.
- **Rust Ownership (compile-time RAII):** Zero runtime GC, deterministic cleanup at `}` via `Drop`, and **no double-free bugs**.

## Formal Ownership Laws (Memorize for Exams!)

1. **Each value in Rust has a single owner** (variable/field).
2. **There can only be one owner at a time.**
3. **When the owner goes out of scope, the value is dropped** (`Drop::drop` runs deterministically in **reverse declaration order** — LIFO).

### Stack vs Heap Layout of `String` (`let s1 = String::from("hello");`)

```diagram
   STACK (fixed 24 bytes on 64-bit)          HEAP (variable capacity)
  ┌──────────┬──────────┐                    ┌───┬───┬───┬───┬───┐
  │ ptr      │ 0x1a00 ──┼───────────────────▶│ h │ e │ l │ l │ o │
  ├──────────┼──────────┤                    └───┴───┴───┴───┴───┘
  │ len      │ 5        │
  ├──────────┼──────────┤
  │ capacity │ 5        │
  └──────────┴──────────┘
```

When `let s2 = s1;` executes:
- Rust copies ONLY the **24-byte stack header** (`ptr, len, capacity`) into `s2`. It does **not** copy the heap buffer ($O(1)$).
- To prevent a double free when both `s1` and `s2` exit scope, Rust **moves** ownership: **`s1` is statically marked uninitialized/invalid** (`use of moved value: s1`).

### Move vs `Copy` vs `Clone`
- **`Copy` trait (stack-only bitwise duplication):** Types whose full data lives inline on the stack (primitives `i32`, `bool`, `char`, `&T`, tuples/arrays of `Copy` types) implement `Copy`. Assignment `let y = x;` leaves **both** `x` and `y` valid.
- **Mutual-Exclusion Rule (`Copy` vs `Drop`):** A type **cannot** implement `Copy` if it (or any of its fields) implements `Drop`! Why? Because `Drop` implies ownership of an external resource (heap pointer, file handle) that cannot safely be freed twice.
- **`Clone` trait (`.clone()`):** Explicitly performs a deep copy (allocating a new heap buffer for `String` or `Vec`). Always visible in code as a cost signal.

### Partial Moves & Function Calls
- Passing a non-`Copy` variable into a function (`takes_ownership(s)`) **moves** ownership just like `let param = s;`. Returning a value moves ownership back to the caller.
- **Partial move:** Moving a single non-`Copy` field out of a struct (`let a = pair.first;`) invalidates `pair` as a whole (`pair` cannot be passed or dropped cleanly), **but `pair.second` remains valid and usable!**

## Worked Walkthrough (`ownership_move_copy.rs`)

In [the source module](#/ownership_move_copy?tab=source):
1. `demo()` prints `s1.as_ptr()` before `let s2 = s1;` and proves `s2.as_ptr()` points to the **exact same heap address**, whereas `s2.clone()` allocates a fresh heap address.
2. `trace_ownership_transfer()` uses `TrackedBuffer` implementing `Drop`:
   - `outer_first` lives in the outer block.
   - Inside `{ a, b }`, `a` (`"inner_a"`) stays in the inner block and drops at `}`. `b` (`"inner_b"`) is **returned by move** (`moved_out`), so it does NOT drop at the inner `}`!
   - Then `drop(moved_out)` and `drop(outer)` execute, producing the verified trace `["inner_a", "inner_b", "outer_first"]`.

Next: [References & Borrowing](#/references_borrowing) explains how to read/mutate data without transferring ownership.

## Common Exam Pitfalls ("Will It Compile?")

```rust
// TRAP 1: Use after move into function
let s = String::from("exam");
consume(s);
println!("{s}"); // ERROR[E0382]: borrow of moved value: `s`

// TRAP 2: Deriving `Copy` on a struct containing `String`
#[derive(Copy, Clone)] // ERROR: `String` does not implement `Copy`
struct Student { name: String, id: u32 }

// TRAP 3: Conditional move in one branch invalidates variable afterward
let s = String::from("ok");
if flag { drop(s); }
println!("{s}"); // ERROR: value borrowed here after partial/conditional move
```

## Exam Practice Questions

1. **Question:** A struct `Pair { a: String, b: i32 }` is created as `let p = Pair { a: String::from("x"), b: 7 };`. After `let s = p.a;`, which of the following compile: (i) `println!("{}", p.b);` (ii) `println!("{:?}", p);` (iii) `let b2 = p.b;`?
<details><summary>Show Answer &amp; Explanation</summary>

**(i) Compiles, (ii) Does NOT compile, (iii) Compiles.** Moving `p.a` performs a *partial move* of `p`. Any remaining unmoved fields (`p.b`, which is also `Copy`) are still initialized and readable/copyable, so (i) and (iii) compile. Using `p` as a whole (ii) fails because `p.a` is now uninitialized.

</details>

2. **Question:** Explain *why* Rust forbids implementing both `Copy` and `Drop` on the same type.
<details><summary>Show Answer &amp; Explanation</summary>

If a type needed custom cleanup in `Drop` (such as freeing a heap pointer or closing a file descriptor) AND could be implicitly duplicated on every assignment via `Copy`, two variables would own the same underlying handle and `Drop::drop` would run twice when they exit scope — causing a double-free or double-close bug.

</details>
