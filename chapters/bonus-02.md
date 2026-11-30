# Bonus 2. Type conversions, casts, coercions, and bit representation

**Historical scope:** First online edition, §3.29, Casting between types.

This optional chapter restores substantive material from an earlier online Rust Book; it teaches the feature using modern Rust 2024 idioms. It is not part of the official current textbook numbering.

## Explicit numerical conversion

There are several very different operations that are informally called a cast: changing the numeric representation, adapting a reference type, and reinterpreting raw bits. Confusing these is dangerous because the appropriate proof obligation changes.

The `as` operator supports particular built-in conversions. Integer narrowing truncates high bits; widening sign-extends or zero-extends according to the source type. A same-width signed/unsigned cast preserves the bit pattern. Floating-to-integer casts truncate toward zero and saturate at the target range; NaN becomes zero. Integer-to-float conversion can lose precision.

```rust
fn main() {
    assert_eq!(300_u16 as u8, 44);
    assert_eq!(-1_i8 as u8, 255);
    assert_eq!(300.0_f32 as u8, 255);
    assert_eq!(f32::NAN as i32, 0);
    assert_eq!(u8::try_from(300_u16), Err(u8::try_from(300_u16).unwrap_err()));
    assert_eq!(u32::from(255_u8), 255);
}
```


**Why:** A systems language must expose machine-relevant conversions without allowing ordinary implicit numeric conversions to silently obscure a loss of information.

**When:** Use `From` for a documented infallible conversion and `TryFrom` for a conversion that may fail. Use `as` for intentional representation changes where truncation or saturation is the specified behavior. Use explicit range checks when a floating conversion must reject values rather than saturate.

## Coercion and generic conversion traits

A coercion is an implicit adaptation at designated sites, such as turning a mutable reference into a shared one, an array reference into a slice, or a concrete pointer into a trait-object pointer. Coercion is not an arbitrary conversion between compatible-looking types. Generic conversion traits represent semantic conversions instead.

```rust
fn total(xs: &[u16]) -> u16 { xs.iter().sum() }
fn main() {
    let a = [2_u16, 4, 6];
    assert_eq!(total(&a), 12);
    let input = String::from("42");
    let value: Result<u8, _> = input.parse();
    assert_eq!(value, Ok(42));
}
```


## Bits, bytes, and unsafe reinterpretation

For binary formats, use endian-aware methods such as from_le_bytes and to_be_bytes. For floating-point representations, use to_bits and from_bits. A transmute is not a general conversion API: equal size is necessary but not sufficient; the destination must also be valid, including reference validity and any other invariants. Never transmute arbitrary integers into references, enums, or booleans.

```rust
fn main() {
    let bytes = [0x12, 0x34];
    assert_eq!(u16::from_be_bytes(bytes), 0x1234);
    assert_eq!(u16::from_le_bytes(bytes), 0x3412);
    let f = 1.0_f32;
    assert_eq!(f32::from_bits(f.to_bits()), f);
}
```


**Comparison:** C casts can silently discard information and some conversions or pointer reinterpretations have undefined behavior. C++ separates several kinds of casts but still relies on the programmer for many validity conditions. Rust restricts built-in safe casts to defined operations and offers fallible trait-based alternatives. The safety of a cast does not guarantee preservation of mathematical meaning.

**Historical trap:** The old chapter noted an unresolved out-of-range float-to-int bug. Do not apply that old behavior to modern stable Rust: Rust 1.45 changed safe float-to-int casts to defined saturating behavior.

## Exam practice and answers

1. **Which conversion should validate a 16-bit input fits in u8?**

   **Answer:** u8::try_from(input).

2. **Is a safe cast necessarily lossless?**

   **Answer:** No; narrowing and floating-point rounding are counterexamples.

3. **How should bytes in a network packet be decoded?**

   **Answer:** Use the protocol's endian-specific from_be_bytes or from_le_bytes, not a blind transmute.

## Why this material disappeared from the latest edition

**Which edition removed it?** The second online edition (2017–2018 rewrite, corresponding to the first printed edition) eliminated this standalone first-edition section. It was already absent as a separate heading in the Rust 1.25 archived second-edition contents (2018).

**Why was it removed?** No topic-specific author explanation was located. The modern book introduces conversions across data types, collections and advanced features rather than retaining a systematic casting chapter; that editorial rationale is inferred.

**What replaced it?** The language retains as and coercions. From, TryFrom and endian/bit APIs are modern preferred alternatives for semantic conversions. Rust 1.45 fixed the old float-to-integer behavior; use unsafe unchecked conversions only when their documented preconditions are established.

**Sources:** [Historical section](https://web.mit.edu/rust-lang_v1.25/arch/amd64_ubuntu1404/share/doc/rust/html/book/first-edition/casting-between-types.html) · [Reference: type cast expressions](https://doc.rust-lang.org/reference/expressions/operator-expr.html#type-cast-expressions) · [Rust 1.45 release](https://blog.rust-lang.org/2020/07/16/Rust-1.45.0/) · [TryFrom](https://doc.rust-lang.org/std/convert/trait.TryFrom.html) · [Second-edition contents](https://web.mit.edu/rust-lang_v1.25/arch/amd64_ubuntu1404/share/doc/rust/html/book/second-edition/index.html) · [Current Book](https://doc.rust-lang.org/stable/book/).
