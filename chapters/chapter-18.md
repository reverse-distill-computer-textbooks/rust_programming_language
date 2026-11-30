# 18. Object Oriented Programming Features

**Study goal:** explain the mechanisms, trace examples, and predict errors. Blocks marked `rust` are standalone; `rust,ignore` requires external setup or is a fragment.

## 18.1 Characteristics of Object-Oriented Languages

Rust supports encapsulation through modules and visibility, and combines data with behavior through structs and impls. It does not provide classical class inheritance. Composition and traits express reusable behavior instead. Public interfaces can preserve internal invariants by restricting field access. Polymorphism can be static via generics or dynamic via trait objects.

```rust
mod account {
    pub struct Balance(u64);
    impl Balance {
        pub fn new() -> Self { Self(0) }
        pub fn deposit(&mut self, x: u64) { self.0 = self.0.saturating_add(x); }
        pub fn value(&self) -> u64 { self.0 }
    }
}
fn main() {
    let mut b = account::Balance::new(); b.deposit(12);
    assert_eq!(b.value(), 12);
}
```

## 18.2 Using Trait Objects to Abstract over Shared Behavior

A trait object such as &dyn Draw erases the concrete type while retaining access to a dyn-compatible trait's methods. A pointer to a trait object conceptually includes a data pointer and vtable pointer. Method calls use dynamic dispatch; a Vec&lt;Box&lt;dyn Draw&gt;&gt; can contain different implementations. Generics provide static dispatch and generally require a single concrete element type per vector. A trait with generic methods or unrestricted Self returns is generally not dyn-compatible.

```rust
trait Draw { fn draw(&self) -> &'static str; }
struct Circle; struct Square;
impl Draw for Circle { fn draw(&self) -> &'static str { "circle" } }
impl Draw for Square { fn draw(&self) -> &'static str { "square" } }
fn main() {
    let shapes: Vec<Box<dyn Draw>> = vec![Box::new(Circle), Box::new(Square)];
    assert_eq!(shapes[1].draw(), "square");
}
```

## 18.3 Implementing an Object-Oriented Design Pattern

The state pattern delegates behavior according to an object's current state. In Rust, an enum with exhaustive match often expresses a closed set of states more simply than trait-object delegation. Typestate can encode permitted transitions in distinct types, so invalid operations become compile-time errors. Choose an enum for a known finite state space, trait objects for open extension, and typestate for strong transition invariants.

```rust
struct Draft(String);
struct Published(String);
impl Draft {
    fn publish(self) -> Published { Published(self.0) }
}
impl Published { fn text(&self) -> &str { &self.0 } }
fn main() {
    let d = Draft("exam notes".into());
    let p = d.publish();
    assert_eq!(p.text(), "exam notes");
    // d.text() is impossible: Draft has no text method and was moved.
}
```

## Exam practice and answers

1. **Is Rust class inheritance supported?**

   **Answer:** No; use composition and traits.

2. **Why can Vec&lt;Box&lt;dyn Draw&gt;&gt; hold different concrete types?**

   **Answer:** Each box contains a trait object of a common erased type.

3. **What does typestate buy?**

   **Answer:** Invalid state transitions can be rejected at compile time.
