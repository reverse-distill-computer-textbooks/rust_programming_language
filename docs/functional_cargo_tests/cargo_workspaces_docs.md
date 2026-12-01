# CLI Architecture, Cargo Workspaces & Doc Tests

*Covers Ch. 12 (CLI Program) and Ch. 14 (Cargo, Crates.io & Workspaces) across Rust 2018, 2021, and 2024 editions.*

## What It Is & Why It Exists

Textbook Chapters 12 and 14 show how small Rust prototypes scale into clean multi-crate software packages:
- **Separation of concerns (Ch. 12):** Keep `src/main.rs` tiny (parse args, call `run(config)`, route `Err` to `eprintln!` and exit non-zero via `process::exit(1)`) while placing testable logic in `src/lib.rs`.
- **Stdout vs Stderr (`println!` vs `eprintln!`):** Standard output is meant for program results (so shell redirection `prog > out.txt` captures clean output), while diagnostics/errors belong on standard error (`eprintln!`).

## Core Rules for Exams

### 1. Ch. 12 -> Ch. 13 CLI Refactoring Pattern
In Ch. 12, `Config::build(args: &[String])` cloned strings out of `Vec<String>`. In Ch. 13.3, changing `Config::build` to accept `mut args: impl Iterator<Item = String>` (such as `env::args()`) lets `args.next()` **move owned `String` arguments directly** with zero `.clone()` calls and decouples parsing from global OS `std::env::args()` for unit tests!

### 2. Cargo Workspaces (Ch. 14.3)
A **workspace** groups multiple related packages inside one root `Cargo.toml`:
```toml
[workspace]
resolver = "3" # (or "2" in Rust 2021)
members = ["adder", "add_one"]
```
Key workspace exam invariants:
- All member crates **share ONE top-level `Cargo.lock`** and **ONE shared `target/` directory** (preventing duplicate dependency compilation).
- Each member still maintains its own `member/Cargo.toml`, and **inter-member dependencies must be declared explicitly** (e.g., `add_one = { path = "../add_one" }`).
- Running `cargo test` at workspace root tests *all* members unless scoped with `-p crate_name`.

### 3. Documentation Comments (`///` vs `//!`) & `pub use`
- **`///`** documents the **following item** (`fn`, `struct`, `mod`). Code blocks inside `///` are executed automatically as live **doc-tests** by `cargo test`!
- **`//!`** documents the **enclosing item** (commonly the crate root `src/lib.rs` or module header).
- **`pub use`** creates flat top-level aliases in `lib.rs` so consumers import `my_crate::PrimaryColor` directly regardless of deep internal submodules.

## Worked Walkthrough (`cargo_workspaces_docs.rs`)

In [the source module](#/cargo_workspaces_docs?tab=source):
1. `Config::build(mut args: impl Iterator<Item = String>, ignore_case_env: bool)` skips the binary name (`args.next()`) and moves `query` and `file_path` cleanly without allocating copies or panicking on missing args.
2. `add_one(x)` carries a `///` comment with a fenced doctest example (`cargo test --doc` compiles and runs it as an external caller of `trpl_notes`).

See [Packages, Crates & Modules](#/packages_crates_modules) for `pub use` privacy rules and [Cargo & Profiles](#/cargo_and_tooling) for `dev`/`release` flags.

## Common Exam Pitfalls

1. **Expecting workspace crates to share dependencies implicitly:** Even inside one `[workspace]`, Crate A cannot use Crate B or Crate B's third-party dependency `rand` unless Crate A lists it in `A/Cargo.toml`.
2. **Writing `println!("Problem parsing arguments: {err}")`:** Prints error messages into redirected stdout files (`cargo run -- arg > results.txt`) instead of terminal `stderr` (`eprintln!`).

## Exam Practice Questions

1. **Question:** How many `Cargo.lock` files and `target/` directories exist in a Cargo workspace containing 4 member crates, and what happens when Member A wants to call a function in Member B?
<details><summary>Show Answer &amp; Explanation</summary>

There is **1 shared `Cargo.lock`** and **1 shared `target/`** directory at the workspace root so all members unify compatible dependency versions without rebuilding duplicates. However, Member A still **must explicitly declare `member_b = { path = "../member_b" }` in Member A's own `Cargo.toml`** to call Member B's public items.

</details>

2. **Question:** Why does Ch. 12 split a binary package into `src/main.rs` and `src/lib.rs`? Give two engineering/testing reasons.
<details><summary>Show Answer &amp; Explanation</summary>

1. **Integration testing & doc-tests:** Rust integration tests (`tests/*.rs`) and doc-tests can only import a **library crate** (`src/lib.rs`), not a binary-only `src/main.rs`.
2. **Decoupled unit testing & clean error handling:** Putting `Config::build` and `run` in `lib.rs` returning `Result` lets unit tests verify all error paths without `process::exit(1)` killing the test runner.

</details>
