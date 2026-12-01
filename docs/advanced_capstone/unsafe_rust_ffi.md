# Unsafe Rust: Five Superpowers & Safe Abstraction Invariants

*Covers Ch. 19.1 (2018 / 2021) and Ch. 20.1 (3rd Ed. Official / 2024).*

## What It Is & Why It Exists

Why does Rust even have an `unsafe` keyword?
Because static analysis is necessarily **conservative**: some completely memory-safe patterns (such as splitting one `&mut [T]` into two disjoint halves, implementing `Vec<T>`/`Rc<T>`, or calling C libraries / hardware MMIO registers) cannot be proven disjoint by `rustc` alone.

**Core Principle:** `unsafe` does **NOT** turn off the borrow checker or type checker! It ONLY unlocks **five extra operations** inside an `unsafe { ... }` block, shifting the proof obligation for *those operations* from the compiler to the programmer.

## The Five Unsafe Superpowers (Memorize Verbatim!)

1. **Dereference a raw pointer (`*const T` / `*mut T`)**
   - Unlike `&T`/`&mut T`, raw pointers may be `null`, unaligned, dangling, or aliased (`*const` and `*mut` to the same address simultaneously!).
   - **Exam Detail:** *Creating* raw pointers (`let p = &raw mut x;` or `&x as *const i32`) is **100% SAFE!** Only **dereferencing (`*p`)** requires `unsafe`.
2. **Call an `unsafe fn` or `unsafe` method** (such as `slice::from_raw_parts_mut`)
   - **Edition 2024 Change (`unsafe_op_in_unsafe_fn`):** In Rust 2018/2021, the entire body of an `unsafe fn` acted implicitly like an `unsafe` block. **In Rust 2024, an `unsafe fn` body still requires an explicit `unsafe { ... }` block** around unsafe operations, clearly documenting preconditions internally!
3. **Access or modify a `static mut` variable** (safe globals should instead use `AtomicUsize`, `Mutex`, or `OnceLock`). **Edition 2024:** Creating references (`&MUT_STATIC`) directly to `static mut` is denied (`&raw const`/`&raw mut` or atomic primitives instead!).
4. **Implement an `unsafe trait`** (`unsafe impl Send for MyWrapper {}`, `Sync`, `GlobalAlloc`).
5. **Access fields of a C-style `union`** (unlike `enum`, `union` stores no discriminant tag so reading the active variant is programmer-verified).

*(Note: Calling C FFI functions via `extern "C"` also requires `unsafe` because C compilers don't enforce Rust invariants — and in **Rust 2024**, the `extern` declaration itself must be marked **`unsafe extern "C" { ... }`**!)*

## Wrapping `unsafe` Inside a Safe Abstraction (`split_at_mut`)

```diagram
  values (&mut [T], len=6)
  ├──[0..mid=3]──▶ slice::from_raw_parts_mut(ptr, 3)        [Non-overlapping!]
  └──[3..len=6]──▶ slice::from_raw_parts_mut(ptr.add(3), 3) [Non-overlapping!]
```

Because `split_at_mut_custom` **asserts `mid <= len` first** in safe code, callers invoke `split_at_mut_custom` safely without needing `unsafe`: the internal `unsafe` block's safety invariant holds for **every possible input**!

## Worked Walkthrough (`unsafe_rust_ffi.rs`)

In [the source module](#/unsafe_rust_ffi?tab=source):
1. `demo()` creates `&raw const num` and `&raw mut num` safely in safe Rust, then updates `*r2 += 10` and reads `*r1` inside one `unsafe` block.
2. `split_at_mut_custom` replicates `std::slice::split_at_mut` cleanly with explicit `// SAFETY:` proof comments and `assert!(mid <= len)`.
3. `pub unsafe fn read_plus_offset(p: *const i32, delta: i32)` uses an explicit inner `unsafe { *p + delta }` block conforming to Rust 2024 rules.

## Common Exam Pitfalls ("Will It Compile?" / Undefined Behavior)

```rust
// TRAP 1: Thinking `unsafe` disables the borrow checker on `&` / `&mut`!
let mut x = 5;
unsafe {
    let r1 = &x;
    let r2 = &mut x; // STILL FAILS TO COMPILE! Borrow checker still checks normal `&`/`&mut`!
    println!("{r1} {r2}");
}

// TRAP 2: Omitting `unsafe { ... }` inside `unsafe fn` in Rust 2024
unsafe fn bad_2024(p: *const i32) -> i32 {
    *p // ERROR/DENY in Rust 2024: dereference of raw pointer is unsafe and requires an `unsafe` block!
}
```

## Exam Practice Questions

1. **Question:** List the 5 operations enabled inside an `unsafe` block, and state whether `unsafe` disables Rust's borrow checker on regular `&mut` references.
<details><summary>Show Answer &amp; Explanation</summary>

The 5 unsafe superpowers are:
1. Dereferencing raw pointers (`*const T` / `*mut T`).
2. Calling `unsafe` functions or methods (including FFI functions).
3. Accessing or modifying mutable static variables (`static mut`).
4. Implementing `unsafe` traits (`Send`, `Sync`, etc.).
5. Accessing fields of a `union`.
No — **`unsafe` NEVER turns off the borrow checker or type system** on regular references (`&T` / `&mut T`) or ownership/moves.

</details>

2. **Question:** Why is `std::slice::split_at_mut` exposed as a **safe** function (`pub fn`, NOT `pub unsafe fn`) even though its body contains an `unsafe` block?
<details><summary>Show Answer &amp; Explanation</summary>

Because `split_at_mut` enforces `assert!(mid <= self.len())` before constructing the two slices, guaranteeing mathematically that the two resulting `&mut [T]` slices point to completely **disjoint** memory ranges inside a valid single allocation. No matter what safe arguments a caller passes, it can never cause undefined behavior — making the function a **sound safe abstraction** over `unsafe`.

</details>
