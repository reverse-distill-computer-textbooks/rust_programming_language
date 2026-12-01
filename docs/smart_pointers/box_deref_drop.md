# Box<T> Recursive Types, Deref Coercion & Deterministic Drop

*Covers Ch. 15.1–15.3 across Rust 2018, 2021, and 2024 editions.*

## What It Is & Why It Exists

Normally Rust stores structs and enums **inline on the stack**, so the compiler must know every type's exact byte size at compile time. Sometimes, however, you need explicit **heap indirection**:
1. You want to own a **recursive type** (cons list, AST, binary tree) whose size would otherwise be infinite.
2. You have a large struct and want to transfer ownership cheaply (moving only an 8-byte pointer instead of copying kilobytes).
3. You want a **trait object** (`Box<dyn Trait>`) whose concrete type varies at runtime.

`Box<T>` is Rust's simplest smart pointer: **sole ownership on the heap**, zero reference-counting overhead, and automatic heap deallocation via `Drop` when the `Box` goes out of scope.

## Core Concepts & Memory Model

### 1. Recursive Types Need `Box<T>` (`size_of` Proof)
```rust
// FAILS TO COMPILE: recursive type `List` has infinite size!
enum BadList { Cons(i32, BadList), Nil }

// COMPILES: `Box<List>` is always 1 pointer (8 bytes on 64-bit)!
enum List { Cons(i32, Box<List>), Nil }
```

```diagram
   STACK                               HEAP
  ┌──────────┬─────┐                 ┌────────┬──────────┐
  │ Cons tag │  1  │     ┌──────────▶│ 2      │ ptr ─────┼──▶ Cons(3, Box::Nil)
  │ box_ptr  │ ────┼─────┘           └────────┴──────────┘
  └──────────┴─────┘
```

### 2. `Deref` & Implicit Deref Coercion Rules (Frequently Tested!)
Implementing `std::ops::Deref` lets `*boxed` desugar to `*(boxed.deref())`. Better yet, Rust automatically applies **deref coercion** on function arguments `&U` -> `&V` whenever `U: Deref<Target = V>`:
1. From `&T` to `&U` when `T: Deref<Target = U>` (e.g., `&MyBox<String>` -> `&String`)
2. From `&mut T` to `&mut U` when `T: DerefMut<Target = U>`
3. From `&mut T` to `&U` when `T: Deref<Target = U>` (shared coercion is safe — **NEVER** `&T` -> `&mut U`, which would violate aliasing XOR mutability!)

### 3. `Drop` Trait & `std::mem::drop` (Why `c.drop()` Is Forbidden!)
- **Destructor rules:** Variables drop in **reverse declaration order** (LIFO).
- **Why calling `c.drop()` directly is a compile error:** Rust automatically inserts implicit `Drop::drop(&mut c)` at the closing `}`. Allowing manual `c.drop()` would cause a **double free** when `}` runs!
- **How to force early cleanup:** Call `std::mem::drop(c)` (`pub fn drop<T>(_x: T) {}` in the prelude!). It takes `c` **by value (move)** and immediately exits, running `c`'s destructor early and preventing any further use of `c`!

## Worked Walkthrough (`box_deref_drop.rs`)

In [the source module](#/box_deref_drop?tab=source):
1. `List::Cons(1, Box::new(...))` constructs a recursive cons list whose compile-time `size_of::<List>()` is small and fixed.
2. `greet_slice(&boxed_name)` passes `&MyBox<String>` where `&str` is expected — `rustc` resolves `&MyBox<String>` -> `&String` -> `&str` purely at compile time with zero runtime cost!
3. `trace_early_drop()` demonstrates LIFO drop vs `drop(c)` running before `after_early_drop` while `_d` still drops automatically at scope exit.

Next: [Rc<T>, RefCell<T> & Reference Cycles](#/rc_refcell_cycles) for shared heap ownership and interior mutability.

## Common Exam Pitfalls ("Will It Compile?")

```rust
// TRAP 1: Calling `.drop()` method explicitly
let b = Box::new(42);
b.drop(); // ERROR[E0040]: explicit use of destructor method (Fix: `drop(b);`)

// TRAP 2: Unboxed recursive struct/enum
struct Node { val: i32, next: Option<Node> } // ERROR[E0072]: recursive type has infinite size
// Fix: `next: Option<Box<Node>>`

// TRAP 3: Coercing shared `&T` into `&mut U`
// Deref coercion works `&mut -> &mut`, `& -> &`, and `&mut -> &`, NEVER `& -> &mut`!
```

## Exam Practice Questions

1. **Question:** Why does Rust reject `x.drop()` yet allow `std::mem::drop(x)`? How does `std::mem::drop`'s implementation achieve early destruction safely?
<details><summary>Show Answer &amp; Explanation</summary>

`Drop::drop(&mut self)` borrows `x` mutably without moving ownership away, so the compiler's automatic end-of-scope destructor call would drop `x` a *second time* (double free). `std::mem::drop` is literally an empty function `pub fn drop<T>(_x: T) {}` that takes `x` **by move**; when that tiny function immediately returns, `_x` goes out of scope and drops once, while the compiler marks the caller's `x` moved/unusable afterward.

</details>

2. **Question:** Trace the compile-time deref coercion steps when passing `&MyBox<String>` into `fn greet(s: &str)` where `MyBox<T>: Deref<Target = T>`. Does this allocate anything at runtime?
<details><summary>Show Answer &amp; Explanation</summary>

1. `&MyBox<String>` calls `MyBox::deref` -> `&String`.
2. `&String` calls `String::deref` -> `&str`.
3. Types match! **Zero runtime allocations occur**, and the compiler resolves the exact chain of `deref` calls statically at compile time.

</details>
