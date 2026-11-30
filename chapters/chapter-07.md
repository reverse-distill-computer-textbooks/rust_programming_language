# 7. Packages, Crates, and Modules

**Study goal:** explain the underlying mechanisms, predict program behavior, and implement small solutions without relying on memorized syntax. Examples marked `rust` are standalone; `rust,ignore` indicates a fragment or external setup.

## 7.1 Packages and Crates

A crate is a compilation unit, library or binary. A package is a Cargo-managed directory described by Cargo.toml; it can contain one library and multiple binaries. src/lib.rs and src/main.rs are crate roots. A workspace groups packages, not modules. Integration tests are separate crates.

```bash
cargo new analyzer --lib
cd analyzer
cargo check
```

**Why this feature exists.** A compilation unit and a distribution unit solve different problems. A crate is the scope in which Rust compiles and resolves many language rules, including privacy and trait coherence. A package is metadata plus one or more targets that can be built or published together. Separating these concepts gives applications a way to expose reusable library APIs and also ship an executable.

**When to use it.** Use a library crate for reusable algorithms, a binary for user-facing commands, and multiple binaries when a package intentionally ships different tools. Prefer a workspace when independently meaningful packages share dependencies and tooling. Keep the executable thin if integration tests or downstream callers should exercise the same logic. Do not create a new crate for every folder: crate boundaries impose API and dependency decisions.

**How Rust compares with earlier languages.** C and C++ projects are often divided into translation units and independently linked libraries; headers declare interfaces separately. Java compiles classes organized into packages and modules. Rust crates have a root module and a compilation boundary, while Cargo packages express how they are delivered. This convention-based build model works with native binaries without exposing all project files as independent compilation units by default.

## 7.2 Control Scope and Privacy with Modules

Modules create namespaces and encapsulate implementation. Items are private by default; pub exposes them subject to containing path visibility. A child can access ancestors' items, but a parent cannot freely inspect private child items. Public structs may have private fields. pub(crate) permits access across the crate but not external crates.

```rust
mod math {
    fn square(n: i32) -> i32 { n * n }
    pub fn energy(n: i32) -> i32 { square(n) + 1 }
}
fn main() { assert_eq!(math::energy(3), 10); }
```

**Why this feature exists.** Modules establish a boundary between public contract and implementation. If every helper is public, downstream code may accidentally depend on internals and make refactoring breaking. Private-by-default visibility encourages a narrow interface and lets the compiler enforce access restrictions rather than depending on documentation alone.

**When to use it.** Keep representation fields and low-level helpers private unless callers truly need them. Use `pub(crate)` for functionality shared across internal modules, `pub(super)` for parent-level access, and `pub` for stable external interfaces. Expose constructors and methods that maintain invariants. When arranging tests, a child test module can inspect private ancestors without making the implementation public.

**How Rust compares with earlier languages.** C uses `static` linkage, header conventions and opaque pointers for encapsulation. Java and C++ offer class-level access modifiers. Rust privacy is organized around a module tree, not an inheritance hierarchy, and combines with ownership and private fields to enforce API design. A safe public interface can hide unsafe internal code and ensure that callers cannot directly create invalid states.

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

**Why this feature exists.** A qualified path identifies an item independently of how it is used locally. Absolute paths rooted at `crate` make dependencies explicit, while relative paths reflect nearby relationships. This distinction is valuable during refactoring: the same item can be imported through a stable public path even if its defining source file moves.

**When to use it.** Use `crate::` for internal dependencies that should remain unambiguous across reorganizations, `super::` for intentionally close parent-child relationships, and short names for local values or clearly imported types. When two dependencies export identically named types, retain a qualifier or use an alias. Understand that visibility is checked through the path as well as the target item.

**How Rust compares with earlier languages.** C uses a largely flat external symbol namespace and header inclusion; C++ namespaces and Java packages also provide qualified names. Rust paths integrate external crate names, associated items, variants and modules into a common syntax. Unlike a preprocessor include, a path identifies an already declared item and does not insert text into the current file.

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

**Why this feature exists.** Importing names is a readability mechanism rather than a second definition of the item. A re-export can make a library's public layout simpler than its internal module organization. This separation lets implementers move code internally while preserving the documented path that consumers use.

**When to use it.** Import familiar types and traits with `use`; consider qualifying functions with their parent module when identical names are common. Prefer explicit imports in ordinary modules. Use glob imports sparingly, such as prelude modules or focused tests, because new exported names can create surprises. Use `pub use` to design a deliberate public facade and `as` to resolve naming conflicts. Bringing a trait into scope may enable method-call syntax for its implementations.

**How Rust compares with earlier languages.** C and C++ `#include` inserts source text, whereas C++ namespace `using` and Java imports are conceptually closer to Rust's `use`. Python import executes or loads modules at runtime, potentially causing side effects. Rust `use` is primarily compile-time name resolution: it neither runs the imported module nor copies its declarations into the file.

## 7.5 Separating Modules into Different Files

mod parser; loads parser.rs or parser/mod.rs at the appropriate module location. Merely creating a file does not compile it. A binary and library of one package are different crates; the binary uses the library by its crate name. Avoid declaring a module in multiple roots unless intentionally compiling separate copies.

```text
src/
  lib.rs        # pub mod parser;
  parser.rs     # pub fn parse() { ... }
  main.rs       # use analyzer::parser;
```

**Why this feature exists.** The logical module tree and physical file layout are intentionally separate. Small modules can live inline, and larger ones can move to their own files while preserving the same logical namespace. This avoids forcing API paths to mirror every detail of disk organization and lets the compiler know exactly which files belong to a crate.

**When to use it.** Keep small, cohesive helpers inline until the module becomes hard to navigate. Move substantial subsystems to files or directories, preserving module declarations and visibility. Use `mod` to declare ownership of a module in the tree; use `use` to refer to items already in it. For a library with a public facade, place declarations in `lib.rs` and keep implementation modules private where appropriate.

**How Rust compares with earlier languages.** Python typically maps packages and modules closely to directories and files, while C and C++ compile files separately and connect them with headers and linking. Rust compiles the module tree as a crate and supports moving modules between inline and separate-file forms without changing the semantic path. This is especially helpful for large systems code that needs explicit internal boundaries but lightweight builds.

## Exam practice and answers

1. **Package vs crate?**

   **Answer:** A package is Cargo-managed; a crate is a compiler unit.

2. **Does pub struct expose fields?**

   **Answer:** No.

3. **Does use load files?**

   **Answer:** No; mod declares modules, use introduces names.
