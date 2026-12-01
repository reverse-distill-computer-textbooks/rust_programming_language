# References, Borrowing Rules & Non-Lexical Lifetimes (NLL)

*Covers Ch. 4.2 across Rust 2018, 2021, and 2024 editions.*

## What It Is & Why It Exists

Moving ownership back and forth for every helper call (`(s, len)`) is awkward. **References (`&T`, `&mut T`)** let code **borrow** access to a value without taking ownership — and therefore without running `Drop` when the reference exits scope.

To make references memory-safe *without* locks or GC, Rust enforces **Aliasing XOR Mutability**:
- Either **any number of immutable (shared) references (`&T`)** exist simultaneously, OR
- **Exactly one mutable (exclusive) reference (`&mut T`)** exists.
- References must **always** point to valid, initialized memory (no `null` references, no dangling pointers).

Why does Aliasing XOR Mutability prevent single-threaded memory bugs too (not just data races)?
Because if `let elem = &vec[0];` lived across `vec.push(99)`, `push` could reallocate the `Vec`'s heap buffer and free the old buffer — turning `elem` into a **dangling pointer** (use-after-free)!

```diagram
           Shared Borrows (&T)                 Exclusive Borrow (&mut T)
        ┌────────┐   ┌────────┐                     ┌────────────┐
  r1 ──▶│        │◀──┼─── r2  │               mr ──▶│   &mut T   │ (SOLE writer!)
        │ Value  │   └────────┘                     │   Value    │
        └────────┘ (Many readers ok, 0 writers)     └────────────┘
```

## Formal Rules & Non-Lexical Lifetimes (NLL)

### Pre-2018 vs Modern NLL Scope Rule (Important for Exams!)
- Before Rust 2018 (lexical lifetimes), a borrow lasted until the closing `}` of its enclosing block.
- **Since Rust 2018 (NLL):** A reference's active lifetime begins where it is created and **ends at the last place that reference is used**, not at the end of `{ ... }`.

Example (legal in 2018/2021/2024):
```rust
let mut s = String::from("hello");
let r1 = &s;
let r2 = &s;
println!("{r1} {r2}"); // <-- LAST USE of r1 and r2; shared borrows end HERE!
let r3 = &mut s;       // Legal! No shared borrows remain active.
r3.push_str(" world");
```

### Reborrowing (`&mut *r`)
A mutable reference `&mut T` is **not** `Copy` (otherwise two `&mut` aliases would exist!). Yet calling two functions in a row `foo(mr); bar(mr);` works! Why?
- When Rust sees a function expecting `&mut T` given a variable `mr: &mut T`, it implicitly inserts a **reborrow** (`&mut *mr`): a sub-borrow derived from `mr` that freezes `mr` for the duration of `foo`, then restores `mr` when `foo` returns.

### Split Borrowing
The borrow checker tracks disjoint **fields** of a struct (`&mut pair.x` and `&mut pair.y` simultaneously) directly. For disjoint ranges of a slice/array, runtime slice methods like `slice.split_at_mut(mid)` use `unsafe` internally behind a safe proof to return `(&mut [T], &mut [T])` simultaneously.

## Code Walkthrough (`references_borrowing.rs`)

1. `nll_borrow_handoff()` proves `r1` and `r2` expire immediately after `r1.len() + r2.len()`, enabling `r3 = &mut s` on the very next line.
2. `push_doubled(mr, 5)` followed by `push_doubled(mr, 6)` exercises automatic reborrowing without moving `mr` away.
3. `swap_halves_via_split_borrows()` calls `data.split_at_mut(mid)` to hold two simultaneous `&mut [i32]` halves and swap them cleanly.

See [Slices & Fat Pointers](#/slices_and_memory) next, and [Vec & Collection Borrowing](#/collections_vec_string_map) for how `Vec::push` interacts with references.

## Common Exam Pitfalls ("Will It Compile?")

```rust
// TRAP 1: Returning reference to local stack variable (dangling pointer)
fn dangle() -> &String {
    let s = String::from("hi");
    &s // ERROR[E0106]: returns a reference to data owned by the current function (`s` drops at `}`)
}

// TRAP 2: Shared borrow still used AFTER mutable borrow
let mut v = vec![1, 2, 3];
let first = &v[0];
v.push(4);         // ERROR[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
println!("{first}"); // <-- Keeps `first` alive across `v.push(4)`!

// TRAP 3: Moving a borrowed variable
let mut s = String::from("ok");
let r = &s;
drop(s);           // ERROR[E0505]: cannot move out of `s` because it is borrowed
println!("{r}");
```

## Exam Practice Questions

1. **Question:** Does the following compile in Rust 2018/2021/2024? Explain using Non-Lexical Lifetimes (NLL).
```rust
let mut x = 10;
let a = &x;
let b = &mut x;
*b += 5;
println!("{b}");
```
<details><summary>Show Answer &amp; Explanation</summary>

**Yes, it compiles!** Even though `let a = &x;` is still in lexical scope, `a` is **never used again** after its creation line, so NLL ends `a`'s borrow immediately before `let b = &mut x;`. If we added `println!("{a}");` at the end, it would fail to compile because `a` and `b` would overlap.

</details>

2. **Question:** Why does `&mut T` not implement `Copy`, yet `fn inc(r: &mut i32) { *r += 1; }` can be called twice with the same `r: &mut i32` variable?
<details><summary>Show Answer &amp; Explanation</summary>

If `&mut T` implemented `Copy`, copying it into a second binding `r2 = r1` would create two simultaneous exclusive references to the same target, violating Aliasing XOR Mutability. Passing `r` to a function with an explicit `&mut` parameter triggers **implicit reborrowing** (`&mut *r`), lending temporary exclusive access for that call and returning control to `r` afterward.

</details>
