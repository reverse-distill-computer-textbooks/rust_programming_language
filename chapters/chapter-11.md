# 11. Writing Automated Tests

**Study goal:** explain the mechanisms, trace examples, and predict errors. Blocks marked `rust` are standalone; `rust,ignore` requires setup or is a fragment.

## 11.1 How to Write Tests

A test is a function marked #[test] that passes when it returns normally and fails when it panics or returns an Err. assert! tests a condition; assert_eq! and assert_ne! compare values and print diagnostic context. #[should_panic(expected = ...)] checks a particular panic message; overly broad panic tests can pass for unrelated failures. Tests should cover normal cases, boundaries, and invalid inputs.

```rust,ignore
fn bounded(x: i32) -> i32 { x.clamp(0, 100) }
#[test]
fn boundaries() {
    assert_eq!(bounded(-1), 0);
    assert_eq!(bounded(50), 50);
    assert_eq!(bounded(101), 100);
}
fn main() {}
```

## 11.2 Controlling How Tests Are Run

cargo test builds and runs unit tests, integration tests and doctests as appropriate. Tests normally execute concurrently; avoid shared mutable global state and collisions on files. Arguments before -- are Cargo options; after -- they are passed to the test harness. Filters match test names. #[ignore] skips costly tests by default; --ignored runs those tests. --show-output displays captured output.

```bash
cargo test boundaries
cargo test -- --test-threads=1
cargo test -- --show-output
cargo test -- --ignored
```

## 11.3 Test Organization

Unit tests commonly live in a #[cfg(test)] child module and can inspect private implementation through ancestor access. Integration tests under tests/ compile as separate crates and exercise the public API. Documentation examples are executable specifications when marked as Rust code. A small library with a thin binary makes integration testing easier. Keep fixtures deterministic.

```rust,ignore
// src/lib.rs
pub fn add(a: i32, b: i32) -> i32 { a + b }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn sum() { assert_eq!(add(2, 3), 5); }
}
```

## Exam practice and answers

1. **Why not rely only on integration tests?**

   **Answer:** Unit tests isolate internal invariants and failures.

2. **How do you test expected panic behavior precisely?**

   **Answer:** Use #[should_panic(expected = "...")] or an explicit Result API.

3. **Can tests depend on execution order?**

   **Answer:** They should not; execution may be parallel.
