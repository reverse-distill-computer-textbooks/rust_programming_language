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

**Why this feature exists.** Object-oriented design attempts to organize state and behavior while hiding implementation details and supporting abstraction. Rust supports these goals through structs, enums, methods, traits and module privacy. It does not require inheritance from a universal object type or a class hierarchy. Composition lets a type contain another value and reuse behavior through explicit delegation or trait implementations.

**When to use it.** Use structs and methods when a domain has persistent state and related operations. Keep fields private when exposing them would allow invalid states. Compose smaller types instead of introducing inheritance-like hierarchies by default. Use traits when several types must obey a common interface, and use enums when the possible variants are closed and known. A simple function is often preferable when there is no meaningful object state.

**How Rust compares with earlier languages.** Java and C++ support class inheritance, with different allocation, dispatch and lifetime models. Python supports dynamic object behavior and multiple inheritance. Rust borrows familiar ideas such as encapsulation and polymorphism while favoring composition, algebraic types and explicit resource ownership. It supports both statically selected generic behavior and runtime dispatch, without requiring all objects to be heap-allocated or garbage-collected.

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

**Why this feature exists.** A generic function knows its concrete type at compile time, but applications sometimes need to store or choose different implementations behind one interface at runtime. A trait object erases the concrete type while retaining access to dyn-compatible methods, typically through a data pointer and a virtual method table. This enables open-ended extension without placing every possible implementation in a single enum.

**When to use it.** Use `&dyn Trait` when borrowing a runtime-selected implementation and `Box<dyn Trait>` when owning it. Use generic parameters or `impl Trait` when the concrete type is chosen at compile time and static dispatch is beneficial. Use an enum for a closed set of alternatives when exhaustive matching is valuable. Keep object-facing traits dyn-compatible; methods with generic type parameters or unrestricted uses of `Self` can prevent object use. Add `Send` or `Sync` bounds where erased implementations cross thread boundaries.

**How Rust compares with earlier languages.** Java interface references and C++ abstract base classes provide familiar dynamic-dispatch mechanisms. Rust trait objects provide related runtime behavior without requiring implementation inheritance or a shared class layout for all values. Dynamic dispatch is a deliberate type choice rather than the default for every method call. It can involve indirection and restrict some optimizations, but may simplify plugin architectures, heterogeneous collections, and runtime configuration.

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

**Why this feature exists.** Stateful objects often permit operations only in particular states. A runtime state pattern moves state-specific behavior into a separate representation, avoiding scattered conditional checks. Rust additionally supports modeling a closed state machine as an enum or encoding states in distinct types. Typestate can make an invalid transition impossible to express through the safe API, rather than detecting it only after execution.

**When to use it.** Use an enum and `match` for a known finite state machine, such as a protocol parser or device controller. Use trait objects when independently developed implementations must add new states or behaviors. Consider typestate when transitions are essential to safe use, for example an initialized device versus an uninitialized one, or an unfinished builder versus a completed resource. Use runtime validation when a state is genuinely determined by external data and cannot be encoded conveniently at compile time.

**How Rust compares with earlier languages.** Traditional object-oriented languages often implement the state pattern through inheritance and virtual dispatch; functional languages commonly use algebraic data types to express state transitions. Rust supports both styles and adds ownership-based consuming transitions: a method can consume the old state and return a new type, preventing reuse of the previous binding. This is particularly useful for resource protocols, but too many type-level states can complicate APIs when ordinary runtime matching is sufficient.

## Exam practice and answers

1. **Is Rust class inheritance supported?**

   **Answer:** No; use composition and traits.

2. **Why can Vec&lt;Box&lt;dyn Draw&gt;&gt; hold different concrete types?**

   **Answer:** Each box contains a trait object of a common erased type.

3. **What does typestate buy?**

   **Answer:** Invalid state transitions can be rejected at compile time.
