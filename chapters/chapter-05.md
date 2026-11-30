# 5. Using Structs to Structure Related Data

**Study goal:** explain the underlying mechanisms, predict program behavior, and implement small solutions without relying on memorized syntax. Examples marked `rust` are standalone; `rust,ignore` indicates a fragment or external setup.

## 5.1 Defining and Instantiating Structs

A struct is a named product type: all fields exist together. Named fields communicate purpose, tuple structs have positional fields, and unit structs have no data. Mutability depends on the binding. Struct update copies or moves unspecified fields; moving a non-Copy field partially moves the original. Field initialization shorthand works when a variable matches the field name.

```rust
struct Device { id: u32, label: String }
fn main() {
    let a = Device { id: 1, label: "sensor".into() };
    let b = Device { id: 2, ..a };
    assert_eq!(b.label, "sensor");
    assert_eq!(a.id, 1);
}
```

**Why this feature exists.** Primitive values are often insufficient to describe domain invariants. A struct names a product of fields and prevents mixing unrelated information merely because their primitive types happen to match. Distinct nominal types can represent a user ID and a port number separately. Field privacy, constructors and methods can turn a raw representation into a controlled abstraction.

**When to use it.** Use named structs for records with meaningful fields, tuple structs for concise domain wrappers, and unit structs for marker or behavior-only types. Keep fields private when changing them independently could break an invariant. Use struct update for moving or copying shared configuration, but explicitly clone fields when the original must remain usable. A newtype such as `struct UserId(u64)` is especially valuable when otherwise interchangeable primitive values have different meanings.

**How Rust compares with earlier languages.** C structs are primarily data aggregates; functions operating on them are separate and module privacy is mostly convention. C++ and Java classes combine data and behavior, while Python dataclasses provide convenient records. Rust separates data declaration from `impl` and combines structs with module privacy, ownership and traits. It provides much of the encapsulation of classes without requiring a class hierarchy or implicit garbage-collected object references.

## 5.2 An Example Program Using Structs

Prefer a domain type to unrelated primitive variables. Shared references allow inspection without moving. Derive Debug for programmer-oriented formatting; Display is separately implemented for user-facing output. Private fields and validating constructors enforce invariants. Widen arithmetic inputs when a result may exceed the original type's range.

```rust
#[derive(Debug)]
struct Window { width: u32, height: u32 }
fn area(w: &Window) -> u64 {
    u64::from(w.width) * u64::from(w.height)
}
fn main() {
    let w = Window { width: 20, height: 10 };
    assert_eq!(area(&w), 200);
    println!("{w:?}");
}
```

**Why this feature exists.** A named type concentrates related parameters and provides a location to enforce invariants. A function that accepts width and height separately cannot distinguish swapped arguments if both are `u32`; a typed record at least names the roles. Centralizing area or conversion logic lets the compiler check one API boundary and makes tests reflect the domain instead of arbitrary primitive combinations.

**When to use it.** Use a struct when several values travel together repeatedly or when operations depend on their relationship. Derive `Debug` during development, but implement `Display` for deliberately formatted public output. For validated structures, expose a constructor returning `Result` or `Option` and avoid public mutable fields that bypass validation. In performance-sensitive structures, measure memory layout; `repr(Rust)` does not guarantee field ordering for foreign interfaces.

**How Rust compares with earlier languages.** C commonly exposes structs directly through headers, and C++ can restrict fields via class access modifiers. Java and C# provide familiar object-based encapsulation. Rust's distinction is that borrowing the record can statically express read-only access without copying or transferring its resource, and representation details can remain private independently of whether a value resides inline or behind a pointer. It does not require all records to be heap-allocated objects.

## 5.3 Methods

An impl block defines associated items. &self reads, &mut self mutates, self consumes. Associated functions without receivers use Type::function and frequently construct instances. Method-call syntax may automatically borrow and dereference. Multiple impl blocks are permitted. Choose the minimum access required.

```rust
struct Counter(u32);
impl Counter {
    fn new() -> Self { Self(0) }
    fn bump(&mut self) { self.0 += 1; }
    fn value(&self) -> u32 { self.0 }
}
fn main() {
    let mut c = Counter::new(); c.bump();
    assert_eq!(c.value(), 1);
}
```

**Why this feature exists.** Receivers make the cost and permission of a method visible. A method that consumes `self` can transfer an internal resource or change the type-level state of an object; a method taking `&self` should ordinarily require only shared access, while `&mut self` can update state. Associated functions let construction and other type-related operations live with the type even when no instance exists yet.

**When to use it.** Choose `&self` for queries, `&mut self` for in-place updates and `self` for conversion, ownership transfer, or terminal operations such as consuming a builder. Use `Self` in constructors and methods returning the same type. When implementing methods for external types, consider extension traits or a wrapper, since inherent methods belong to the type's defining crate. Do not choose a consuming receiver simply to work around a borrowing issue without understanding its public contract.

**How Rust compares with earlier languages.** C++ distinguishes const and non-const member functions and can provide ref-qualified overloads, but Rust's receiver forms participate directly in move and borrow checking. Java method calls normally have access to an object reference regardless of whether the reference variable itself is final. Rust keeps ordinary method syntax while letting students read resource permissions directly from the signature. Interior mutability can still permit controlled changes through `&self`, so shared access is not an absolute promise of physical immutability.

## Exam practice and answers

1. **Why &self instead of self?**

   **Answer:** Avoid consuming the instance.

2. **What happens to non-Copy fields in struct update?**

   **Answer:** Unspecified fields move from the original.

3. **Is new a keyword?**

   **Answer:** No; it is a conventional associated function.
