# Iterators, Lazy Combinators & Zero-Cost Abstractions

*Covers Ch. 13.2–13.4 across Rust 2018, 2021, and 2024 editions.*

## What It Is & Why It Exists

An **iterator** traverses a sequence lazily item by item via the `Iterator` trait:

```rust
pub trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}
```

Why does Rust emphasize iterators over `for (i = 0; i < v.len(); i++)` index loops?
1. **Correctness:** Eliminates off-by-one bounds errors and repeated bounds checks.
2. **Zero-Cost Abstraction:** In release builds (`opt-level = 3`), LLVM unrolls/vectorizes iterator chains (`map`/`filter`/`sum`) into the **same (or faster) assembly** as raw C pointer loops — zero heap allocations for adaptors!

## Formal Rules & Comparisons for Exams

### 1. `.iter()` vs `.iter_mut()` vs `.into_iter()` (Always Tested!)
Suppose `v: Vec<String>`:

| Method / Loop Form | Yielded `Item` Type | Ownership Effect on `v` |
| --- | --- | --- |
| `v.iter()` (or `for x in &v`) | **`&String`** | `v` stays intact (shared borrow) |
| `v.iter_mut()` (or `for x in &mut v`) | **`&mut String`** | `v` stays intact (mutates elements in place) |
| `v.into_iter()` (or `for x in v`) | **`String`** | **Moves & consumes `v`**! `v` is unusable after loop |

**Edition 2021+ Highlight:** Starting in Rust 2021 (`2nd Ed.`), calling `arr.into_iter()` or `for x in arr` on a fixed-size **array `[T; N]`** yields owned `T` values by value! (In Rust 2018, `arr.into_iter()` confusingly resolved via autoderef to slice `(&arr).into_iter()` yielding `&T`!)

### 2. Lazy Iterator Adaptors vs Consuming Adaptors
- **Lazy Iterator Adaptors** (return a wrapper `Iterator`, **do zero work until consumed!**): `.map(...)`, `.filter(...)`, `.zip(...)`, `.skip(n)`, `.take(n)`, `.enumerate()`.
  - Because `Iterator` carries `#[must_use]`, writing `v.iter().map(|x| x + 1);` without `.collect()` triggers a compiler warning (`iterators are lazy and do nothing unless consumed`).
- **Consuming Adaptors** (drive `.next()` internally and consume ownership): `.sum()`, `.collect::<Vec<_>>()`, `.count()`, `.for_each(...)`, `.fold(...)`, `.any(...)`.

```diagram
  Counter::new(5) ──▶ .zip(...) ──▶ .map(a*b) ──▶ .filter(%3==0) ──▶ .sum()
    [lazy wrapper]     [lazy]        [lazy]          [lazy]       [DRIVES .next()]
```

## Worked Walkthrough (`iterators_zero_cost.rs`)

In [the source module](#/iterators_zero_cost?tab=source):
1. `Counter` implements `Iterator<Item = u32>`, returning `Some(1)..=Some(5)` and then `None`.
2. `Counter::new(5).zip(Counter::new(5).skip(1))` produces `(1,2), (2,3), (3,4), (4,5)` — note `(5, None)` terminates `.zip()` cleanly! Multiplying (`2, 6, 12, 20`), filtering `% 3 == 0` (`6, 12`), and calling `.sum()` returns `18`.
3. `shoes_in_size(shoes, 10)` uses `.into_iter()` so matching `Shoe` structs move directly into the output `Vec` without `.clone()`.
4. `search_case_insensitive<'a>(query, contents: &'a str)` yields `&'a str` line slices borrowing directly from `contents` (`0` line string copies!).

## Common Exam Pitfalls ("Will It Compile?")

```rust
// TRAP 1: Trying to use `v` after `into_iter()` or `for x in v`
let v = vec![String::from("a"), String::from("b")];
for item in v { println!("{item}"); }
println!("{}", v.len()); // ERROR[E0382]: borrow of moved value `v` (Fix: `for item in &v`)

// TRAP 2: Lazy `map` never runs side effects without a consumer!
let mut v = vec![1, 2, 3];
v.iter_mut().map(|x| *x += 10); // Warning: unused `Map` -> `v` is STILL `[1, 2, 3]`!

// TRAP 3: `.filter(|x| ...)` closure parameter has an extra reference `&&Item`!
// Because `.filter` calls predicate with `&Self::Item`:
// on `v.iter()` (`Item = &i32`), predicate receives `&&i32`!
```

## Exam Practice Questions

1. **Question:** Given `let v = vec![1, 2, 3];`, what does `let iter = v.iter().map(|x| { println!("visiting {x}"); x + 1 });` print if `.collect::<Vec<_>>()` is **not** called afterward? Why?
<details><summary>Show Answer &amp; Explanation</summary>

**Nothing (`0` lines printed).** `.map()` is a *lazy iterator adaptor*: it only constructs a `Map` struct wrapping `v.iter()` and the closure. No elements are pulled or visited until a consuming adaptor such as `.collect()`, `.sum()`, or `.for_each()` invokes `.next()`.

</details>

2. **Question:** What is the exact type of `x` in `for x in v.iter()`, `for x in v.iter_mut()`, and `for x in v.into_iter()` when `v: Vec<String>`? Which loops leave `v` usable afterward?
<details><summary>Show Answer &amp; Explanation</summary>

- `v.iter()` -> `x: &String` (`v` remains usable).
- `v.iter_mut()` -> `x: &mut String` (`v` remains usable with mutated elements).
- `v.into_iter()` -> `x: String` (`v` is **moved/consumed** and cannot be used afterward).

</details>
