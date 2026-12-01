# Advanced Traits, Newtypes, Operator Overloading, `!` & ?Sized

*Covers Ch. 19.2–19.4 (2018 / 2021) and Ch. 20.2–20.4 (3rd Ed. Official / 2024).*

## What It Is & Why It Exists

Beyond basic traits (`Ch. 10`), Rust systems programming relies on five type-system power tools covered in Advanced Features: associated types, operator overloading, method disambiguation, the Newtype orphan-rule escape hatch, and dynamically sized / diverging types (`?Sized` and `!`).

## Formal Rules Frequently Tested on Exams

### 1. Associated Types (`type Item;`) vs Generic Traits (`Trait<T>`)
Why does `Iterator` define `type Item;` instead of `pub trait Iterator<T>`?
- **Associated Type (`trait Iterator { type Item; }`):** A concrete struct can have **AT MOST ONE** `impl Iterator for Counter` — callers call `.next()` with **zero type annotations** because `Item` is uniquely determined!
- **Generic Type Parameter (`trait Add<Rhs = Self>`):** Allows a type to implement the trait **multiple times** for *different* right-hand types (e.g., `impl Add<Meters> for Millimeters` AND `impl Add<Millimeters> for Millimeters`)! `Rhs = Self` is a **default type parameter** so `Point + Point` works seamlessly out of the box.

### 2. Fully Qualified Syntax for Disambiguation
When two traits and an inherent `impl` all define `.fly(&self)` on `Human`:
- `person.fly()` calls `Human::fly` (inherent method wins!).
- `Pilot::fly(&person)` or `Wizard::fly(&person)` selects the trait via the `&self` parameter.
- For **associated functions with NO `self`** (e.g., `Animal::baby_name()` on `Dog`), you **MUST** use **Fully Qualified Syntax**:
  `<Dog as Animal>::baby_name()`!

### 3. Supertraits & Newtypes
- **Supertrait:** `trait OutlinePrint: fmt::Display` guarantees inside `OutlinePrint`'s default body that `Self` implements `Display` (`.to_string()` compiles!).
- **Newtype Pattern:** `struct Wrapper(Vec<String>);` lets you implement foreign `Display` on foreign `Vec<String>` without breaking the [Orphan Rule](#/traits_and_dispatch) and with **zero runtime memory overhead**.

### 4. `!` (Never Type), `?Sized` DSTs, and Function Pointers (`fn`)
- **The Never Type `!`:** Represents computations that **never return normally**: `panic!()`, `loop {}` (with no `break`), `return`, `continue`. **`!` coerces silently into EVERY type `T`**, which is why `let x: u32 = match input.parse() { Ok(n) => n, Err(_) => continue };` type-checks cleanly!
- **Dynamically Sized Types (`DSTs` & `?Sized`):** `str`, `[T]`, and `dyn Trait` do not have compile-time sizes. Every generic `<T>` in Rust has an **implicit `T: Sized` bound**! Writing `fn f<T: ?Sized>(t: &T)` **relaxes** that requirement (`T` *may or may not be* `Sized`, forcing `t` behind a pointer `&T`/`Box<T>`).
- **Function Pointers (`fn(i32) -> i32`):** Notice lowercase **`fn`** is a concrete **type** (an address, implements ALL THREE `Fn + FnMut + FnOnce`), unlike uppercase trait `Fn`! Thus functions expecting closures also accept plain function pointers (`list.iter().map(ToString::to_string)`).

## Worked Walkthrough (`advanced_traits_types.rs`)

In [the source module](#/advanced_traits_types?tab=source):
1. `impl Add<Meters> for Millimeters` demonstrates non-default RHS operator overloading (`Millimeters(450) + Meters(2) == Millimeters(2450)`).
2. `person.fly()`, `Pilot::fly(&person)`, and `<Human as Wizard>::fly(&person)` call all three methods cleanly on the same `Human`.
3. `Wrapper` implements `fmt::Display` around `Vec<String>`, and `byte_len_unsized::<T: AsRef<[u8]> + ?Sized>(&T)` accepts unsized `"rust"` slices directly.
4. `do_twice(add_one, 5)` passes plain function item `add_one` as `fn(i32) -> i32`, returning `12`.

## Common Exam Pitfalls

```rust
// TRAP 1: Generic <T> cannot accept `&str` directly unless `T: ?Sized`!
fn inspect<T>(x: &T) {}
let s: &str = "hi";
inspect(&*s); // ERROR: `str` does not have a size known at compile-time (`T: Sized` required!)
// Fix: `fn inspect<T: ?Sized>(x: &T)`

// TRAP 2: Calling trait associated fn (no `self`) when multiple impls exist
<Dog as Animal>::baby_name(); // Plain `Animal::baby_name()` fails (`type annotations needed`)!
```

## Exam Practice Questions

1. **Question:** When designing a trait, when should you use an **associated type** (`type Item;`) vs a **generic type parameter** (`trait Foo<T>`)? Give one concrete standard library example of each.
<details><summary>Show Answer &amp; Explanation</summary>

Use an **associated type** (`std::iter::Iterator` with `type Item;`) when a type should have at most **one** logical implementation of the trait and callers shouldn't have to specify type annotations at every `.next()` call. Use a **generic type parameter** (`std::ops::Add<Rhs>`) when a single type legitimately needs **multiple** implementations for different input types (e.g., `Millimeters + Meters` and `Millimeters + Millimeters`).

</details>

2. **Question:** What does `T: ?Sized` mean on a generic parameter, what restriction does it impose on how `T` is passed in the signature, and why is `match` able to return `return` or `continue` in one arm while returning `i32` in another?
<details><summary>Show Answer &amp; Explanation</summary>

`T: ?Sized` relaxes Rust's implicit `T: Sized` bound to mean *"`T` may or may not have a statically known size"*; consequently `T` must be passed behind indirection such as `&T` or `Box<T>`. `return` and `continue` evaluate to the **never type `!`**, which coerces automatically to any expected type (`i32`), keeping the `match` arms type-consistent.

</details>
