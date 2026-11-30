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

## Exam practice and answers

1. **Why is Option&lt;i32&gt; not i32?**

   **Answer:** It includes a None state.

2. **Why is a guarded Some arm insufficient?**

   **Answer:** The guard can be false.

3. **What must let-else's else do?**

   **Answer:** Diverge.
