# Rust Editions Guide: 2018 vs 2021 vs 2024 Textbook Deltas

*Covers Appendix E & Cross-Edition Chapter Mapping across all 3 textbooks in `learning/textbooks/RustProgrammingLanguage/`.*

## What It Is & Why It Exists

Every ~3 years Rust releases a **new Edition** (`2015`, `2018`, `2021`, `2024`) to introduce clearer ergonomics or reserve keywords *without* fragmenting the ecosystem: crates on `edition = "2018"`, `"2021"`, and `"2024"` link cleanly inside the same Cargo build!

If your university course, lab starter repo, or exam uses an older or newer print of *The Rust Programming Language*, this guide keeps every chapter difference straight.

## Textbook Edition Comparison Map

| Textbook Version | Rust Edition | Key Structural & Language Highlights |
| --- | --- | --- |
| **1st Print (2018/2019)** (`rust_programming_language_2018_9MB.pdf`) | **2018** | Original Ch. 1–20 order: Ch. 17 = OOP, Ch. 18 = Patterns, Ch. 19 = Advanced, Ch. 20 = Web Server. Introduces **NLL** & `crate::` modules. |
| **2nd Edition (Dec 2022)** (`rust_programming_language_2nd_ed.epub`) | **2021** | Same Ch. 1–20 numbering; adds **disjoint closure field capture**, `[T; N]::into_iter()` owned values, **`TryFrom`/`TryInto`/`FromIterator` in prelude**, resolver v2. |
| **3rd Ed. Official** (`rust_programming_language_3rd_ed_official.html`) | **2024** | **Inserts brand-new Ch. 17 (*Async, Await, Futures, Pin & Streams*)!** Shifts OOP -> Ch. 18, Patterns -> Ch. 19, Advanced -> Ch. 20, Web Server -> Ch. 21. Adds `let ... else` (Ch. 6.3), RPIT `+ use<..>`, `unsafe extern`, & `unsafe_op_in_unsafe_fn`. |

### Critical Syntax & Semantic Deltas Tested Across Editions

| Feature | Rust 2018 | Rust 2021 | Rust 2024 |
| --- | --- | --- | --- |
| **Closure struct capture** | Captures entire struct `&pair` | **Disjoint fields** (`&pair.a` only!) | Disjoint fields |
| **`for x in [s1, s2]` (array)** | Yields `&String` via autoderef! | Yields owned **`String`** | Yields owned `String` |
| **`TryFrom` / `TryInto` import** | Requires `use std::convert::...` | **In prelude automatically** | In prelude |
| **`-> impl Trait` lifetimes (RPIT)** | Captures only explicitly mentioned lifetimes | Same | **Captures ALL in-scope lifetimes by default** (use `+ use<..>` to narrow!) |
| **`let Some(x) = e else { ... }`** | Not available yet (`if let` / `match`) | Stabilized late 2021 (Rust 1.65) | Highlighted in **Ch. 6.3** |
| **`unsafe fn` body & `extern` blocks** | Unsafe ops allowed directly inside `unsafe fn`; `extern "C"` safe to write | Same | Requires explicit inner `unsafe { ... }` block & **`unsafe extern "C"`** |
| **`gen` keyword & Cargo resolver** | `gen` is identifier; resolver v1 | `gen` is identifier; resolver v2 | **`gen` reserved keyword**; Cargo resolver v3 |

## Worked Walkthrough (`rust_editions_comparison.rs`)

In [the source module](#/rust_editions_comparison?tab=source):
1. `edition_deltas()` summarizes the three editions cleanly.
2. `array_owned_iteration_and_tryfrom()` iterates `[String; 3]` by value via `.into_iter()` (yielding owned `String`s directly!) and calls `300i32.try_into()` without importing `std::convert::TryInto` — both Rust 2021+ features preserved in Rust 2024.

Review [Closures & Disjoint Captures](#/closures_and_captures), [Traits & RPIT `use<..>`](#/traits_and_dispatch), [Async, Futures & Pin](#/async_futures_pin), and [Unsafe Rust](#/unsafe_rust_ffi) for deep dives into each edition milestone.

## Exam Practice Questions

1. **Question:** A student writes `let nums = [10, 20]; for x in nums { let y: i32 = x; }` and sees a type mismatch error under `edition = "2018"` if `[String; 2]` is used (`expected String, found &String`), whereas it compiles cleanly under `edition = "2021"` and `"2024"`. Why?
<details><summary>Show Answer &amp; Explanation</summary>

Before Rust 2021, `[T; N]` did not implement `IntoIterator` directly by value for backwards compatibility with slice autoderef, so `.into_iter()` on an array resolved via `&[T]` and yielded **`&T`**. Starting in **Rust 2021**, `[T; N]` implements `IntoIterator` directly so `for x in array` moves/copies owned **`T`** elements (consistent with `Vec<T>`).

</details>

2. **Question:** Which chapter number covers **Object-Oriented Programming (`dyn Trait`)** and which chapter covers **Async/Await (`Pin`, `Stream`)** in the **3rd Edition Official (2024)** vs the **2nd Edition (2022)** of the textbook?
<details><summary>Show Answer &amp; Explanation</summary>

- **2nd Edition (2022) & 2018 Print:** OOP (`dyn Trait`) is **Chapter 17**; there is **no dedicated Async chapter** (Chapters 18–20 cover Patterns, Advanced Features, and the Web Server).
- **3rd Edition Official (2024):** **Chapter 17** is the new chapter on **Async, Await, Futures, Streams, and `Pin`**, shifting OOP to **Chapter 18**, Patterns to **Chapter 19**, Advanced Features to **Chapter 20**, and the Multithreaded Web Server to **Chapter 21**.

</details>
