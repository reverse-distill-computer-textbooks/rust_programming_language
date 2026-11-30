# Rust Programming Language — Exam Study Notes

An independent, college-level companion to the Rust 2024 edition of [The Rust Programming Language](https://doc.rust-lang.org/stable/book/) by Steve Klabnik, Carol Nichols, Chris Krycho, and the Rust Community. It follows all 21 numbered chapters and seven original appendix topics, with eleven optional bonus chapters on historical material. Chapter 2 is a tutorial; the notes group its steps into three learning sections. The reference edition describes Rust 1.98.0 or later (verified November 30, 2026).

**Read online:** [GitHub Pages](https://reverse-distill-computer-textbooks.github.io/rust_programming_language/) once Pages is enabled, or open the Markdown files directly.

## Study method

1. Read each section and explain the underlying invariant. The **Why this feature exists**, **When to use it**, and **How Rust compares with earlier languages** subsections explain design rationale, practical selection criteria, trade-offs, and historical precedents.
2. Predict the output of the example before compiling it.
3. Modify code to deliberately violate the concept; interpret the diagnostic.
4. Answer the exam questions without looking at the solutions.
5. Revisit chapters 4, 10, 15–17, and 20 for ownership and safety.

## Chapters

- [1. Getting Started](chapters/chapter-01.md)
- [2. Programming a Guessing Game](chapters/chapter-02.md)
- [3. Common Programming Concepts](chapters/chapter-03.md)
- [4. Understanding Ownership](chapters/chapter-04.md)
- [5. Using Structs to Structure Related Data](chapters/chapter-05.md)
- [6. Enums and Pattern Matching](chapters/chapter-06.md)
- [7. Packages, Crates, and Modules](chapters/chapter-07.md)
- [8. Common Collections](chapters/chapter-08.md)
- [9. Error Handling](chapters/chapter-09.md)
- [10. Generic Types, Traits, and Lifetimes](chapters/chapter-10.md)
- [11. Writing Automated Tests](chapters/chapter-11.md)
- [12. An I/O Project: Building a Command Line Program](chapters/chapter-12.md)
- [13. Functional Language Features: Iterators and Closures](chapters/chapter-13.md)
- [14. More about Cargo and Crates.io](chapters/chapter-14.md)
- [15. Smart Pointers](chapters/chapter-15.md)
- [16. Fearless Concurrency](chapters/chapter-16.md)
- [17. Fundamentals of Asynchronous Programming: Async, Await, Futures, and Streams](chapters/chapter-17.md)
- [18. Object Oriented Programming Features](chapters/chapter-18.md)
- [19. Patterns and Matching](chapters/chapter-19.md)
- [20. Advanced Features](chapters/chapter-20.md)
- [21. Final Project: Building a Multithreaded Web Server](chapters/chapter-21.md)
- [Appendix — Reference and tools](chapters/appendix.md)

## Historical bonus chapters

These optional chapters restore substantive topics from the first and second online editions that no longer have dedicated coverage in the current Book, plus a legacy-syntax migration guide. They use modern Rust 2024 examples unless marked historical. Each ends with the edition or revision that removed the material, the documented or inferred rationale, and the modern alternatives (or an explicit statement that the feature still exists). Book editions and Rust language editions are distinguished throughout.

- [Bonus 1. Constants, statics, and global state](chapters/bonus-01.md)
- [Bonus 2. Type conversions, casts, coercions, and bit representation](chapters/bonus-02.md)
- [Bonus 3. Attributes and conditional compilation](chapters/bonus-03.md)
- [Bonus 4. The stack, heap, memory layout, and allocation costs](chapters/bonus-04.md)
- [Bonus 5. Choosing your guarantees: ownership, sharing, and enforcement costs](chapters/bonus-05.md)
- [Bonus 6. Foreign function interfaces and cross-language interoperability](chapters/bonus-06.md)
- [Bonus 7. Borrow, AsRef, and generic borrowed interfaces](chapters/bonus-07.md)
- [Bonus 8. Rust without the standard library: bare-metal and embedded systems](chapters/bonus-08.md)
- [Bonus 9. Advanced lifetimes: subtyping, bounds, and trait objects](chapters/bonus-09.md)
- [Bonus 10. Writing API documentation with rustdoc and doctests](chapters/bonus-10.md)
- [Bonus 11. Reading legacy Rust: retired syntax and migration](chapters/bonus-11.md)

See [historical edition comparison and coverage](HISTORY.md) for the selection method, source links, and limitations.

## Local preview

```bash
git clone https://github.com/reverse-distill-computer-textbooks/rust_programming_language.git
cd rust_programming_language
python3 -m http.server 8000
```

Open http://localhost:8000/. Do not use file://; browsers restrict fetching local Markdown files. The reader uses version-pinned CDN-hosted Marked, DOMPurify and highlight.js, so internet access is required. Markdown remains independently readable offline. Use the chapter and section menus, search across all files, copy code, and bookmark section URLs (e.g. #chapter-04/4-2-references-and-borrowing).

## Running examples

Install stable Rust via [rustup](https://rustup.rs/), version 1.98 or later, edition 2024. Save standalone fenced `rust` snippets to main.rs and run `rustc --edition 2024 main.rs` or use a Cargo project. Blocks marked `rust,ignore` need setup (a dependency, interactive input, test harness or multi-file context); follow the surrounding explanation. The async examples use Tokio and futures.

Run `python3 scripts/check_notes.py` for chapter coverage, local image references, and compilation/execution of standalone examples. Use `--structure-only` without rustc. Interactive and dependency-backed examples are excluded.

## GitHub Pages deployment

In Settings → Pages, select **Deploy from a branch**, then **main** and **/(root)**. Save. The .nojekyll file enables straightforward static hosting; no server or build step is required.

## License

MIT for original notes, examples, diagrams and reader. See [LICENSE](LICENSE) and [NOTICE.md](NOTICE.md) for attribution and upstream license terms.
