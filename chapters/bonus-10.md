# Bonus 10. Writing API documentation with rustdoc and doctests

**Historical scope:** First online edition, §4.4 Documentation.

This optional chapter restores substantive material from an earlier online Rust Book; it teaches the feature using modern Rust 2024 idioms. It is not part of the official current textbook numbering.

## Documentation as an executable interface

A public API is more than a type signature: callers need to know behavior, preconditions, failure modes, side effects, and examples. Rust's documentation comments are compiler-recognized attributes that rustdoc can render into linked documentation. Executable code blocks can act as tests, reducing divergence between examples and implementation.

**Why:** In a language with elaborate ownership and trait contracts, callers need a clear explanation of what a function promises. An example that is checked against the real API is more valuable than an untested snippet that looks plausible.

**When:** Document public types and operations, with particular care for invariants, errors and safety contracts. Add a module or crate introduction when several related items must be understood together. Prefer examples demonstrating an important behavior rather than merely repeating a signature.

## Inner and outer documentation

Use /// on a following item and //! on the containing module or crate. Markdown supports headings, links, tables and fenced examples. Use intra-doc links when referencing other Rust items. A function returning Result should describe relevant errors; a function capable of panicking should document the meaningful panic conditions; an unsafe function should explain precisely which caller obligations make it safe.

```rust,ignore
//! Small helpers for packet lengths.

/// Computes the number of whole bytes needed to store a bit count.
///
/// # Examples
///
/// ```
/// use packet_lengths::bytes_for_bits;
/// assert_eq!(bytes_for_bits(9), 2);
/// assert_eq!(bytes_for_bits(16), 2);
/// ```
pub const fn bytes_for_bits(bits: usize) -> usize {
    bits / 8 + (bits % 8 != 0) as usize
}
```


For this library example, create a Cargo library named packet_lengths, place the code in src/lib.rs, and run:

```bash
cargo test --doc
cargo doc --open
```


## Documenting a rejected program

A compile_fail doctest demonstrates that a particular misuse is rejected. It checks failure to compile, not necessarily the precise reason; a typo can make such a test pass accidentally. A no_run example is compiled but not executed, which is useful for examples requiring an unavailable service or potentially blocking operations. An ignore example is normally not compiled or executed and therefore provides weaker evidence.

```rust,ignore
/// An owning buffer.
///
/// A borrow cannot be used after the owner has moved:
/// ```compile_fail
/// let a = String::from("data");
/// let b = a;
/// println!("{a}");
/// drop(b);
/// ```
pub struct Buffer(pub Vec<u8>);
```


Use independent unit or integration tests for extensive behavioral validation and doctests for clear user-facing API scenarios. A documented safety invariant must still be reviewed even when every example passes.

## Publishing and reviewing documentation

Cargo can produce docs for a local crate and its dependencies. docs.rs builds documentation for many published crates. Review generated docs for public API discoverability, correct feature flags, working links and target-specific availability. In libraries, consider checking broken intra-doc links in CI.

**Comparison:** Java's Javadoc, Python docstrings and C/C++ Doxygen serve similar roles. Rustdoc combines structured API docs, trait implementation discovery, intra-doc links and compilation/execution of examples with the same Cargo workflow. None of these tools automatically guarantees that prose is true.

**Pitfall:** A doctest may compile even if the documentation makes a false general claim. Treat each executable example as evidence for a particular behavior, not proof of the entire contract.

## Exam practice and answers

1. **Why are doctests useful?**

   **Answer:** They help keep executable examples compatible with the API.

2. **What does compile_fail prove?**

   **Answer:** Only that the example fails compilation; review whether it fails for the intended reason.

3. **Should a destructor or unsafe function's safety obligations be inferred solely from code?**

   **Answer:** No; document observable behavior and safety requirements explicitly.

## Why this material disappeared from the latest edition

**Which edition removed it?** The second online edition (2017–2018 rewrite, corresponding to the first printed edition) removed this as a standalone first-edition section. It is absent as a separate heading in the Rust 1.25 archived second-edition contents (2018).

**Why was it removed?** No specific author rationale was found. The modern Book discusses documentation comments and examples within testing, Cargo publishing and development tools; comprehensive rustdoc instruction is provided separately. Consolidation is the likely editorial explanation.

**What replaced it?** rustdoc and documentation tests remain. The Rustdoc Book and docs.rs provide expanded guidance and distribution; modern additions include intra-doc links and stronger documentation tooling.

**Sources:** [Historical section](https://web.mit.edu/rust-lang_v1.25/arch/amd64_ubuntu1404/share/doc/rust/html/book/first-edition/documentation.html) · [Rustdoc Book](https://doc.rust-lang.org/rustdoc/) · [Documentation tests](https://doc.rust-lang.org/rustdoc/documentation-tests.html) · [Cargo publishing](https://doc.rust-lang.org/book/ch14-02-publishing-to-crates-io.html) · [Second-edition contents](https://web.mit.edu/rust-lang_v1.25/arch/amd64_ubuntu1404/share/doc/rust/html/book/second-edition/index.html) · [Current Book](https://doc.rust-lang.org/stable/book/).
