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

## Exam practice and answers

1. **What happens when ? sees Err?**

   **Answer:** It returns from the enclosing compatible function with the error.

2. **Why return Result for file reading?**

   **Answer:** Missing or inaccessible files are normal environmental failures.

3. **When is unwrap defensible?**

   **Answer:** When an invariant guarantees success or failure intentionally fails a test.
