# 7. Packages, Crates, and Modules

**Study goal:** explain the underlying mechanisms, predict program behavior, and implement small solutions without relying on memorized syntax. Examples marked `rust` are standalone; `rust,ignore` indicates a fragment or external setup.

## 7.1 Packages and Crates

A crate is a compilation unit, library or binary. A package is a Cargo-managed directory described by Cargo.toml; it can contain one library and multiple binaries. src/lib.rs and src/main.rs are crate roots. A workspace groups packages, not modules. Integration tests are separate crates.

```bash
cargo new analyzer --lib
cd analyzer
cargo check
```

## 7.2 Control Scope and Privacy with Modules

Modules create namespaces and encapsulate implementation. Items are private by default; pub exposes them subject to containing path visibility. A child can access ancestors' items, but a parent cannot freely inspect private child items. Public structs may have private fields. pub(crate) permits access across the crate but not external crates.

```rust
mod math {
    fn square(n: i32) -> i32 { n * n }
    pub fn energy(n: i32) -> i32 { square(n) + 1 }
}
fn main() { assert_eq!(math::energy(3), 10); }
```

## 7.3 Paths for Referring to an Item in the Module Tree

Paths may start at crate (crate root), self (current module), super (parent), or a name resolved in scope. Each intervening module requires appropriate visibility. External crates use their crate names. Absolute paths can simplify moving code between modules.

```rust
mod outer {
    pub fn base() -> i32 { 2 }
    pub mod inner {
        pub fn value() -> i32 { super::base() + crate::outer::base() }
    }
}
fn main() { assert_eq!(outer::inner::value(), 4); }
```

## 7.4 Bringing Paths Into Scope with the use Keyword

use introduces a local name; it is not a textual include. as renames, braces group imports, and * imports visible names. pub use re-exports a name to offer a stable public API independent of internal organization. A name imported in one module is not automatically imported everywhere.

```rust
use std::collections::{HashMap as Map, HashSet};
fn main() {
    let mut m = Map::new(); m.insert("a", 1);
    let s = HashSet::from(["a"]);
    assert!(s.contains("a") && m["a"] == 1);
}
```

## 7.5 Separating Modules into Different Files

mod parser; loads parser.rs or parser/mod.rs at the appropriate module location. Merely creating a file does not compile it. A binary and library of one package are different crates; the binary uses the library by its crate name. Avoid declaring a module in multiple roots unless intentionally compiling separate copies.

```text
src/
  lib.rs        # pub mod parser;
  parser.rs     # pub fn parse() { ... }
  main.rs       # use analyzer::parser;
```

## Exam practice and answers

1. **Package vs crate?**

   **Answer:** A package is Cargo-managed; a crate is a compiler unit.

2. **Does pub struct expose fields?**

   **Answer:** No.

3. **Does use load files?**

   **Answer:** No; mod declares modules, use introduces names.
