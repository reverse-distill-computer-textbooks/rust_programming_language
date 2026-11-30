# Historical edition comparison

## Source basis and terminology

The first online edition used a Syntax and Semantics / Effective Rust structure. The second online edition was a substantial rewrite and was the basis of the first printed edition. The Rust 2018-updated printing subsequently revised the material. Rust 2015, 2018, 2021 and 2024 are language editions, not identical to book edition numbers.

Primary sources and archived snapshots:

- [First-edition table of contents (upstream repository)](https://github.com/rust-lang/book/blob/main/first-edition/src/SUMMARY.md)
- [First-edition archived text, Rust 1.25](https://web.mit.edu/rust-lang_v1.25/arch/amd64_ubuntu1404/share/doc/rust/html/book/first-edition/print.html)
- [Second-edition contents, Rust 1.25](https://web.mit.edu/rust-lang_v1.25/arch/amd64_ubuntu1404/share/doc/rust/html/book/second-edition/index.html)
- [2018-revision title page and change notes](https://android.git.googlesource.com/toolchain/rustc/+/7ae0b87671ff1ece1e974ed036abdd0b57ee972f/src/doc/book/src/title-page.md)
- [Current Rust 2024 Book](https://doc.rust-lang.org/stable/book/)
- [Official Rust Edition Guide](https://doc.rust-lang.org/edition-guide/)

## Coverage matrix

| Earlier topic | Present coverage or successor | Bonus |
|---|---|---|
| const and static (§3.26) | Current Ch. 3 and 20; richer safe global initialization | 1 |
| Casting (§3.29) | Reference, From/TryFrom, byte conversions | 2 |
| Attributes (§3.27), conditional compilation (§4.3) | Distributed examples, Reference, Cargo features | 3 |
| Stack and heap (§4.1) | Current Ch. 4 and 15, layout reference | 4 |
| Choosing your guarantees (§4.8) | Current Ch. 15 and 16; design comparison | 5 |
| FFI (§4.9) | Current Ch. 20 introduction, Rustonomicon | 6 |
| Borrow and AsRef (§4.10) | Standard library conversion/borrow traits | 7 |
| no_std (§4.12) | Embedded Rust Book, core, alloc | 8 |
| Advanced lifetimes (second edition §19.2) | Current Ch. 10, Reference, improved compiler | 9 |
| Documentation (§4.4) | Current Ch. 11 and 14; Rustdoc Book | 10 |
| Historical syntax within error handling, modules, patterns, trait objects | ?, clarified paths, dyn, ..= | 11 |

Other first-edition headings such as universal function call syntax, associated types, unsized types, raw pointers, operator overloading, and procedural macros are already addressed under their modern headings in the main course; release channels are covered in Appendix G. The former glossary, syntax index and bibliography are reference apparatus rather than independent teaching chapters, so they were not reproduced verbatim. This is a substantive-topic comparison of archived contents, not an exhaustive line-by-line comparison of every intervening printing. Where an exact revision or individual editorial motive is not documented, the bonus text reports the earliest checked edition in which the standalone heading was absent and labels the explanation as inference. No still-supported feature is presented as removed from the Rust language solely because its textbook heading disappeared.

## Study guidance

Read the main chapters first. Use the bonus chapters to prepare for systems-oriented exams, read older Rust code, and understand why introductory pedagogy evolved. Each bonus chapter supplies modern examples, questions and answers, historical source links, and an explicit removal/replacement analysis.
