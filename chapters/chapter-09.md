# 9. Error Handling

**Study goal:** explain the mechanisms, trace examples, and predict errors. Blocks marked `rust` are standalone; `rust,ignore` requires setup or is a fragment.

## 9.1 Unrecoverable Errors with panic!

panic! signals a failure outside normal Result handling. Typical builds unwind the current thread's stack, running destructors, or abort if configured. RUST_BACKTRACE=1 helps locate the failure. Bounds checks may panic; this is controlled failure, not undefined behavior. An unconditional out-of-bounds expression may be rejected by a lint at compile time. Do not rely on panic recovery as a general error-handling strategy.

```rust
fn main() {
    let data = [4, 6];
    assert_eq!(data.get(2), None);
    // Indexing an invalid runtime index would panic.
}
```

**Why this feature exists.** A panic signals that continuing along the current execution path is not appropriate. It is a deliberately different mechanism from a normal recoverable error: an invariant has been violated, an assertion failed, or a library has encountered a condition it documents as exceptional. Depending on the build configuration and platform, a panic can unwind through stack frames or abort the process. Unwinding performs cleanup of many owned values, but panic recovery is not a substitute for application error handling.

**When to use it.** Use `assert!` or `panic!` to detect internal logic violations, unreachable states that truly indicate a bug, and failed test expectations. Avoid panic for malformed input, missing files, timeouts, and routine resource failures when callers can respond. Document panic conditions in public APIs. An executable may choose to terminate after reporting an error, but a reusable library should generally let its caller decide. Be aware that catching panics does not make arbitrary partially completed operations safe to resume.

**How Rust compares with earlier languages.** C often terminates with `abort` or signals failure through return codes; invalid memory access can cause undefined behavior instead of a guaranteed diagnostic. C++ and Java have exception mechanisms that may represent both routine failures and bugs. Rust separates ordinary typed errors from panics and makes checked operations such as indexing fail predictably rather than allowing out-of-bounds memory access in safe code. Panics still can be undesirable in robust or real-time applications, and safe Rust does not guarantee a program never panics.

## 9.2 Recoverable Errors with Result

Result&lt;T,E&gt; contains either Ok(T) or Err(E). match can handle specific errors; unwrap and expect panic on Err. The ? operator extracts Ok and returns early on Err, converting the error through From when applicable. Option's ? analogously propagates None in compatible functions. The operator does not swallow errors. Preserve meaningful failure context across API boundaries.

```rust
fn read_number(s: &str) -> Result<u32, std::num::ParseIntError> {
    let n = s.trim().parse::<u32>()?;
    Ok(n.saturating_add(1))
}
fn main() {
    assert_eq!(read_number(" 9 "), Ok(10));
    assert!(read_number("bad").is_err());
}
```

**Why this feature exists.** Fallible operations have two possible categories of outcome, and a sum type expresses that fact in the function signature. `Result<T,E>` carries either a successful value or an error value of a specified type. It makes error handling composable: `?` propagates failure, `map` transforms success, and `map_err` adapts failure. An error type can describe what went wrong without hiding the choice in an undocumented sentinel or a separate global status variable.

**When to use it.** Return `Result` for failures the caller may handle, such as network errors, invalid input and unavailable resources. Return `Option` for ordinary absence without a meaningful error explanation. Use `?` when the current function cannot resolve a failure and should pass it upward; use `match` when it can retry, substitute a fallback, or distinguish errors. Design library error types that allow callers to make decisions; include contextual information at application boundaries. Avoid discarding errors or calling `unwrap()` merely to make a program compile.

**How Rust compares with earlier languages.** C APIs commonly return error codes or null pointers and may set `errno`; callers can accidentally ignore the status. Java checked exceptions also expose some failures in signatures but use nonlocal exception control flow; Python and most C++ exception APIs do not statically enumerate every failure. Rust models ordinary errors as values, borrowing from functional languages, and uses `?` to make propagation concise without a mandatory exception mechanism. An explicit `Result` can be stored, transformed, tested and pattern-matched like other data.

## 9.3 To panic! or Not to panic!

Library functions generally return expected failures so callers decide what to do. Panics are suitable for broken internal invariants or tests. A validated type can enforce an invariant at construction; private fields prevent invalid construction from other modules. Document panic conditions. Avoid unwrap on untrusted input. For quick prototypes, expect can help identify an assumption, but reconsider it for production.

```rust
struct Percent(u8);
impl Percent {
    fn new(n: u8) -> Result<Self, &'static str> {
        if n <= 100 { Ok(Self(n)) } else { Err("outside range") }
    }
}
fn main() {
    assert_eq!(Percent::new(90).unwrap().0, 90);
    assert!(Percent::new(101).is_err());
}
```

**Why this feature exists.** The distinction is about the meaning of a failure, not whether it is technically possible. An invalid user-supplied port is expected input, whereas an internally generated port violating a proven invariant suggests a programming error. Good API design makes illegal states difficult to construct, so repeated runtime checks are replaced by validation at the boundary and a type that preserves the validated property.

**When to use it.** Use `expect` in examples, tests, or startup code only when termination is an intentional policy and the message explains the assumption. Prefer a private validated type with a fallible constructor when many downstream functions share a precondition. For instance, convert external text into a validated configuration once instead of repeatedly checking it inside algorithms. Keep error decisions close to the layer that knows how to respond. A library should not normally exit the caller's process.

**How Rust compares with earlier languages.** Defensive programming in C and C++ often relies on assertions, error-code conventions, and careful documentation. Managed languages can enforce constructor invariants, too. Rust strengthens this approach with private fields, ownership, and typed outcomes that callers must explicitly handle or propagate. A type system cannot prove every business rule, but a validated type can make invalid states unreachable through its safe public API.

## Exam practice and answers

1. **What happens when ? sees Err?**

   **Answer:** It returns from the enclosing compatible function with the error.

2. **Why return Result for file reading?**

   **Answer:** Missing or inaccessible files are normal environmental failures.

3. **When is unwrap defensible?**

   **Answer:** When an invariant guarantees success or failure intentionally fails a test.
