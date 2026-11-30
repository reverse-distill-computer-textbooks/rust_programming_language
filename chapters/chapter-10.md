# 10. Generic Types, Traits, and Lifetimes

**Study goal:** explain the mechanisms, trace examples, and predict errors. Blocks marked `rust` are standalone; `rust,ignore` requires setup or is a fragment.

## 10.1 Generic Data Types

Generics parameterize functions, structs, enums and implementations by types, lifetimes or constants. Rust normally monomorphizes generic code: specialized machine code is generated for concrete instantiations, trading code size for optimization. A type parameter does not automatically support arbitrary operations; use bounds. Methods may be implemented only for types satisfying a constraint or for a particular instantiation.

```rust
struct Pair<T> { first: T, second: T }
impl<T> Pair<T> {
    fn first(&self) -> &T { &self.first }
}
impl<T: PartialOrd> Pair<T> {
    fn bigger(&self) -> &T {
        if self.first >= self.second { &self.first } else { &self.second }
    }
}
fn main() {
    let p = Pair { first: 2, second: 7 };
    assert_eq!((*p.first(), *p.bigger()), (2, 7));
}
```

## 10.2 Defining Shared Behavior with Traits

Traits define behavior that types implement, including default methods and associated items. T: Trait limits admissible instantiations; where clauses make long bounds readable. impl Trait in arguments is shorthand for a generic bound; in return position it hides one concrete return type rather than selecting arbitrary types at runtime. Coherence prevents conflicting implementations. The orphan rule generally requires a local trait or appropriate local type. Static dispatch uses monomorphization; trait objects provide dynamic dispatch (chapter 18).

```rust
trait Score {
    fn points(&self) -> u32;
    fn passed(&self) -> bool { self.points() >= 50 }
}
struct Quiz(u32);
impl Score for Quiz { fn points(&self) -> u32 { self.0 } }
fn report<T: Score>(item: &T) -> bool { item.passed() }
fn main() { assert!(report(&Quiz(75))); }
```

## 10.3 Validating References with Lifetimes

Lifetimes describe relationships between reference validity periods, not how long a value should live. If a function may return either of two borrowed inputs, a common lifetime parameter constrains the result to a period supported by both. Elision generally infers output lifetime from one borrowed input, or the receiver in a method. &'static T references data valid for the entire program; T: 'static instead means T has no required shorter-lived borrowed content. Structs containing references usually need lifetime parameters. Returning a reference to a local owned value is invalid regardless of annotations.

![Overlapping input and output lifetimes](../images/lifetimes.svg)

```rust
fn choose<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}
fn main() {
    let long = String::from("large");
    let short = String::from("x");
    assert_eq!(choose(&long, &short), "large");
}
```

## Exam practice and answers

1. **Does adding 'static make a local String live forever?**

   **Answer:** No. Lifetimes express constraints, not storage duration.

2. **What is monomorphization?**

   **Answer:** Generating specialized code for concrete generic instantiations.

3. **Can impl Trait return two unrelated concrete types depending on a condition?**

   **Answer:** No; use an enum or a trait object instead.

4. **Why does choose need an explicit output lifetime?**

   **Answer:** The output could borrow either input.
