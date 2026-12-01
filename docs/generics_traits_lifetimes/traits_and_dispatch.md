# Traits, Trait Bounds, Orphan Rule & Edition 2024 RPIT Capture

*Covers Ch. 10.2 across Rust 2018, 2021, and 2024 editions.*

## What It Is & Why It Exists

A **trait** defines shared behavior (an interface/typeclass) that multiple types can implement. Unlike OOP inheritance:
- Types opt into traits explicitly (`impl Summary for Article`), decoupled from `struct` definition.
- Traits support **default implementations** that call other trait methods (`fn summarize(&self)` calling `self.summarize_author()`).
- **Zero inheritance hierarchy:** behavior composition replaces fragile subclass trees.

## Formal Rules Frequently Tested on Exams

### 1. Coherence & The Orphan Rule (Memorize!)
You may implement a trait `T` for a type `S` **ONLY IF at least one of `T` or `S` is local to your current crate!**
- Valid: `impl Summary for Vec<i32>` (`Summary` is local), `impl Display for Article` (`Article` is local).
- **Illegal:** `impl Display for Vec<i32>` (both `std::fmt::Display` and `std::vec::Vec` are foreign!). Why? If two crates both implemented `Display` for `Vec<i32>`, Rust wouldn't know which implementation to pick when linked together! Workaround: wrap `Vec` in a local [Newtype struct](#/structs_and_methods) `struct Wrapper(Vec<i32>);`.

### 2. Trait Bound Sugar vs Subtle Pitfalls
- `fn f(a: &impl Summary, b: &impl Summary)`: syntactic sugar allowing `a` and `b` to have **different** concrete types!
- `fn f<T: Summary>(a: &T, b: &T)`: forces `a` and `b` to be the **exact same** concrete type!
- Multiple bounds use `+` (`T: Display + Clone`) or `where` clauses for readability.

### 3. Returning `impl Trait` (RPIT) & Rust 2024 Capture Rules!
- `fn make() -> impl Summary`: hides the concrete return type while staying **statically dispatched**.
- **Limitation:** All return paths inside `-> impl Summary` MUST return the **same single concrete type** (an `if` returning `Article` vs `else` returning `Note` fails to compile! For mixed runtime types, use `Box<dyn Summary>` from [Trait Objects](#/trait_objects_dyn)).
- **Edition 2024 Exam Highlight (`+ use<..>`):**
  - In Rust 2021, `fn f<'a>(tag: &'a str) -> impl Iterator<Item = usize>` did *not* capture `'a` unless mentioned in the trait bound.
  - **In Rust 2024, `-> impl Trait` captures ALL in-scope lifetime parameters by default!** So if the returned iterator actually does not borrow `tag`, write `+ use<>` (or `+ use<T>`) so callers can drop `tag` before consuming the iterator!

### 4. Conditional & Blanket Implementations
- **Conditional impl:** `impl<T: Display + PartialOrd> Pair<T>` grants `max_formatted()` ONLY when `T` satisfies both traits.
- **Blanket impl:** `impl<T: Display> ToString for T { ... }` in `std` automatically grants `.to_string()` to *every* type implementing `Display`!

## Worked Walkthrough (`traits_and_dispatch.rs`)

In [the source module](#/traits_and_dispatch?tab=source):
1. `Article` overrides `Summary::summarize()`, while `Note` inherits the default body calling its `summarize_author()`.
2. `Pair<T>` separates `new` (unconditional for any `T`) from `max_formatted` (requires `T: Display + PartialOrd`).
3. `repeating_numbers(_tag: &str, count: usize) -> impl Iterator<Item = usize> + use<>` proves in `demo()` and `tests` that `use<>` detaches the returned iterator from `_tag`'s short inner block borrow under Rust 2024!

## Common Exam Pitfalls ("Will It Compile?")

```rust
// TRAP 1: Returning two different concrete types from `-> impl Summary`
fn choose(flag: bool) -> impl Summary {
    if flag { article } else { note } // ERROR[E0308]: `if` and `else` have incompatible types
}

// TRAP 2: Orphan rule violation
impl std::fmt::Display for Vec<i32> { ... } // ERROR[E0117]: only traits defined in current crate can be implemented for arbitrary types

// TRAP 3: Calling overridden method inside its own default body? Careful—calling self.summarize_author() works,
// whereas calling an overridden implementation from an override (`super.foo()`) does NOT exist in Rust!
```

## Exam Practice Questions

1. **Question:** Contrast `fn compare(a: &impl Summary, b: &impl Summary)` with `fn compare<T: Summary>(a: &T, b: &T)`. When does the first compile while the second fails?
<details><summary>Show Answer &amp; Explanation</summary>

The first syntax desugars to two independent type parameters `<A: Summary, B: Summary>`, so `a` can be an `Article` while `b` is a `Note`. The second binds both parameters to the **same** concrete type `T`, so passing an `Article` and a `Note` fails to compile.

</details>

2. **Question:** What is Rust's **orphan rule** (coherence), why does it exist, and how can you work around it if you want `Display` on `Vec<String>`?
<details><summary>Show Answer &amp; Explanation</summary>

The orphan rule states you may implement a trait for a type only if **at least one** of the trait or type is local to your crate. It prevents two external dependencies from providing conflicting implementations for the same `(Trait, Type)` pair. To work around it, wrap `Vec<String>` in a local **Newtype** tuple struct (`struct Wrapper(Vec<String>);`) and implement `Display` for `Wrapper`.

</details>
