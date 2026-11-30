# 20. Advanced Features

**Study goal:** explain the mechanisms, trace examples, and predict errors. Blocks marked `rust` are standalone; `rust,ignore` requires external setup or is a fragment.

## 20.1 Unsafe Rust

unsafe permits specific operations whose invariants the compiler cannot verify: dereferencing raw pointers, calling unsafe functions, accessing mutable statics, implementing unsafe traits, and accessing union fields. It does not disable type checking or the borrow checker for references. Safe wrappers must establish every safety precondition internally. Undefined behavior is not a recoverable panic; examples include invalid references, data races and out-of-bounds raw access. Rust 2024 encourages explicit unsafe blocks inside unsafe functions and requires unsafe extern blocks. Use safe alternatives whenever possible.

```rust
fn main() {
    let mut value = 4_i32;
    let p = &raw mut value;
    // SAFETY: p points to the live, aligned value, with no conflicting access.
    unsafe { *p += 1; }
    assert_eq!(value, 5);
}
```

**Why this feature exists.** The compiler cannot prove every property required by low-level programming. Foreign functions, raw memory interfaces, hardware access and some optimized data structures need operations whose correctness depends on invariants outside ordinary static analysis. Unsafe Rust exposes a limited set of additional operations while leaving most type and ownership rules active. Sound abstractions can encapsulate these operations so callers continue to use a safe interface.

**When to use it.** Use unsafe only when the requirement cannot reasonably be expressed using a safe API, or when measured performance justifies a carefully reviewed implementation. State each safety invariant next to the relevant operation: pointer validity, alignment, initialization, aliasing, lifetime, synchronization, and ABI requirements as applicable. Keep unsafe regions small and provide safe wrappers whose preconditions cannot be violated by safe callers. Use tests, fuzzing, Miri where applicable, and code review; these provide evidence rather than a complete proof. Do not use unsafe as a general escape from an inconvenient borrow checker error.

**How Rust compares with earlier languages.** C and C++ expose low-level memory operations throughout ordinary code, and violations can lead to undefined behavior. Java and Python generally keep these operations behind native extensions or special interfaces. Rust makes a checked-versus-unchecked boundary part of the source language. Its guarantee is conditional on sound implementations of unsafe code, including dependencies; an unsafe block is not an assertion that the compiler has verified the enclosed operation.

## 20.2 Advanced Traits

Associated types choose a type per implementation; generic trait parameters can allow multiple implementations for one type. Operator overloading uses traits such as Add with associated Output. Fully qualified syntax disambiguates same-named methods. Supertraits express required behavior, and newtypes wrap external types to satisfy coherence rules and add domain meaning.

```rust
use std::ops::Add;
#[derive(Debug, PartialEq)]
struct Meter(i32);
impl Add for Meter {
    type Output = Self;
    fn add(self, rhs: Self) -> Self { Self(self.0 + rhs.0) }
}
fn main() { assert_eq!(Meter(2) + Meter(3), Meter(5)); }
```

**Why this feature exists.** Basic traits describe operations, while associated types, supertraits and fully qualified syntax let richer contracts express relationships among types. An associated type can fix the output chosen by an implementation, such as the item produced by an iterator. Operator traits make familiar syntax available to user-defined types with explicit result types. Newtypes let a library attach local semantics or trait implementations without altering an external type.

**When to use it.** Use associated types when one implementation naturally determines a related type, and generic trait parameters when multiple implementations for different parameters are meaningful. Implement operators only when the operation has intuitive domain semantics. Use fully qualified syntax to resolve genuinely ambiguous trait methods rather than relying on accidental import order. Introduce a newtype when an external type needs a domain-specific contract or when coherence rules prevent a direct implementation. Avoid imposing unnecessarily broad supertraits that exclude otherwise useful implementations.

**How Rust compares with earlier languages.** C++ templates, concepts and operator overloading offer comparable expressive power in many situations, while Java interfaces and generic type parameters provide another approach. Rust integrates associated types, trait coherence, and operator syntax into one type system. The orphan rules deliberately trade some extension flexibility for predictable implementation selection across crates. Traits can describe both behavioral APIs and language-level properties, avoiding a separate hierarchy for every category of abstraction.

## 20.3 Advanced Types

A type alias introduces another name for the same type, not a distinct type; a newtype creates a distinct nominal type. The never type ! represents computations that do not return normally, allowing diverging branches to coerce to other types. Dynamically sized types such as str and [T] cannot usually be local owned values without indirection. Generic parameters implicitly require Sized unless relaxed with ?Sized. A reference to a dynamically sized type carries metadata.

```rust
type Count = u32;
struct UserId(u32);
fn size<T: ?Sized>(x: &T) -> usize { std::mem::size_of_val(x) }
fn main() {
    let n: Count = 3;
    let user = UserId(n);
    assert_eq!(user.0, 3);
    assert_eq!(size("abc"), 3);
}
```

**Why this feature exists.** Type aliases simplify long type expressions without changing identity; newtypes create genuine domain distinctions. Dynamically sized types let interfaces represent data whose size is known only at runtime, while pointers to them carry whatever metadata is necessary for access. The never type describes operations that cannot return normally, allowing diverging control flow to fit expression-oriented typing.

**When to use it.** Use aliases to improve readability of complex results or callback signatures when no new invariant is needed. Use newtypes for units, identifiers, validated values, or restrictions that must be enforced by the compiler. Accept dynamically sized data behind references or suitable smart pointers when working with slices, strings or trait objects. Relax an implicit `Sized` bound with `?Sized` only when the generic algorithm can operate through indirection. Do not assume a type alias prevents mixing two values with the same underlying type.

**How Rust compares with earlier languages.** C typedefs and C++ aliases similarly preserve type identity, while C++ wrapper classes can express distinct domain types. Java has a more uniformly reference-oriented object model. Rust combines nominal wrappers, unsized abstractions, explicit pointer metadata and diverging expressions within a native type system. This enables zero- or low-overhead domain distinctions and flexible borrowed views, without pretending all values have the same runtime representation.

## 20.4 Advanced Functions and Closures

Function pointers have type fn(A) -&gt; B and can accept functions or noncapturing closures. Capturing closures need their own concrete type or a callable trait abstraction. Return impl Fn to hide one concrete closure type; use Box&lt;dyn Fn&gt; for dynamically chosen closure implementations. Foreign APIs commonly use function pointers with an ABI such as extern "C" and cannot directly accept arbitrary Rust capturing closures.

```rust
fn apply(f: fn(i32) -> i32, x: i32) -> i32 { f(x) }
fn multiplier(k: i32) -> impl Fn(i32) -> i32 { move |x| x * k }
fn main() {
    assert_eq!(apply(|x| x + 1, 4), 5);
    assert_eq!(multiplier(3)(4), 12);
}
```

**Why this feature exists.** Function pointers represent callable code without storing a captured environment, while closures can package both code and context. The distinction matters for memory layout, lifetime and ownership of captured resources. Rust allows static dispatch through callable trait bounds, return-position `impl Trait` for one hidden concrete type, and trait objects for runtime-selected callable implementations.

**When to use it.** Use `fn` pointers for noncapturing callbacks and compatible low-level interfaces. Use a generic `Fn`, `FnMut`, or `FnOnce` bound when a caller should supply arbitrary closures and static dispatch is desirable. Return `impl Fn` when one closure type is constructed internally; return `Box<dyn Fn>` or another suitable callable trait object when alternatives must be erased at runtime. At foreign interfaces, use the correct ABI and explicitly manage any context pointer and its lifetime. Choose the weakest callable contract consistent with how the callback is invoked.

**How Rust compares with earlier languages.** C callbacks commonly combine a function pointer with a manually managed context pointer. C++ lambdas and `std::function` similarly distinguish concrete closure types from erased callable wrappers. Java and Python use managed callable objects or interfaces. Rust's callable traits make the ownership and access requirements of the environment explicit, allowing many captured closures to compile without a heap allocation while still supporting dynamic callback registries when needed.

## 20.5 Macros

Macros transform syntax during compilation rather than operating on runtime values. macro_rules! matches token patterns and expands syntax; repetition supports variable argument counts. Procedural macros receive token streams and produce tokens in a separate proc-macro crate: derive, attribute and function-like macros. Macro hygiene reduces accidental name capture, but generated paths and evaluation count still require care. Avoid expanding an expression multiple times unless intentionally documented.

```rust
macro_rules! twice {
    ($e:expr) => {{ let value = $e; (value, value) }};
}
fn main() {
    let mut n = 0;
    let pair = twice!({ n += 1; n });
    assert_eq!(pair, (1, 1));
    assert_eq!(n, 1);
}
```

**Why this feature exists.** Functions abstract computation over runtime values, but some abstractions require generating syntax: repetitive trait implementations, a variable number of arguments, or domain-specific compile-time declarations. Macros operate at compilation rather than runtime and can produce code that ordinary functions cannot express in the same way. Declarative macros match token patterns, while procedural macros transform token streams using Rust code compiled as a separate crate.

**When to use it.** Use an ordinary function or generic trait when values and types can express the abstraction cleanly. Use `macro_rules!` for small, repetitive syntax patterns or variadic forms, and derive macros for predictable implementation generation. Choose procedural macros only when syntax transformation genuinely warrants their complexity, compile-time cost and debugging burden. Inspect expansion when diagnostics are confusing, preserve hygiene and evaluate user expressions exactly as intended. Treat third-party procedural macros as build-time code with the permissions of the build environment.

**How Rust compares with earlier languages.** The C preprocessor primarily performs textual/token substitution and has limited integration with language structure. C++ templates and constexpr facilities handle many compile-time abstractions, and Lisp has a long tradition of code-transforming macros. Rust macros integrate token-based syntax transformation with the compiler, name hygiene and ordinary type checking of generated code. They are powerful but not a substitute for good typed interfaces; generated code can still be incorrect or unsafe.

## Exam practice and answers

1. **Does unsafe turn off the borrow checker?**

   **Answer:** No; it permits specific extra operations whose invariants you must uphold.

2. **Alias vs newtype?**

   **Answer:** An alias is the same type; a newtype is distinct.

3. **Why not use fn for a capturing closure?**

   **Answer:** A function pointer has no captured environment.

4. **When do macros execute?**

   **Answer:** During compilation.
