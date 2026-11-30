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

**Why this feature exists.** Tests make expectations executable rather than implicit in comments or manual demonstrations. A test asserts a property of program behavior and causes the harness to report a failure if it is violated. Rust integrates this mechanism with normal compilation, so tests are compiled and type-checked as Rust code. Assertions, returned errors and deliberately expected panics provide different ways to express outcomes.

**When to use it.** Use unit tests for individual algorithms and boundary cases, including empty input, maximum values and failures. Choose `assert_eq!` when equality and useful diagnostics matter, `assert!` for general predicates, and returned `Result` for convenient fallible setup. Use `should_panic` only when panic is part of the intended contract, preferably with an expected message. Add property tests for invariants over many inputs and integration tests for real interfaces. Passing tests are evidence, not a proof of all behavior.

**How Rust compares with earlier languages.** C and C++ developers often choose a separate framework such as CTest, Catch2 or GoogleTest, and Java commonly uses JUnit. Python includes unittest and has third-party frameworks. Rust ships an integrated test harness and Cargo's test workflow, allowing a simple test to sit beside the implementation without requiring a separate framework. Ownership and type checking also apply to tests, but they do not replace behavioral validation.

## 11.2 Controlling How Tests Are Run

cargo test builds and runs unit tests, integration tests and doctests as appropriate. Tests normally execute concurrently; avoid shared mutable global state and collisions on files. Arguments before -- are Cargo options; after -- they are passed to the test harness. Filters match test names. #[ignore] skips costly tests by default; --ignored runs those tests. --show-output displays captured output.

```bash
cargo test boundaries
cargo test -- --test-threads=1
cargo test -- --show-output
cargo test -- --ignored
```

**Why this feature exists.** A test harness needs to support both rapid feedback and comprehensive regression checks. Selecting tests by name, controlling parallelism, and displaying captured output lets developers diagnose a problem without running an unnecessarily large suite on every edit. Parallel execution can speed up independent tests, but it exposes hidden dependencies on global state, shared files and environmental assumptions.

**When to use it.** Run focused tests while investigating a failure, and run the full suite before integration. Use `-- --nocapture` or `-- --show-output` when diagnostics are relevant. Use one test thread as a diagnostic for shared-state problems, not as a permanent fix for tests that should be independent. Give each test isolated resources and deterministic inputs; avoid arbitrary sleeps for concurrent tests. Mark unusually slow or environment-dependent tests intentionally rather than allowing them to fail unpredictably.

**How Rust compares with earlier languages.** Most modern test frameworks offer filtering, parallel execution and output control. Rust's distinction is the standardized interaction between Cargo and the built-in Rust harness, where arguments before and after `--` target different programs. The framework does not guarantee isolation or execution order. In Rust, just as in C++ or Java, thread-safe code can still exhibit races in logical behavior, so tests need explicit synchronization and reproducible fixtures.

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

**Why this feature exists.** Unit tests, integration tests and documentation tests serve distinct contracts. A unit test can inspect details inside the crate; an integration test compiles as a separate consumer and can normally access only the public interface. Documentation tests ensure that the examples a user copies remain compatible with the actual API. Keeping these levels separate prevents tests from accidentally depending on internal implementation details when they should check observable behavior.

**When to use it.** Place implementation-focused tests in a `#[cfg(test)]` module near their subject. Put public API scenarios in `tests/` and usage examples in rustdoc comments. Keep reusable algorithms in a library crate so the binary and integration tests can share the same interface. If an integration test cannot reach an implementation detail, ask whether it should test that detail at all. Use CI to run the different levels, and make tests independent of developer-specific directories and secrets.

**How Rust compares with earlier languages.** C++ projects may have separate test executables that link implementation libraries; Java tests often use test directories and framework conventions. Rust has standardized crate-based integration tests, module privacy that distinguishes white-box from black-box access, and documentation tests integrated with Cargo. This makes it natural to design tests around crate boundaries rather than widening production visibility simply for test convenience.

## Exam practice and answers

1. **Why not rely only on integration tests?**

   **Answer:** Unit tests isolate internal invariants and failures.

2. **How do you test expected panic behavior precisely?**

   **Answer:** Use #[should_panic(expected = "...")] or an explicit Result API.

3. **Can tests depend on execution order?**

   **Answer:** They should not; execution may be parallel.
