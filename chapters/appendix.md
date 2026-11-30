# Appendix — Reference and tools

## A. Keywords

Keywords carry syntactic meaning: let introduces a binding, mut permits mutation, impl defines implementations, trait declares behavior, match selects patterns, async and await describe asynchronous computation, unsafe marks operations with additional safety obligations. Rust 2024 reserves gen. Raw identifiers such as r#type allow some keywords to be used as names, especially for interoperability with older APIs.

## B. Operators and symbols

- & and &mut create references; * dereferences a pointer/reference in unary position and multiplies in binary position.
- :: separates path components; . accesses fields or calls methods.
- ? propagates failure; ! negates a bool, marks a macro call after a name, or denotes the never type in type position.
- .. and ..= represent exclusive and inclusive ranges; .. also omits remaining fields in patterns.
- => separates a pattern and its match arm expression; -> indicates a return type.
- | introduces closure parameters or alternatives in patterns, depending on context.

## C. Derivable traits

Debug enables developer-oriented formatting. Clone performs explicit duplication; Copy permits implicit copying and requires Clone. PartialEq compares equality; Eq additionally requires reflexivity. PartialOrd may have incomparable values; Ord specifies a total ordering. Hash must agree with equality. Default provides a conventional default value. Not all traits are derivable for every field type.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
struct Coordinate { x: i32, y: i32 }
fn main() {
    let origin = Coordinate::default();
    assert_eq!(origin, Coordinate { x: 0, y: 0 });
}
```

## D. Useful development tools

cargo fmt formats source, cargo clippy reports idiomatic and suspicious patterns, cargo test executes tests, cargo doc --open renders API docs, and rust-analyzer provides editor analysis. Miri can detect some undefined behavior in interpreted Rust executions; it is not a general proof of safety. Use compiler diagnostics as hypotheses to investigate, not as a replacement for understanding.

## E. Editions

2015, 2018, 2021 and 2024 are source-language editions. Crates from multiple editions can interoperate. Use cargo fix --edition to help migrate before changing the manifest; inspect the resulting code and rerun tests.

## F. Translations

See the official book's [translations page](https://doc.rust-lang.org/book/appendix-06-translation.html). Translated editions may lag behind the latest source.

## G. How Rust is made and nightly Rust

The Rust project uses RFCs and language/library/compiler teams to evolve the ecosystem. Nightly exposes experimental features under feature gates; beta tests the next stable release. Prefer stable for ordinary course exercises. Select an installed toolchain with cargo +nightly or rustup override set when deliberately testing an unstable feature.
