# Closures, Fn / FnMut / FnOnce Hierarchy & Edition 2021 Disjoint Captures

*Covers Ch. 13.1 across Rust 2018, 2021, and 2024 editions.*

## What It Is & Why It Exists

Closures (`|x| x + offset`) are anonymous inline functions that **capture variables from their enclosing environment** — something regular `fn` definitions cannot do. Every closure compiles down to an anonymous compiler-generated `struct` storing its captured borrows or moved values, plus implementations of `FnOnce`, `FnMut`, and/or `Fn`.

## Formal Rules Frequently Tested on Exams

### 1. Three Ways Closures Capture Environment Variables
`rustc` automatically picks the **least restrictive** capture mode required by the closure body:
1. **Immutable borrow (`&T`):** e.g., `|| println!("{list:?}")`
2. **Mutable borrow (`&mut T`):** e.g., `|| list.push(7)` (requires closure binding itself to be `mut` if invoked directly!)
3. **Taking ownership (move `T`):** forced either by **body usage** (`|| drop(s)` or `move`ing out) OR explicitly by **`move || ...`** (mandatory when spawning threads via `thread::spawn`).

### 2. The Trait Hierarchy (`FnOnce ⊇ FnMut ⊇ Fn`)
Notice the **supertrait** direction! Every closure implements the **maximal subset** compatible with its body:

```diagram
  FnOnce   (called at least once; `self` — consumes captured values)
     ▲
   FnMut   (supertrait: FnOnce; `&mut self` — mutates captures across calls)
     ▲
    Fn     (supertrait: FnMut: FnOnce; `&self` — reads captures only, or captures nothing)
```

| Closure Behavior | Implemented Traits | Usable in `unwrap_or_else` (`FnOnce`)? | Usable in `sort_by_key` (`FnMut`)? |
| --- | --- | --- | --- |
| Captures `&T` or nothing | `Fn` + `FnMut` + `FnOnce` | Yes | Yes |
| Mutates captured `&mut T` | `FnMut` + `FnOnce` (NOT `Fn`) | Yes | Yes |
| Moves a captured value *out* in body | **`FnOnce` ONLY** | Yes | **No** (compile error!) |

**Classic Exam Question:** Can a `move ||` closure still implement `Fn` and `FnMut`?!
**YES!** `move` controls *how variables are captured* (ownership moves into the closure struct), while `Fn`/`FnMut`/`FnOnce` describes *what the closure body does with those fields when called*! A `move || println!("{x}")` only reads `x`, so it implements `Fn + FnMut + FnOnce` even though it owns `x`!

### 3. Rust 2018 vs Rust 2021+ Disjoint Capture Change (Major Exam Topic!)
Suppose `struct TwoFields { a: i32, b: String }` and `let mut bump = || pair.a += 5;`:
- **Rust 2018:** Captured **ALL of `&mut pair`**, forbidding reading `pair.b.len()` while `bump` remained alive!
- **Rust 2021 & 2024:** Performs **disjoint field capturing**, capturing **only `&mut pair.a`** so `pair.b` can be freely borrowed simultaneously! (Exception: `move || pair.a` moves *only* `pair.a`, unless `pair` implements `Drop`.)

## Worked Walkthrough (`closures_and_captures.rs`)

In [the source module](#/closures_and_captures?tab=source):
1. `is_big = |n| n > threshold` captures `&threshold`, implementing all three (`Fn`, `FnMut`, `FnOnce`).
2. `repeat_mut(4, |i| { acc += i + 1; acc })` captures `&mut acc`, implementing `FnMut` and `FnOnce`.
3. `apply_once(move || { let s = owned; s.len() })` moves `owned` *out* inside its body (`let s = owned;`), so it implements ONLY `FnOnce`.
4. `disjoint_field_capture_demo()` proves `pair.b.len()` compiles while `bump_a` holds `&mut pair.a`.

See [Iterators & Zero-Cost Abstractions](#/iterators_zero_cost) next to see how closures power `.map()` and `.filter()`.

## Common Exam Pitfalls ("Will It Compile?")

```rust
// TRAP 1: Passing an `FnOnce`-only closure to `sort_by_key` (expects `FnMut`)
let mut sort_ops = vec![];
let value = String::from("by key called");
list.sort_by_key(|r| {
    sort_ops.push(value); // ERROR[E0507]: moves `value` out on 1st call -> only `FnOnce`, NOT `FnMut`!
    r.width
});

// TRAP 2: Missing `mut` on variable holding an `FnMut` closure
let mut list = vec![1, 2];
let borrow_mutably = || list.push(3);
borrow_mutably(); // ERROR[E0596]: cannot borrow `borrow_mutably` as mutable (fix: `let mut borrow_mutably = ...`)
```

## Exam Practice Questions

1. **Question:** Does `let s = String::from("hi"); let c = move || s.len();` implement `Fn`, `FnMut`, `FnOnce`, or all three? Explain carefully.
<details><summary>Show Answer &amp; Explanation</summary>

**All three (`Fn`, `FnMut`, and `FnOnce`).** Adding `move` changes *capture semantics* (so `c` takes ownership of `s`), **not** call-time mutation/consumption. Calling `c()` only invokes `self.s.len(&self.s)` without mutating or moving `self.s` out of the closure, so `c` can be safely called repeatedly through `&self` (`Fn`).

</details>

2. **Question:** Why did `sort_by_key` in the textbook (Ch. 13.1) reject `|r| { operations.push(value); r.width }` when `value` was a `String`, and why did `|r| { count += 1; r.width }` compile?
<details><summary>Show Answer &amp; Explanation</summary>

`slice::sort_by_key` requires `FnMut` because it calls the key closure once per element. Pushing owned `value: String` into `operations` **moves** `value` out of the closure on the first call, leaving it invalid for the second call — so that closure implements ONLY `FnOnce`. Incrementing `count += 1` only requires `&mut count` without consuming anything, so it implements `FnMut`.

</details>
