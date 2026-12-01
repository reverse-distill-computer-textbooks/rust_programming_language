# Error Handling: panic! vs Result<T, E>, ? Operator & Validation Types

*Covers Ch. 9 across Rust 2018, 2021, and 2024 editions.*

## What It Is & Why It Exists

Instead of C's silent integer error codes (easy to forget to check) or Java/C++'s invisible runtime exceptions (any function call might unwind silently), Rust splits failure cleanly into two explicit categories:

1. **Unrecoverable bugs (`panic!`):** Invariant violations, out-of-bounds indexing, unreachable logic errors. Rust **unwinds** the stack cleanly running `Drop` destructors (or **aborts** immediately if `panic = 'abort'` is set in `Cargo.toml` for smaller binaries).
2. **Recoverable expected failures (`Result<T, E>`):** Missing files, bad user input, network timeouts. Errors are **values** checked statically by the compiler (`#[must_use]`).

## Formal Rules & `?` Desugaring

### `Result<T, E>` & The `?` Propagation Operator
```rust
pub enum Result<T, E> {
    Ok(T),
    Err(E),
}
```
When you write `let val = expr?;` inside a function returning `Result<_, OutErr>`, `rustc` roughly desugars it to:
```rust
let val = match expr {
    Ok(v) => v,
    Err(e) => return Err(From::from(e)), // Early return + automatic From conversion!
};
```
**Two crucial exam rules about `?`:**
1. **Automatic `From` conversion:** Because `?` calls `From::from(e)`, a function returning `Result<T, ScoreError>` can use `?` on an expression returning `Result<U, ParseIntError>` *automatically* whenever `impl From<ParseIntError> for ScoreError` exists (or with `Box<dyn std::error::Error>`).
2. **Return type compatibility:** You **cannot** use `?` on a `Result` inside a function returning `Option` (or vice versa), and `fn main()` can use `?` only if its return type is `Result<(), Box<dyn Error>>` (or any `Termination` `Result`)!

### Ch. 9.3 Validation Newtype (`ValidScore` / `Guess` Pattern)
When multiple functions rely on a range invariant (e.g., `score ∈ [0, 100]`), don't re-validate `i32` in every helper function (and don't risk missing a check): wrap a **private field** inside a tuple struct (`pub struct ValidScore(u8);`) whose sole constructor validates bounds once! Once a `ValidScore` exists, every downstream function can rely on the invariant statically.

## Worked Walkthrough (`error_handling.rs`)

In [the source module](#/error_handling?tab=source):
1. `ScoreError` implements `Display`, `std::error::Error`, and `From<ParseIntError>`.
2. Inside `ValidScore::parse(raw)`, `let parsed: i32 = trimmed.parse()?;` propagates `ParseIntError` directly as `ScoreError::NotAnInteger(err)` without manual `match` boilerplate.
3. `average_two_scores(a, b)` parses both strings with `?`, short-circuiting immediately on the first invalid score (`"abc"` or `"110"`).

## Common Exam Pitfalls ("Will It Compile?")

```rust
// TRAP 1: Using `?` in a function that returns `()`
fn read_port() -> u16 {
    let s = "8080".parse::<u16>()?; // ERROR[E0277]: cannot use `?` in function returning `u16`
    s
}

// TRAP 2: Mixing `Option` and `Result` with `?` without `.ok_or(...)` / `.ok()`
fn first_int(s: &str) -> Result<i32, std::num::ParseIntError> {
    let line = s.lines().next()?; // ERROR: `?` on `Option` inside function returning `Result`!
    line.parse()                  // Fix: `s.lines().next().ok_or(...)?` or convert Error types
}
```

## Exam Practice Questions

1. **Question:** How does the `?` operator handle mismatched error types between `foo()?` returning `Result<T, E1>` inside a function returning `Result<U, E2>`?
<details><summary>Show Answer &amp; Explanation</summary>

When `?` branches into `Err(e1)`, it executes `return Err(From::from(e1));`. Therefore it compiles seamlessly as long as `E2: From<E1>` (including `Box<dyn std::error::Error>` or a custom `impl From<E1> for E2`). If no such `From` implementation exists, it is a compile error.

</details>

2. **Question:** Why is `Option<T>` preferred over `Result<T, ()>` when absence has no failure reason, and when should library code return `Result<T, E>` instead of calling `.unwrap()`?
<details><summary>Show Answer &amp; Explanation</summary>

`Option<T>` directly communicates optional presence without a dummy `Err(())`, whereas `Result<T, E>` carries a typed reason why an operation failed. Libraries should almost never `.unwrap()` on external inputs or I/O because panicking takes crash recovery control away from the caller; returning `Result` lets callers retry, substitute defaults, or propagate upward, reserving `panic!`/`.unwrap()` for violated programming invariants ("bugs").

</details>
