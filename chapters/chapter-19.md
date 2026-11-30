# 19. Patterns and Matching

**Study goal:** explain the mechanisms, trace examples, and predict errors. Blocks marked `rust` are standalone; `rust,ignore` requires external setup or is a fragment.

## 19.1 All the Places Patterns Can Be Used

Patterns destructure values in match arms, if let, while let, let bindings, for loops and function parameters. Patterns bind names, match literals, ignore fields or unpack structured data. A for loop uses an irrefutable pattern because every element must bind successfully. while let stops when the pattern fails, useful for repeatedly popping a collection.

```rust
fn show((x, y): (i32, i32)) -> i32 { x + y }
fn main() {
    let mut stack = vec![1, 2, 3];
    let mut sum = 0;
    while let Some(x) = stack.pop() { sum += x; }
    assert_eq!(sum, show((2, 4)));
}
```

**Why this feature exists.** Patterns provide a single structural vocabulary for extracting and checking parts of values. Reusing patterns in bindings, loops, parameters and conditional constructs avoids a separate syntax for every kind of destructuring. Pattern-bound variables have normal Rust types and ownership relationships, so extracting an owned field may move it while matching a reference can borrow its contents.

**When to use it.** Use destructuring `let` when unpacking a tuple or struct whose shape is guaranteed. Use `while let` for repeated optional values, such as popping a stack or consuming a stream-like sequence. Use `match` when alternative shapes matter, and parameter destructuring when the input type is a simple fixed product. Avoid deeply nested patterns that make the source difficult to understand; small helper functions can express complex validations more clearly.

**How Rust compares with earlier languages.** Python supports tuple unpacking and structural matching, and ML-family languages have long treated patterns as fundamental. Modern C++ structured bindings and Java pattern matching offer related features. Rust's patterns combine structural decomposition, static coverage where appropriate, and explicit ownership effects. This means the compiler can reason about both which case occurred and which parts of the original value remain usable.

## 19.2 Refutability: Whether a Pattern Might Fail to Match

An irrefutable pattern matches every value of its type, e.g. a variable or tuple of variables. A refutable pattern may fail, e.g. Some(x) on Option&lt;T&gt;. Plain let, parameters and for require irrefutable patterns. match can use refutable arms because it covers all possibilities. let-else supports a refutable pattern and requires a diverging else. Do not confuse a compile-time match coverage check with a runtime guard.

```rust
fn parse(x: Option<i32>) -> i32 {
    let Some(n) = x else { return 0; };
    n
}
fn main() { assert_eq!(parse(None), 0); }
```

**Why this feature exists.** A plain binding must produce initialized variables for every value allowed by its type. Refutability distinguishes patterns that always succeed from those that may fail. The language rejects refutable patterns in contexts with no failure path, preventing a variable from being used when a matching value was never extracted. Conditional patterns provide explicit control flow for the cases that do not match.

**When to use it.** Use ordinary `let` for an irrefutable binding and `if let`, `while let`, or `match` for refutable patterns. Use `let ... else` when the surrounding function or loop can exit early on failure and the successfully extracted variable should remain available afterward. Avoid `unwrap` just to convert an optional value into a binding; choose a deliberate failure policy. Think about whether the type itself can encode a guaranteed shape instead of repeatedly checking the same condition.

**How Rust compares with earlier languages.** C often checks discriminants or status codes manually before accessing payloads, while dynamically typed languages may raise a runtime unpacking exception when a shape is unexpected. Functional languages distinguish refutable and irrefutable patterns in various ways. Rust applies this distinction during static checking and integrates it with definite initialization, ensuring that a binding introduced by a pattern is valid on all paths that can reach its later use.

## 19.3 Pattern Syntax

Patterns support literals, alternatives with |, inclusive ranges, tuple/struct/enum destructuring, _ and .., match guards, and @ bindings that capture a value while testing a subpattern. A bare identifier generally binds a new variable, potentially shadowing an outer value. Guards compare with an outer variable without accidentally shadowing it. Binding by value can move non-Copy data; matching a reference uses match ergonomics to borrow its contents. Rust 2024 restricts explicit binding modifiers in patterns with non-move default binding modes.

```rust
fn classify(n: Option<i32>) -> &'static str {
    match n {
        Some(x @ 1..=9) if x % 2 == 0 => "small even",
        Some(0 | 1) => "zero or one",
        Some(_) => "other",
        None => "missing",
    }
}
fn main() {
    assert_eq!(classify(Some(4)), "small even");
    let label = Some(String::from("ok"));
    if let Some(s) = &label { assert_eq!(s, "ok"); }
    assert!(label.is_some());
}
```

**Why this feature exists.** Pattern syntax makes it possible to describe a set of values structurally instead of writing long Boolean expressions and extraction code. Ranges, alternatives, ignored fields, and binding patterns express which shape matters; guards add predicates that cannot be expressed directly as patterns. The compiler can analyze structural coverage, but it generally does not prove arbitrary Boolean guard conditions exhaustive.

**When to use it.** Use patterns to classify enums, protocol fields, tokens, and records with meaningful shapes. Use `@` when a value should both match a structural restriction and be retained for use. Use a guard for relationships to runtime values or predicates such as comparing two fields. Remember that a bare identifier often introduces a new binding rather than comparing an existing variable. Match by reference when a payload must remain owned by its original variable, and use explicit ignored fields when only part of a structure is relevant.

**How Rust compares with earlier languages.** C switch cases generally compare discrete scalar values; modern Java and Python provide richer structural matching, while Haskell and ML have long supported algebraic patterns. Rust's match syntax combines these concepts with exhaustiveness and ownership checking. It enables compiler-checked dispatch over structured native values without unchecked casts or manually coordinated discriminants. Guards and wildcard arms still need careful design because they may obscure missing logical cases.

## Exam practice and answers

1. **Why does let Some(x) = value fail for Option?**

   **Answer:** The pattern is refutable; None is possible.

2. **Does _ bind a variable?**

   **Answer:** No, it ignores the matched value.

3. **How can you compare an arm value to a pre-existing variable?**

   **Answer:** Use a new binding with a match guard.
