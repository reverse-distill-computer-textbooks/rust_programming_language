# Automated Testing, Panics, Result Tests & Test Organization

*Covers Ch. 11 (Writing Automated Tests) across Rust 2018, 2021, and 2024 editions.*

## What It Is & Why It Exists

Rust builds first-class automated testing directly into `cargo test`, eliminating external test frameworks for core workflows. Tests assert functional behavior, verify panic contracts (`#[should_panic]`), run `///` documentation code examples as live tests, and enforce public vs private module boundaries cleanly.

## Core Rules for Exams

### 1. Assertions & Test Signatures
- `assert!(cond)`, `assert_eq!(left, right)`, `assert_ne!(left, right)`: `assert_eq!` / `assert_ne!` print both values using `Debug` (`{:?}`) on failure, requiring operands to implement `PartialEq + Debug`.
- **Custom Failure Messages:** Extra trailing arguments forward straight to `format!` (`assert_eq!(a, b, "expected {a} == {b}")`).
- **`#[should_panic(expected = "...")]`:** Passes **if and only if** the test panics *and* the panic payload message contains the exact `expected` substring (preventing false passes when a test panics for the *wrong* bug!).
- **`Result<(), E>` Return in `#[test]`:** Lets tests propagate errors cleanly using `?`; **cannot** combine `-> Result<(), E>` with `#[should_panic]` on the same test (`assert!(res.is_err())` instead).

### 2. Unit Tests vs Integration Tests vs Doc-Tests
| Test Category | Where It Lives | Compilation Scope | Can Test Private `fn`? |
| --- | --- | --- | --- |
| **Unit tests** | Same source file inside `#[cfg(test)] mod tests { ... }` | Compiled *only* during `cargo test` (`#[cfg(test)]` strips from release binaries!) | **Yes** (child module accesses parent privates!) |
| **Integration tests** | Separate files under top-level `tests/*.rs` | Each `.rs` file compiles as an **independent external crate** | **No** — tests ONLY `pub` library API! (`Binary crates` with only `src/main.rs` CANNOT be imported by `tests/`!) |
| **Doc-tests** | Markdown ```` ``` ```` blocks inside `///` library comments | Compiled & run separately during `cargo test` | **No** (runs as external caller) |

### 3. Essential `cargo test` Flags
- `cargo test name_substr` — runs all tests whose path/name contains `name_substr`.
- `cargo test -- --test-threads=1` — runs tests sequentially when tests share global environment/filesystem state (default is parallel threads).
- `cargo test -- --show-output` — prints `println!` output even from *passing* tests (normally captured and hidden unless failing).
- `cargo test -- --ignored` — runs tests marked `#[ignore]`.

## Worked Walkthrough (`automated_testing.rs`)

In [the source module](#/automated_testing?tab=source):
1. `result_returning_test_works_with_question_mark() -> Result<(), String>` uses `BoundsCheck::try_new(55)?` cleanly without `.unwrap()`.
2. `panics_with_expected_substring` uses `#[should_panic(expected = "between 1 and 100")]` to verify `BoundsCheck::new(150)` panics for the exact range violation, not an unrelated index bug.
3. Also note how [tests/consistency.rs](#/automated_testing?tab=source) in *this* repository is itself an integration test importing `use trpl_notes::...` using ONLY the crate's `pub` API!

## Common Exam Pitfalls

1. **Integration tests importing a binary-only crate (`src/main.rs` without `src/lib.rs`):** Fails! Only a library crate (`src/lib.rs`) exports items to `tests/*.rs`, which is why Ch. 12 moves logic into `lib.rs` leaving `main.rs` thin.
2. **Omitting `#[cfg(test)]` on an inline test module helper:** Causes test-only helpers and imports to bloat production release binaries (or fail compilation if dev-dependencies are used).
3. **Writing `#[should_panic]` without `expected = "..."`:** Passes even if the test panics from `todo!()` or an unintended slice out-of-bounds panic before the actual assertion!

## Exam Practice Questions

1. **Question:** A student writes all application code in `src/main.rs` (no `src/lib.rs`) and adds `tests/integration.rs` to test helper functions. Why does `tests/integration.rs` fail to import functions from the crate, and what is the idiomatic fix?
<details><summary>Show Answer &amp; Explanation</summary>

Each file in `tests/*.rs` is compiled as an external crate that can depend ONLY on the package's **library crate (`src/lib.rs`)**; binary crates (`src/main.rs`) expose no linkable public API to integration tests. The idiomatic fix (Ch. 11.3 / Ch. 12) is to put core types and functions cleanly in `src/lib.rs` marked `pub`, and keep `src/main.rs` as a thin wrapper calling the library.

</details>

2. **Question:** Why does a `#[test]` inside `#[cfg(test)] mod tests` succeed in calling a non-`pub` helper function from the same file, whereas a `///` doc-test on a `pub` function fails if it touches private items?
<details><summary>Show Answer &amp; Explanation</summary>

`mod tests` is a **child module** inside the library crate, and Rust's privacy rules allow child modules to access private items in ancestor modules. Doc-tests (`///`) and `tests/*.rs` integration tests compile as **external crates**, so they can call only `pub` items.

</details>
