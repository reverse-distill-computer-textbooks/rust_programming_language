# Generic Types, Monomorphization & Turbofish Syntax

*Covers Ch. 10.1 (Generic Data Types) across Rust 2018, 2021, and 2024 editions.*

## What It Is & Why It Exists

In Java or C#, generics rely on type erasure (boxing/casting to `Object` at runtime) or JIT specialization. In Rust, **generics have zero runtime overhead** because `rustc` performs **monomorphization**: at compile time, the compiler reads every concrete call site (`largest(&ints)`, `largest(&chars)`) and generates specialized machine-code copies (`largest_i32`, `largest_char`), just as if you had hand-written separate functions!

```diagram
Source Code:                Monomorphized Machine Code (compile time):
  fn largest<T>(s: &[T])      ├──▶ largest_i32(&[i32])   (exact integer instructions)
                              └──▶ largest_char(&[char]) (exact char instructions)
```

## Formal Rules & Trade-offs

1. **Trade-off (Speed vs. Binary Size):** Monomorphization eliminates vtables and boxing (max speed, inlineable), at the cost of larger compiled binary code (*code bloat*) when instantiated for many distinct types. Contrast this with [Trait Objects (`dyn Trait`)](#/trait_objects_dyn).
2. **Independent Type Parameters (`Point<T, U>`):** Using `<T>` for both `x` and `y` forces them to have the *same* concrete type; using `<T, U>` lets `x` and `y` vary independently (like `Point { x: 5, y: 10.4 }`).
3. **Method-Level Generics (`mixup<V, W>`):** Struct `impl<T, U> Point<T, U>` parameters scope over all methods in the block, while method parameters `fn mixup<V, W>(...)` scope *only* over that call.
4. **Specialized `impl` Blocks:** `impl Point<f64, f64> { ... }` defines methods available **only** when both concrete types match `f64`. `rustc` rejects `Point { x: 1, y: 2 }.distance_from_origin()`.
5. **Turbofish (`::<T>`):** When type inference cannot deduce `T` uniquely from arguments or context (e.g., `"42".parse::<i32>()` or `collect::<Vec<_>>()`), supply concrete type arguments explicitly via turbofish `::<Type>`.

## Worked Walkthrough (`generics_monomorphization.rs`)

In [the source module](#/generics_monomorphization?tab=source):
1. `Point<T, U>::mixup(self, Point<V, W>) -> Point<T, W>` consumes both `Point`s, keeps `self.x: T`, takes `other.y: W`, and drops unused fields.
2. `impl Point<f64, f64>` isolates `distance_from_origin(&self)` solely to floating-point coordinates.
3. `largest<T: PartialOrd>(list: &[T]) -> &T` requires `PartialOrd` so `item > best` compiles — without that bound, generic code cannot assume `>` exists on arbitrary `T`. Notice returning `&T` instead of cloning `T` works even when `T` is non-`Copy` (like `String`)!

## Common Exam Pitfalls ("Will It Compile?")

```rust
// TRAP 1: Comparing un-constrained generics
fn max_of_two<T>(a: T, b: T) -> T {
    if a > b { a } else { b } // ERROR[E0369]: binary operation `>` cannot be applied to `T`
}                             // Fix: `T: PartialOrd`

// TRAP 2: Calling specialized concrete method on wrong type instantiation
let p = Point { x: 3i32, y: 4i32 };
p.distance_from_origin(); // ERROR[E0599]: method exists for `Point<f64, f64>`, not `Point<i32, i32>`

// TRAP 3: Passing two different types when signature has ONE parameter `<T>`
fn same<T>(a: T, b: T) {}
same(5i32, 5.0f64); // ERROR[E0308]: mismatched types (`T` bound to `i32`, found `f64`)
```

## Exam Practice Questions

1. **Question:** How does Rust's implementation of generics (`Option<i32>`, `Vec<String>`) differ at runtime from Java generics, and what is the primary cost of Rust's approach?
<details><summary>Show Answer &amp; Explanation</summary>

Java erases generic type parameters to `Object` at runtime (requiring pointer indirection/boxing for primitives). Rust performs compile-time **monomorphization**, substituting concrete types and emitting separate optimized machine code per instantiation with zero runtime dispatch or boxing overhead. The primary cost is **longer compile times and larger executable size (code bloat)** if instantiated over many types.

</details>

2. **Question:** Why does `fn first<T>(slice: &[T]) -> T { slice[0] }` fail to compile, whereas returning `-> &T` compiles without adding `Copy` or `Clone` bounds?
<details><summary>Show Answer &amp; Explanation</summary>

`slice` only *borrows* elements of type `T`; moving `slice[0]` out of a shared reference `&[T]` is forbidden when `T` is not `Copy` (it would leave the slice partially moved/uninitialized). Returning `&T` returns a shared borrow pointing into `slice` without taking ownership or requiring `Copy`.

</details>
