# Packages, Crates, Modules, Privacy & Re-Exports

*Covers Ch. 7 across Rust 2018, 2021, and 2024 editions.*

## What It Is & Why It Exists

Every file-based language needs clear scoping rules so internal helper functions don't accidentally become public API contracts. Rust separates physical compilation structure (**packages & crates**) from logical namespace encapsulation (**modules & visibility**).

## Formal Rules for Exams

### 1. Hierarchy: Package > Crate > Module
| Term | Definition |
| --- | --- |
| **Package** | Directory containing `Cargo.toml`. Holds **at most 1 library crate** (`src/lib.rs`) and **any number of binary crates** (`src/main.rs` + `src/bin/*.rs`). |
| **Crate** | Unit of compilation passed to `rustc`: either a **binary crate** (with `fn main()`) or a **library crate** (exports `pub` API items). Crate root is the top of the module tree (`crate::`). |
| **Module (`mod`)** | Logical namespace grouping items (`fn`, `struct`, `enum`, `const`, sub-`mod`) and enforcing privacy boundaries. |

### 2. Rust's Privacy Laws (Frequently Tested!)
1. **Everything is private by default** (`fn`, `struct`, `mod`, `const`).
2. **Parent modules CANNOT access private items inside child modules**, unless marked `pub` (or `pub(super)` / `pub(crate)`).
3. **Child modules CAN ALWAYS access private items in their ancestor modules!** Why? Because children live inside the implementation context of their ancestors (`super::private_helper()` compiles!).
4. **`pub struct` vs `pub enum` asymmetry (CLASSIC EXAM TRAP!):**
   - Marking `pub struct Breakfast` makes the *type name* public, **NOT its fields**! Individual fields stay private unless marked `pub`. Any struct with a private field forces callers outside the module to call an associated constructor (`Breakfast::summer(...)`), because struct literals (`Breakfast { ... }`) are forbidden when any field is private!
   - Marking `pub enum Appetizer` makes **ALL of its variants public automatically**.

### 3. Module Paths & Re-Exporting (`pub use`)
- **Absolute path:** Starts from the crate root (`crate::front_of_house::hosting::add_to_waitlist`).
- **Relative path:** Uses `self::` or `super::` (like `../` in filesystem paths).
- **`pub use` (Re-exporting):** Imports an item *and* exposes it at the current module path, letting authors organize files deeply (`front_of_house::hosting`) while giving users a flat, ergonomic API (`restaurant::hosting`).

### 4. File System Mapping (Rust 2018+)
When `crate` declares `mod garden;`, `rustc` looks in:
1. Inline `mod garden { ... }`
2. `src/garden.rs`
3. `src/garden/mod.rs` (older style; avoid mixing both `garden.rs` and `garden/mod.rs` simultaneously!). Submodules `mod vegetables;` inside `garden` live at `src/garden/vegetables.rs`.

## Worked Walkthrough (`packages_crates_modules.rs`)

In [the source module](#/packages_crates_modules?tab=source):
1. `hosting::add_to_waitlist` calls `super::pick_section(guests)` even though `pick_section` has **no `pub`** — legal because `hosting` is a child module of `front_of_house`.
2. `Breakfast` has `pub toast` and private `seasonal_fruit`, so `Breakfast::summer("Rye")` works from outside while direct `Breakfast { toast: ..., seasonal_fruit: ... }` construction is blocked outside `front_of_house`.
3. `pub mod restaurant { pub use super::front_of_house::hosting; ... }` hides internal nesting behind a clean facade.

## Common Exam Pitfalls ("Will It Compile?")

```rust
mod m {
    pub struct Point { pub x: i32, y: i32 }
    pub enum Color { Red, Green }
}
// Caller outside `m`:
let p = m::Point { x: 1, y: 2 }; // ERROR: field `y` of struct `Point` is private!
let c = m::Color::Red;           // OK! All variants of a `pub enum` are automatically public.
```

## Exam Practice Questions

1. **Question:** A module `parent` defines a non-public function `fn secret()`. Inside `parent`, a nested `pub mod child` defines `pub fn call_secret()`. Can `child::call_secret()` invoke `super::secret()`? Can code outside `parent` invoke `parent::child::call_secret()`?
<details><summary>Show Answer &amp; Explanation</summary>

1. **Yes, `child::call_secret()` CAN call `super::secret()`:** child modules always have access to private items in ancestor modules.
2. **NO, external code outside `parent` CANNOT call `parent::child::call_secret()`** if `mod parent` itself is not `pub` (or re-exported via `pub use`): making an item `pub` inside a private module does not expose it beyond `parent` without a `pub` path from the root.

</details>

2. **Question:** How does `pub struct S` behave differently from `pub enum E` regarding the visibility of fields vs. variants?
<details><summary>Show Answer &amp; Explanation</summary>

In `pub struct S`, each field remains **private by default** and must be individually marked `pub` to be read/constructed outside its defining module. In `pub enum E`, all **variants are automatically public**, since an enum with inaccessible variants would rarely be matchable or useful as a public sum type.

</details>
