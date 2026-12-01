# Vec<T>, UTF-8 String Internals & HashMap Entry API

*Covers Ch. 8 (Common Collections) across Rust 2018, 2021, and 2024 editions.*

## What It Is & Why It Exists

Unlike fixed-size arrays `[T; N]` on the stack, `Vec<T>`, `String`, and `HashMap<K, V>` store variable-sized data on the **heap** so they can grow and shrink dynamically. Every collection obeys Rust's ownership and borrow rules: when the collection drops, all owned elements drop too.

## Core Concepts & Memory Model

### 1. `Vec<T>` Reallocation & Reference Invalidation
A `Vec<T>` holds `(ptr, len, capacity)` on the stack pointing to contiguous `T` elements on the heap.

```diagram
  let mut v = vec![10, 20, 30];
  let first = &v[0];   ──▶ shared borrow of entire Vec `v`
  v.push(40);          ──▶ needs &mut v (might reallocate heap & free old ptr!)
  println!("{first}"); ──▶ COMPILE ERROR[E0502]: cannot borrow `v` as mutable while `first` lives!
```

**Why does holding `&v[0]` forbid `v.push(40)` even if capacity isn't full?** Because capacity is a runtime value, and the borrow checker enforces memory safety statically: if `push` *did* reallocate, `first` would dangle!
- **Indexing `&v[i]` vs `v.get(i)`:** `&v[i]` panics if `i >= v.len()`; `v.get(i)` returns `Option<&T>` (`None` out of bounds).
- **Storing mixed types in one `Vec`:** Since `Vec<T>` is homogeneous (fixed element stride `size_of::<T>()`), wrap variants in an `enum` (e.g., `enum Cell { Int(i32), Float(f64), Text(String) }`).

### 2. `String` UTF-8 Rules (Classic Exam Topic!)
Internally, `String` is simply a wrapper around `Vec<u8>` guaranteeing **valid UTF-8 bytes**.
- **Why does `s[0]` fail to compile on `String`?!**
  1. Different Unicode scalars take 1–4 UTF-8 bytes (e.g., `"Здравствуйте"` takes 2 bytes per Cyrillic letter; `"नमस्ते"` combines 4 `char` scalars + 6 grapheme clusters!).
  2. Indexing `s[i]` promises $O(1)$ semantics, which is impossible if you expect the $i$-th Unicode character (scanning UTF-8 boundaries is $O(n)$), and returning a single raw byte `208` for `'З'` silently produces garbage!
- **Three views of a `String`:** `.bytes()` (`u8`), `.chars()` (Unicode scalar values), or grapheme clusters (external crate).
- **`+` vs `format!`:**
  - `let s3 = s1 + &s2;` calls `fn add(self, s: &str) -> String`: **`s1` is MOVED** and its heap buffer is reused; `s2` is only borrowed (via deref coercion `&String` -> `&str`)!
  - `format!("{s1}-{s2}")` **borrows** all operands and allocates a fresh `String`.

### 3. `HashMap<K, V>` Ownership & `.entry()` API
- `map.insert(key, val)`: **Moves** non-`Copy` types (like `String`) into the map; `Copy` keys (`i32`) are copied. Overwriting an existing key replaces and drops the old value.
- **Updating without double hashing:** `let count = map.entry(word).or_insert(0); *count += 1;` performs **1 hash lookup** and yields `&mut V` pointing directly inside the map's bucket!
- `HashMap` uses **SipHash** by default (`RandomState`) for HashDoS resistance rather than fastest raw hashing.

## Worked Walkthrough (`collections_vec_string_map.rs`)

In [the source module](#/collections_vec_string_map?tab=source):
1. `Cell` wraps `i32`, `f64`, and `String` in one homogeneous `Vec<Cell>`.
2. `string_concat_comparison(a, b)` borrows `a` inside `format!` first, then moves `a` into `a + "-" + b`. Note the order matters: reversing those two lines would fail to compile!
3. `word_counts(text)` stores `&str` slices directly inside `HashMap<&str, usize>` referencing `text` (zero extra string allocations!) and updates counts via `.entry(word).or_insert(0)`.

## Common Exam Pitfalls ("Will It Compile?")

```rust
// TRAP 1: Indexing a String directly
let s = String::from("hello");
let ch = s[0]; // ERROR: `String` cannot be indexed by `{integer}`

// TRAP 2: Using s1 after `+` concatenation
let s1 = String::from("tic");
let s2 = String::from("tac");
let s3 = s1 + &s2;
println!("{s1}"); // ERROR: `s1` moved into `String::add(self, &str)`! (`s2` is still valid!)

// TRAP 3: Mutating a Vec while iterating over `&mut v` or `&v`
for x in &mut v {
    v.push(*x); // ERROR: cannot borrow `v` as mutable more than once at a time
}
```

## Exam Practice Questions

1. **Question:** Explain *two* reasons Rust forbids `s[0]` on `String` and `&str`, and show how to safely inspect the first Unicode scalar value instead.
<details><summary>Show Answer &amp; Explanation</summary>

1. **Ambiguity between bytes, scalar `char`s, and grapheme clusters:** A UTF-8 character can be 1 to 4 bytes long, so `s[0]` could return an invalid partial byte (`u8`) rather than a readable character.
2. **Complexity guarantee ($O(1)$ expected for `[]`):** Finding the $i$-th Unicode scalar in variable-length UTF-8 requires scanning from index `0` in $O(n)$ time, violating users' $O(1)$ expectation for `[]`.
Instead, call `s.chars().next()` (returns `Option<char>`).

</details>

2. **Question:** In `let s = format!("{a}{b}");` vs `let s = a + &b;`, which variables remain valid afterward if `a` and `b` are both `String`?
<details><summary>Show Answer &amp; Explanation</summary>

In `format!("{a}{b}")`, **both `a` and `b` remain valid** because `format!` only borrows its arguments. In `a + &b`, **`a` is moved and invalidated** (its buffer is reused as the destination), while **`b` remains valid** because only `&b` (`&str` via deref coercion) is borrowed.

</details>
