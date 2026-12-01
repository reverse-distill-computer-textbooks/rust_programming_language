# Slices, Fat Pointers, UTF-8 Boundaries & Deref Coercion

*Covers Ch. 4.3 (The Slice Type) across Rust 2018, 2021, and 2024 editions.*

## What It Is & Why It Exists

Suppose you write `first_word(s: &String) -> usize` returning the index of the first space. If the caller later runs `s.clear()`, that saved `usize` index silently becomes invalid for the empty string — a logic/out-of-bounds bug the compiler cannot catch because `usize` carries **no lifetime tie** to `s`.

A **slice** (`&str` or `&[T]`) solves this by representing a borrowed contiguous **view** into existing memory, binding its lifetime directly to the backing owner.

## Memory Layout: Thin vs Fat Pointers

Every slice reference is a **fat pointer** (2 machine words = 16 bytes on 64-bit platforms):

```diagram
  Owned String (24B on stack)              Slice &str (16B fat pointer)
  ┌─────┬───────────────────┐             ┌─────┬──────────────────────┐
  │ ptr │ 0x5000 ───────────┼──▶ [h][e][l][l][o][ ][w][o][r][l][d]     │
  │ len │ 11                │             │ ptr │ 0x5006 ──────────────┼──▶ [w][o][r][l][d]
  │ cap │ 11                │             │ len │ 5                    │
  └─────┴───────────────────┘             └─────┴──────────────────────┘
```

| Type | Ownership | Stack Size (64-bit) | Mutability |
| --- | --- | --- | --- |
| `&T` | Borrowed single value | 8 bytes (1 ptr) | Read-only (unless interior mutability) |
| `String` | Owned growable UTF-8 heap buffer | 24 bytes `(ptr, len, cap)` | Growable if `mut` |
| `&str` | Borrowed UTF-8 byte sequence (`"literal"` or slice of `String`) | 16 bytes `(ptr, len)` | Immutable view |
| `Vec<T>` | Owned growable heap array | 24 bytes `(ptr, len, cap)` | Growable if `mut` |
| `&[T]` / `&mut [T]` | Borrowed slice of `[T; N]` or `Vec<T>` | 16 bytes `(ptr, len)` | Read-only or element-mutable (fixed length!) |

### Key Exam Rules for Slices
1. **Why API parameters take `&str` instead of `&String` (and `&[T]` instead of `&Vec<T>`):**
   - By **Deref coercion** (`String: Deref<Target = str>`, `Vec<T>: Deref<Target = [T]>`), a function expecting `&str` accepts `&String`, string literals `"abc"` (which have type `&'static str`), AND sub-slices `&s[1..4]` — **zero allocations!**
   - A function demanding `&String` rejects string literals `"abc"` and sub-slices unnecessarily.
2. **UTF-8 Slicing Pitfall:** Rust strings are guaranteed valid UTF-8. Byte slicing `&s[0..1]` on `"🦀Rust"` (`🦀` takes **4 bytes**) **panics at runtime** (`byte index 1 is not a char boundary`)! Use `.chars()` or `.char_indices()` to find safe UTF-8 boundaries.
3. **Why `str` and `[T]` alone cannot be local variables:** `str` and `[T]` are **Dynamically Sized Types (`!Sized`)** whose length isn't fixed at compile time, so they must sit behind indirection (`&str`, `Box<str>`, `Rc<str>`).

## Code Walkthrough (`slices_and_memory.rs`)

In [the source module](#/slices_and_memory?tab=source):
1. `first_word(s: &str) -> &str` ties the return slice's lifetime directly to `s`. If a caller holds `let w = first_word(&s);`, calling `s.clear()` before `println!("{w}")` is rejected at compile time!
2. `demo()` verifies `size_of::<&u8>() == 8`, `size_of::<&str>() == 16`, `size_of::<&[i32]>() == 16`, and `size_of::<String>() == 24` on 64-bit targets.
3. `split_at_nth_char("🦀Rust!", 1)` uses `.char_indices().nth(1)` to locate byte index `4` cleanly, avoiding an invalid mid-character slice panic.

## Common Exam Pitfalls ("Will It Compile?" / Runtime Panics)

```rust
// TRAP 1: Clearing String while slice `&str` is still alive
let mut s = String::from("hello world");
let word = first_word(&s); // immutable borrow `&s` begins
s.clear();                 // ERROR[E0502]: `s.clear()` needs `&mut s`, while `word` borrows `s`
println!("{word}");

// TRAP 2: Mid-codepoint byte slicing compiles, then PANICS at runtime!
let emoji = "🦀";          // 4 UTF-8 bytes
let bad = &emoji[0..2];    // PANICS: byte index 2 is not a char boundary

// TRAP 3: String literals are `&'static str`, NOT `String`
let literal: String = "hello"; // ERROR: expected `String`, found `&str`
```

## Exam Practice Questions

1. **Question:** What is the stack size of `&String`, `&str`, and `String` on a 64-bit machine? Why should function parameters prefer `s: &str` over `s: &String`?
<details><summary>Show Answer &amp; Explanation</summary>

- `&String`: **8 bytes** (thin pointer to a 24-byte `String` header).
- `&str`: **16 bytes** (fat pointer: `(ptr, byte_len)`).
- `String`: **24 bytes** (`(ptr, len, capacity)`).
Functions should take `s: &str` because deref coercion converts `&String` -> `&str` automatically, while callers can also pass string literals (`"hi"`) or string slices (`&my_string[0..2]`) without heap allocation.

</details>

2. **Question:** Suppose `let s = String::from("αβγ");` where each Greek letter takes 2 UTF-8 bytes. Does `&s[0..2]` succeed or panic? What about `&s[0..3]`?
<details><summary>Show Answer &amp; Explanation</summary>

`&s[0..2]` **succeeds** and returns `"α"` (bytes `0..2` end on an exact UTF-8 character boundary). `&s[0..3]` **compiles cleanly and panics at runtime**, because byte index `3` falls in the middle of `'β'` (bytes `2..4`).

</details>
