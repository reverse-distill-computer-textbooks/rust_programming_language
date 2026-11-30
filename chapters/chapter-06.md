# 6. Enums and Pattern Matching

**Study goal:** explain the underlying mechanisms, predict program behavior, and implement small solutions without relying on memorized syntax. Examples marked `rust` are standalone; `rust,ignore` indicates a fragment or external setup.

## 6.1 Defining an Enum

An enum is a sum type: exactly one variant is active. Variants can carry different shapes, preventing impossible combinations of nullable fields or magic integers. Option&lt;T&gt; contains Some(T) or None, so absence is explicit. Enums support methods and traits. Do not assume a particular memory layout without an appropriate representation guarantee.

```rust
enum Command { Stop, Move { dx: i32, dy: i32 }, Text(String) }
fn main() {
    let actions = [Command::Stop, Command::Move { dx: 1, dy: 2 }, Command::Text("ok".into())];
    for action in actions {
        match action {
            Command::Stop => println!("stop"),
            Command::Move { dx, dy } => println!("{dx},{dy}"),
            Command::Text(s) => println!("{s}"),
        }
    }
}
```

**Why this feature exists.** Algebraic sum types represent mutually exclusive alternatives and associate only the relevant data with each variant. That prevents invalid combinations such as a network response marked successful while carrying an unrelated error payload. `Option` makes absence explicit without relying on a null pointer or magic sentinel. Some representations can even exploit unused bit patterns, but that optimization is not a universal layout guarantee.

**When to use it.** Use an enum when a finite set of cases belongs to one conceptual type: protocol commands, compiler tokens, parser results, connection states, or measurements. Use `Option<T>` when a value can legitimately be absent and `Result<T,E>` when callers need an explanation for failure. Choose a trait object instead when new variants must be introduced by independent implementations without modifying a central enum.

**How Rust compares with earlier languages.** C commonly models tagged unions with a separate discriminant and union; keeping them consistent is a manual obligation. Java sealed types and modern C++ `std::variant` offer related ways to model alternatives, while ML-family languages long used algebraic data types. Rust combines compact value representations, pattern matching, exhaustiveness and ownership checks. The key advance is not that Rust invented enums, but that these facilities are idiomatic in low-level code.

## 6.2 The match Control Flow Construct

match selects the first matching arm. Patterns destructure and introduce bindings. All cases must be covered; _ discards data while a named catch-all captures it. Arms must have compatible result types. Matching owned data may move it; match on a reference to preserve ownership. A guard can fail and therefore does not establish exhaustiveness.

```rust
fn describe(x: Option<i32>) -> &'static str {
    match x {
        Some(n) if n < 0 => "negative",
        Some(0) => "zero",
        Some(_) => "positive",
        None => "missing",
    }
}
fn main() { assert_eq!(describe(Some(-1)), "negative"); }
```

**Why this feature exists.** When behavior depends on a domain state, checking every possibility manually is fragile. Exhaustive matching lets the compiler report missing cases when an enum gains a new variant. Destructuring binds relevant payloads directly, avoiding unsafe casts, parallel status variables, and repeated property lookups. The distinction between moving and borrowing a scrutinee also determines what resources remain available after the match.

**When to use it.** Use `match` when several outcomes each require distinct behavior or you want compiler-enforced handling of future variants. Prefer explicit variant names to `_` when changes to the domain should trigger compiler errors. Use `_` for truly irrelevant remaining cases, not to silence a missing error path. Match `&value` when you need to inspect non-Copy payloads without consuming the original.

**How Rust compares with earlier languages.** C switch statements traditionally support integral values and have fall-through semantics unless interrupted. Java has developed richer switch expressions and pattern matching; Python has structural matching but usually checks coverage only through external analysis. Rust matches structured values exhaustively at compile time, and match arms do not implicitly fall through. It also catches ownership mistakes in payload extraction that a purely dynamic match cannot detect.

## 6.3 Concise Control Flow with if let and let-else

if let handles one pattern and an optional else. let-else introduces successful bindings into the surrounding scope, but its else must diverge via return, break, continue or panic. This supports early validation and avoids deeply nested conditionals. Unlike match, if let can intentionally omit cases.

```rust
fn twice(x: Option<i32>) -> Option<i32> {
    let Some(n) = x else { return None; };
    Some(n * 2)
}
fn main() {
    if let Some(n) = twice(Some(3)) { assert_eq!(n, 6); }
}
```

**Why this feature exists.** Not every branch needs a full exhaustive match. Many operations care about one successful shape and treat all other cases uniformly. `if let` makes this intent readable; `let ... else` addresses guard-clause code by placing the valid binding in the remaining scope, avoiding a long nested success branch.

**When to use it.** Use `if let` for optional actions such as logging a present value, `while let` for repeated extraction, and `let ... else` for preconditions that cause an early return or continue. Use full `match` when distinguishing failure variants or when future variants should be detected. Use `?` for straightforward propagation of a compatible `Result` or `Option`, and `let ... else` when the fallback needs custom behavior.

**How Rust compares with earlier languages.** C and Java commonly use null checks followed by extraction or casts. Python allows tuple unpacking and structural pattern matching; Swift and Kotlin have their own optional-handling constructs. Rust's syntax combines type refinement through a pattern with compile-time initialization rules. Requiring the `else` branch to diverge ensures that a binding used later was actually initialized by a successful match.

## Exam practice and answers

1. **Why is Option&lt;i32&gt; not i32?**

   **Answer:** It includes a None state.

2. **Why is a guarded Some arm insufficient?**

   **Answer:** The guard can be false.

3. **What must let-else's else do?**

   **Answer:** Diverge.
