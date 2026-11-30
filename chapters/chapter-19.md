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

## 19.2 Refutability: Whether a Pattern Might Fail to Match

An irrefutable pattern matches every value of its type, e.g. a variable or tuple of variables. A refutable pattern may fail, e.g. Some(x) on Option&lt;T&gt;. Plain let, parameters and for require irrefutable patterns. match can use refutable arms because it covers all possibilities. let-else supports a refutable pattern and requires a diverging else. Do not confuse a compile-time match coverage check with a runtime guard.

```rust
fn parse(x: Option<i32>) -> i32 {
    let Some(n) = x else { return 0; };
    n
}
fn main() { assert_eq!(parse(None), 0); }
```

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

## Exam practice and answers

1. **Why does let Some(x) = value fail for Option?**

   **Answer:** The pattern is refutable; None is possible.

2. **Does _ bind a variable?**

   **Answer:** No, it ignores the matched value.

3. **How can you compare an arm value to a pre-existing variable?**

   **Answer:** Use a new binding with a match guard.
