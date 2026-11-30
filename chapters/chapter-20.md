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

## Exam practice and answers

1. **Does unsafe turn off the borrow checker?**

   **Answer:** No; it permits specific extra operations whose invariants you must uphold.

2. **Alias vs newtype?**

   **Answer:** An alias is the same type; a newtype is distinct.

3. **Why not use fn for a capturing closure?**

   **Answer:** A function pointer has no captured environment.

4. **When do macros execute?**

   **Answer:** During compilation.
