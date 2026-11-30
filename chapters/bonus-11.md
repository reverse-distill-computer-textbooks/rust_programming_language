# Bonus 11. Reading legacy Rust: retired syntax and migration

**Historical scope:** Selected examples from the first online edition's Error Handling, Crates and Modules, Trait Objects, and Patterns sections. Unlike the preceding bonus chapters, these are superseded idioms within topics that the current Book still covers, not an entire removed chapter.

Rust editions are source-language compatibility modes, not a requirement to install an old compiler. Rust 2015 code can still be compiled in its own edition with modern rustc, subject to normal compatibility constraints. Read the edition in Cargo.toml before interpreting an old snippet.

## Error propagation: try! versus the question mark

Older Rust code used the try! macro to return an error early. The question-mark operator performs the common propagation pattern more concisely. Neither mechanism is equivalent to catching a runtime exception.

```rust,ignore
// Historical Rust 2015 spelling; not a Rust 2024 example.
fn parse(s: &str) -> Result<u32, std::num::ParseIntError> {
    let n = try!(s.parse::<u32>());
    Ok(n)
}
```


```rust
fn parse(s: &str) -> Result<u32, std::num::ParseIntError> {
    let n = s.parse::<u32>()?;
    Ok(n)
}
fn main() {
    assert_eq!(parse("42"), Ok(42));
    assert!(parse("invalid").is_err());
}
```


**Why and when:** use ? when propagating a compatible error or absence and match when recovery depends on the specific outcome. The operator can convert compatible errors rather than forcing every caller to use an identical error type. It does not panic on Err.

## Dependency imports and module paths

Rust 2015 commonly used extern crate to make an external dependency's name available. Rust 2018 introduced the extern prelude and clarified absolute paths. In most Cargo packages, dependencies can now be named directly in use statements.

```rust,ignore
// Historical 2015 example; needs a dependency on serde.
extern crate serde;
use serde::Serialize;
```


```rust,ignore
// Current idiom; needs a dependency on serde.
use serde::Serialize;
```


Use crate:: to refer to the current crate root, self:: for the current module, and super:: for the parent module. Do not mechanically delete every extern crate: specialized situations such as explicitly importing alloc in a no_std crate can still need it. Review macro imports and public paths after migration.

## Bare trait objects and inclusive range patterns

In older editions a trait name in a type position could denote a dynamically dispatched trait object without dyn. Modern Rust requires dyn for that usage. This makes runtime polymorphism distinguishable from a named generic constraint.

```rust,ignore
// Historical Rust 2015/2018 idioms; not Rust 2024.
trait Metric { fn value(&self) -> u32; }
fn read(m: &Metric) -> u32 { m.value() }
fn bucket(x: u32) -> bool {
    match x { 1...10 => true, _ => false }
}
```


```rust
trait Metric { fn value(&self) -> u32; }
struct Counter(u32);
impl Metric for Counter {
    fn value(&self) -> u32 { self.0 }
}
fn read(m: &dyn Metric) -> u32 { m.value() }
fn bucket(x: u32) -> bool {
    matches!(x, 1..=10)
}
fn main() {
    assert_eq!(read(&Counter(7)), 7);
    assert!(bucket(10));
    assert!(!bucket(11));
}
```


Use a generic bound such as T: Metric when static dispatch is intended; use dyn Metric for a runtime-selected object. An inclusive range pattern now uses ..=, consistent with inclusive range expressions. The old ellipsis spelling was not a different comparison algorithm.

## Migrating an existing project

Before migrating, preserve a known-working baseline and run tests in the original edition. Use the compatibility migration tooling, review generated changes and rerun tests after opting into the new edition. Migrate each package in a multi-package project deliberately. Syntax migration alone cannot prove correctness, especially when subtle changes in drop scopes, closure captures, or unsafe assumptions are involved.

```bash
cargo test
cargo fix --edition
# Review the changes and update the edition field in Cargo.toml
cargo test
cargo clippy
```


**Comparison:** C and C++ use selected standard modes; Rust makes editions a per-crate choice and preserves interoperability across editions. Python's historical 2-to-3 migration illustrates the difficulties of whole-ecosystem language changes. Rust's approach lets libraries move on different schedules.

## Exam practice and answers

1. **Does try! behave like throwing an exception?**

   **Answer:** No; it performs explicit early-return propagation of a Result error.

2. **Does dyn Trait imply generic static dispatch?**

   **Answer:** No; a trait object provides dynamic dispatch through an erased concrete type.

3. **Does installing current rustc automatically change a 2015 package's edition?**

   **Answer:** No; the package's edition setting selects the compatibility mode.

## Why this material disappeared from the latest edition

**Which edition removed it?** Different changes occurred at different times. The 2018 rewrite taught the modern module system and question-mark idiom. Rust 2018 reserved try as a keyword, the try! macro was formally deprecated in Rust 1.39, and Rust 2021 made bare trait objects and ellipsis-inclusive range patterns hard errors. These language changes should not be confused with the dates of printed textbook editions.

**Why was it removed?** The official Edition Guide documents clearer module paths, more explicit trait-object syntax and consistent inclusive-range spelling. The standard library documents the deprecation of try! in favor of ?. The inference that the textbook chose to teach these modern idioms instead of legacy syntax follows from its edition-specific introductory purpose; no separate editorial decision for every example was located.

**What replaced it?** Use ? instead of try!, direct dependency imports and crate:: paths instead of most 2015 extern crate boilerplate, dyn Trait for trait objects, and ..= for inclusive range patterns. The underlying concepts—error propagation, modules, polymorphism and matching—remain supported.

**Sources:** [First-edition Error Handling](https://web.mit.edu/rust-lang_v1.25/arch/amd64_ubuntu1404/share/doc/rust/html/book/first-edition/error-handling.html) · [First-edition contents](https://github.com/rust-lang/book/blob/main/first-edition/src/SUMMARY.md) · [try! deprecation](https://doc.rust-lang.org/std/macro.try.html) · [Rust 2018 module changes](https://doc.rust-lang.org/edition-guide/rust-2018/path-changes.html) · [Rust 2021 warnings promoted to errors](https://doc.rust-lang.org/edition-guide/rust-2021/warnings-promoted-to-error.html) · [Edition migration guide](https://doc.rust-lang.org/edition-guide/editions/advanced-migrations.html).
