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

## Exam practice and answers

1. **Why &self instead of self?**

   **Answer:** Avoid consuming the instance.

2. **What happens to non-Copy fields in struct update?**

   **Answer:** Unspecified fields move from the original.

3. **Is new a keyword?**

   **Answer:** No; it is a conventional associated function.
