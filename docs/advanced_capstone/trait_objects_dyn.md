# OOP Patterns, dyn Trait Objects, Vtables & Typestate Design

*Covers Ch. 17 (2018 / 2021 Editions) and Ch. 18 (3rd Ed. Official / 2024).*

## What It Is & Why It Exists

In classic OOP languages (Java/C++), a GUI `Screen` stores a list of subclasses extending `Component`. Rust has **no struct inheritance**, so how do you put `Button` and `SelectBox` (different sizes, different types!) inside ONE `Vec`?

You use a **trait object** (`Box<dyn Draw>`, `&dyn Draw`, or `Arc<dyn Draw>`), which trades monomorphization's compile-time knowledge for **runtime dynamic dispatch** via a **vtable**.

## Formal Memory Model & Rules for Exams

### 1. Fat Pointer Layout of `Box<dyn Draw>` vs Generic `T: Draw`

```diagram
  Box<dyn Draw> (16 bytes on 64-bit)
  ┌──────────┬──────────┐
  │ data_ptr │ vtable ──┼──▶ [ destructor ptr | size | align | fn draw(&self) ]
  └────┬─────┴──────────┘
       ▼
  [ Button / SelectBox on heap ]
```

| Feature | Generics (`Vec<T>` where `T: Draw`) | Trait Object (`Vec<Box<dyn Draw>>`) |
| --- | --- | --- |
| Element types in one `Vec` | **Homogeneous** (all `Button` OR all `SelectBox`) | **Heterogeneous** (mix `Button` + `SelectBox`) |
| Dispatch mechanism | **Static dispatch** (monomorphized; inlineable) | **Dynamic dispatch** (vtable pointer hop at runtime) |
| Binary size vs speed | Faster (inlined), slightly larger code | Slightly slower (no cross-vtable inlining), compact |

### 2. Object Safety / Dyn-Compatibility Rules (High-Yield Exam Topic!)
Not every trait can become `dyn Trait`! A trait is **dyn-compatible (object-safe)** only when its vtable methods satisfy two core rules:
1. **No `Self` return type:** A method returning `-> Self` cannot work through `dyn Trait` because `rustc` has erased the concrete type! (This is why **`Clone` (`fn clone(&self) -> Self`) is NOT dyn-compatible**: `Box<dyn Clone>` fails to compile!)
2. **No generic method type parameters:** `fn serialize<S>(&self, s: S)` would require infinitely many vtable slots (one per unknown caller type `S`)! (Fix: put generics on the struct or accept `&dyn ...`.)

### 3. State Pattern vs Rust Typestate Pattern (Ch. 17.3 / 18.3)
- **OOP State Pattern:** `Post` holds `state: Option<Box<dyn State>>`. Valid/invalid calls (`content()` on a `Draft`) compile cleanly and fall back at runtime (`""`).
- **Rust Typestate Pattern (`DraftPost` -> `PendingReviewPost` -> `PublishedPost`):** Encodes states as **distinct types** consuming `self` on transitions (`request_review(self) -> PendingReviewPost`). Calling `.content()` on a `DraftPost` fails at **compile time** (`no method named content`)!

## Worked Walkthrough (`trait_objects_dyn.rs`)

In [the source module](#/trait_objects_dyn?tab=source):
1. `Screen { components: Vec<Box<dyn Draw>> }` holds both `SelectBox` and `Button` simultaneously.
2. `demo()` verifies `size_of::<Box<Button>>() == 8` (thin heap ptr) vs `size_of::<Box<dyn Draw>>() == 16` (data ptr + vtable ptr).
3. `DraftPost::request_review(self)` **moves** ownership into `PendingReviewPost`, making it impossible for callers to accidentally reuse the old `DraftPost` state!

## Common Exam Pitfalls ("Will It Compile?")

```rust
// TRAP 1: Using `-> Self` trait inside `dyn`
let items: Vec<Box<dyn Clone>> = vec![Box::new(5)]; // ERROR[E0038]: `Clone` is not dyn compatible (`Self` return)

// TRAP 2: Trying to mix types in `Vec<T: Draw>` via `impl Draw`
struct BadScreen<T: Draw> { pub components: Vec<T> }
// `BadScreen` can hold ALL Buttons OR ALL SelectBoxes, NEVER both in the same instance!

// TRAP 3: Keeping the draft binding after a typestate move
let draft = DraftPost::new();
let pending = draft.request_review();
draft.add_text("oops"); // ERROR[E0382]: borrow of moved value `draft`!
```

## Exam Practice Questions

1. **Question:** Why does `Box<dyn Iterator<Item = i32>>` compile cleanly, whereas `Box<dyn PartialEq>` and `Box<dyn Clone>` fail to compile?
<details><summary>Show Answer &amp; Explanation</summary>

`Iterator<Item = i32>::next(&mut self) -> Option<i32>` never mentions `Self` in parameters/returns and has no generic method type parameters, so it has a valid finite vtable (`dyn`-compatible). Both `Clone::clone(&self) -> Self` and `PartialEq::eq(&self, other: &Self)` refer to unknown caller/return size **`Self`**, which cannot be represented once the concrete type has been erased behind `dyn`.

</details>

2. **Question:** Contrast implementing a workflow state machine using `Box<dyn State>` vs Rust's **typestate pattern** (`DraftPost` / `PublishedPost`). Which catches invalid operations earlier?
<details><summary>Show Answer &amp; Explanation</summary>

`Box<dyn State>` allows a single `Post` variable whose state varies dynamically at runtime and can remain encapsulated inside one field, but calling `post.approve()` prematurely still compiles and behaves as a runtime no-op. The **typestate pattern** consumes `self` per transition and returns a distinct type, catching invalid calls (`draft.content()`) as **compile-time type errors** at zero runtime cost.

</details>
