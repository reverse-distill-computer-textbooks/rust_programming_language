# Structs, Memory Layout, Struct Update Syntax & Methods

*Covers Ch. 5 across Rust 2018, 2021, and 2024 editions.*

## What It Is & Why It Exists

Structs bundle related named attributes into a custom product type without dynamic heap allocation or inheritance boilerplate. Unlike C structs where helper functions float outside, Rust attaches behavior via `impl` blocks cleanly separated from data layout.

## Core Rules & Memory Model

### 1. Three Kinds of Structs
| Kind | Example | Memory & Use Case |
| --- | --- | --- |
| **Named-field struct** | `struct Point { x: i32, y: i32 }` | Standard record type; supports `field` init shorthand (`Point { x, y }`). |
| **Tuple struct** | `struct Meters(u32);` | Distinct nominal type around fields (*Newtype pattern* — `Meters(5)` cannot mix with `Seconds(5)` at compile time, **zero bytes overhead**). |
| **Unit-like struct** | `struct AlwaysEqual;` | **0 bytes (`size_of == 0`)**; ideal for marker traits or stateless type tags. |

### 2. Compiler Field Reordering & Struct Update (`..base`)
- Unlike C (`#[repr(C)]`), default Rust `#[repr(Rust)]` allows the compiler to **reorder fields** to minimize alignment padding!
- **Struct Update Syntax (`..base`)** obeys standard Move vs Copy ownership:
  - Non-`Copy` fields pulled from `base` (e.g., `base.email: String`) are **moved** into the new struct, partially invalidating `base`.
  - Fields you overwrite explicitly (e.g., `username: String::from("grace")`) leave `base.username` untouched (and dropped normally).
  - `Copy` fields pulled from `base` leave `base.active` valid if read individually.

```diagram
let u2 = User { username: String::from("grace"), ..u1 };

u1:  active(true) [Copied] | username("ada") [Still valid] | email ──MOVED──▶ u2.email
```

### 3. Methods, Receivers & Automatic Referencing
Inside `impl Rectangle`, methods pick one of three receivers:
1. **`&self` (`self: &Self`):** Read-only borrow (most common — e.g., `area(&self)`).
2. **`&mut self` (`self: &mut Self`):** Exclusive mutable borrow (e.g., `scale(&mut self, factor)`).
3. **`self` (`self: Self`):** **Consumes ownership** of the struct (used for builders/conversions like `into_dimensions(self)`, preventing further use of the original value!).

**Why `r.area()` works without `(&r).area()`:** Rust has **automatic referencing and dereferencing** on the receiver (`object.method()`). The compiler automatically adds `&`, `&mut`, or `*` to match the signature — no `->` vs `.` operator split like C++!

**Associated Functions:** Functions inside `impl` without `self` (like `Rectangle::square(10)` or `String::from(...)`) are called with `::` and commonly serve as constructors.

## Worked Walkthrough (`structs_and_methods.rs`)

In [the source module](#/structs_and_methods?tab=source):
- `Rectangle::square(10)` constructs via `Self { width: size, height: size }`.
- `r.scale(2)` implicitly passes `&mut r`, doubling width/height in place.
- `clone_template_replacing_username(u1, "grace")` moves `u1.email` into `u2` while `u1.sign_in_count` (`u64`) is copied.
- `size_of::<Meters>() == 4` and `size_of::<ZeroSizedMarker>() == 0` prove zero abstraction overhead.

## Common Exam Pitfalls ("Will It Compile?")

```rust
// TRAP 1: Field-level `mut` does not exist in Rust
struct Point { mut x: i32, y: i32 } // ERROR: mutability belongs to the binding (`let mut p`), not the type!

// TRAP 2: Using `base` after `..base` moved a non-Copy field
let u2 = User { username: "grace".into(), ..u1 };
println!("{}", u1.email);    // ERROR: `u1.email` moved into `u2`!
println!("{}", u1.username); // OK! `u1.username` was NOT moved (u2 supplied its own).
```

## Exam Practice Questions

1. **Question:** Given `struct Boxed { name: String, count: u32 }` and `let a = Boxed { name: "A".into(), count: 1 }; let b = Boxed { name: "B".into(), ..a };`, does `println!("{} {}", a.name, a.count);` compile? What if `let b = Boxed { count: 2, ..a };` instead?
<details><summary>Show Answer &amp; Explanation</summary>

1. In the first case (`name: "B".into(), ..a`), **YES, it compiles!** `b` creates its own `name`, so only `count: u32` (`Copy`) is taken from `a`; neither `a.name` nor `a.count` was moved.
2. In the second case (`count: 2, ..a`), **`a.name` is moved into `b`**, so `println!("{}", a.name)` fails to compile (`borrow of moved value: a.name`), although `a.count` is still readable.

</details>

2. **Question:** Explain the difference between `fn consume(self)` and `fn inspect(&self)` in an `impl` block when called from user code.
<details><summary>Show Answer &amp; Explanation</summary>

`inspect(&self)` only borrows the struct immutably, so the caller retains ownership and can call methods on the struct afterward. `consume(self)` **moves** ownership into the method; when `consume` finishes (unless it returns `Self`), the struct is dropped and cannot be used again by the caller.

</details>
