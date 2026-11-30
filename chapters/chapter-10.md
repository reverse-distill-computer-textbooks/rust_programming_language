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

**Why this feature exists.** Generics let the programmer express an algorithm independently of the concrete types to which it is applied. Without them, implementations would either be duplicated for each type or use a less precise universal representation. Rust usually monomorphizes generic functions and types: the compiler generates concrete instantiations needed by the program. This gives optimization opportunities comparable to handwritten specialized code, at the possible cost of longer compilation and larger binaries.

**When to use it.** Use generic types when several types share the same structure or algorithm, as in collections, numeric utilities, and transport-independent components. Keep generic parameters meaningful; avoid making an interface generic merely because it can be. Use trait bounds to state the minimum operations needed. Consider dynamic dispatch when runtime-selected implementations, heterogeneous collections or reducing duplication of machine code matter. Measure actual performance rather than assuming monomorphization is always the best trade-off.

**How Rust compares with earlier languages.** C commonly uses macros or `void*` plus callbacks for general algorithms, leaving important contracts outside its type system. C++ templates are also instantiated and can achieve zero-overhead abstractions; concepts now express constraints explicitly. Java generics typically use type erasure and primitive values often require wrappers. Rust's generic functions are statically checked against their declared bounds and work naturally with inline values, ownership, borrowing and lifetimes.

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

**Why this feature exists.** Traits describe a contract independently of the representation of a type. They support polymorphism without imposing a shared base-class layout or inheritance tree. Trait bounds let the compiler check that operations are available for every permitted type, and default methods supply behavior without requiring repeated implementations. Coherence rules restrict overlapping implementations to keep method selection predictable across independently developed crates.

**When to use it.** Define a trait when multiple implementations should satisfy the same behavioral contract, such as writing to a stream, comparing values, or abstracting a testable device interface. Use `impl Trait` or named generic parameters for static dispatch; use a trait object when implementations must be selected at runtime and the trait is dyn-compatible. Prefer small, meaningful contracts to traits that merely mirror one large concrete type. The orphan rules may require a newtype wrapper to connect an external trait and an external type.

**How Rust compares with earlier languages.** Java interfaces support behavioral abstraction, and C++ concepts, abstract classes, and template constraints address related problems. Haskell type classes and ML modules provide important precedents. Rust traits combine compile-time constraints, associated types, default implementations and optional dynamic dispatch without requiring all values to have a managed object header. Traits are not simply Java interfaces: the same mechanism also describes capabilities such as `Copy`, `Send`, `Sync`, and operator behavior.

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

**Why this feature exists.** A lifetime parameter describes how the validity of one reference relates to another. It does not extend a variable's runtime existence, allocate memory, or execute cleanup. The compiler needs these relationships especially when a function might return a reference derived from more than one input, or a struct stores a borrow. Elision rules reduce annotation burden when an unambiguous common pattern applies.

**When to use it.** Rely on lifetime elision for simple functions whose output borrow can be inferred. Add named lifetime parameters when an output can originate from several inputs or a type holds references that must remain valid. Use separate lifetimes when the relationships are actually independent; unnecessarily tying all arguments to one lifetime may make the API too restrictive. Return an owned value when the result must outlive its source. Use `'static` only when the contract genuinely permits it, not as a way to silence an ordinary dangling-reference error.

**How Rust compares with earlier languages.** C and C++ references and pointers can outlive the storage they refer to, and developers must enforce those relationships through design, documentation and analysis. Managed languages usually keep referenced heap objects alive automatically, trading the problem for runtime memory management. Rust expresses many reference validity relationships in its static type system, enabling borrowed data without requiring a tracing garbage collector. Lifetime analysis is conservative: a valid idea may need restructuring before the compiler can prove it safe.

## Exam practice and answers

1. **Does adding 'static make a local String live forever?**

   **Answer:** No. Lifetimes express constraints, not storage duration.

2. **What is monomorphization?**

   **Answer:** Generating specialized code for concrete generic instantiations.

3. **Can impl Trait return two unrelated concrete types depending on a condition?**

   **Answer:** No; use an enum or a trait object instead.

4. **Why does choose need an explicit output lifetime?**

   **Answer:** The output could borrow either input.
