# Bonus 3. Attributes and conditional compilation

**Historical scope:** First online edition, §3.27 Attributes and §4.3 Conditional Compilation.

This optional chapter restores substantive material from an earlier online Rust Book; it teaches the feature using modern Rust 2024 idioms. It is not part of the official current textbook numbering.

## Attributes describe compilation and tooling behavior

An outer attribute `#[...]` applies to the item that follows; an inner attribute `#![...]` applies to its enclosing item or module. Built-in attributes control lints, tests, representation, documentation, code generation and other aspects of compilation. Some attributes run procedural macros, which transform syntax during the build.

```rust
#![warn(unused_variables)]
#[derive(Debug, PartialEq)]
#[repr(C)]
struct PacketHeader { kind: u16, length: u16 }

#[must_use]
fn header() -> PacketHeader {
    PacketHeader { kind: 1, length: 16 }
}

fn main() { assert_eq!(header().length, 16); }
```


**Why:** An annotation can describe a property of a declaration without inserting a runtime operation. Attributes make such declarations available to the compiler and tools through structured syntax.

**When:** Use derive for structural trait implementations, must_use for important results, lint attributes for deliberately scoped policies, and repr(C) for appropriate C-layout interfaces. Do not assume repr(C) makes every Rust field type FFI-safe. Avoid blanket allow attributes that conceal useful diagnostics.

## Compile-time selection

The cfg attribute removes an item when its predicate is false; the cfg! macro produces a Boolean value, so both branches of an ordinary if still need to type-check. Predicates can depend on target properties or Cargo features; all, any and not combine conditions. cfg_attr conditionally applies another attribute.

```rust
#[cfg(target_pointer_width = "64")]
fn pointer_bits() -> usize { 64 }

#[cfg(not(target_pointer_width = "64"))]
fn pointer_bits() -> usize { usize::BITS as usize }

fn main() {
    assert_eq!(pointer_bits(), usize::BITS as usize);
    assert_eq!(cfg!(target_pointer_width = "64"), usize::BITS == 64);
}
```


Cargo package features are declarations that can enable optional dependencies and compile-time API portions. Cargo normally unifies features from multiple users of the same package within applicable resolver contexts. Prefer additive features rather than mutually exclusive switches that break when libraries are combined.

```toml
[features]
default = []
trace = []
```


```rust,ignore
#[cfg(feature = "trace")]
fn trace(s: &str) { eprintln!("{s}"); }

#[cfg(not(feature = "trace"))]
fn trace(_: &str) {}

fn main() { trace("ready"); }
```


Use cargo check --all-features and cargo check --no-default-features as appropriate, and test meaningful combinations and supported targets. all-features alone cannot prove every supported configuration works.

**Comparison:** C's preprocessor can conditionally include arbitrary text before parsing. Rust cfg is integrated into its item and syntax model, avoiding many textual-macro pitfalls while still allowing platform-specific code. Unlike Java annotations that may be retained at runtime, many Rust attributes are exclusively compile-time instructions. Unsafe attributes such as no_mangle are explicitly marked unsafe in Rust 2024.

**Pitfall:** Using cfg! to guard an unavailable OS-specific import does not remove the import from compilation; use #[cfg(...)] on the item.

## Exam practice and answers

1. **Why does if cfg!(...) not hide an unavailable type?**

   **Answer:** The macro yields a bool; ordinary branches still need to type-check.

2. **How do you conditionally apply derive or another attribute?**

   **Answer:** Use cfg_attr with a configuration predicate.

3. **What is the risk of mutually exclusive Cargo features?**

   **Answer:** Two dependents can enable different features, and unification may activate both.

## Why this material disappeared from the latest edition

**Which edition removed it?** The second online edition (2017–2018 rewrite, corresponding to the first printed edition) eliminated this standalone first-edition section. It was already absent as a separate heading in the Rust 1.25 archived second-edition contents (2018).

**Why was it removed?** No individual rationale has been located. The rewritten book uses attributes in context (tests, derivation and macros) instead of teaching the full metadata and configuration system as separate topics.

**What replaced it?** Attributes and cfg still exist; the Rust Reference and Cargo Book now provide detailed treatment. Modern additions include structured proc-macro attributes, Cargo feature resolver behavior, check-cfg tooling and Rust 2024 unsafe attributes.

**Sources:** [Historical attributes](https://web.mit.edu/rust-lang_v1.25/arch/amd64_ubuntu1404/share/doc/rust/html/book/first-edition/attributes.html) · [Historical conditional compilation](https://web.mit.edu/rust-lang_v1.25/arch/amd64_ubuntu1404/share/doc/rust/html/book/first-edition/conditional-compilation.html) · [Reference: attributes](https://doc.rust-lang.org/reference/attributes.html) · [Reference: conditional compilation](https://doc.rust-lang.org/reference/conditional-compilation.html) · [Cargo features](https://doc.rust-lang.org/cargo/reference/features.html) · [Second-edition contents](https://web.mit.edu/rust-lang_v1.25/arch/amd64_ubuntu1404/share/doc/rust/html/book/second-edition/index.html) · [Current Book](https://doc.rust-lang.org/stable/book/).
