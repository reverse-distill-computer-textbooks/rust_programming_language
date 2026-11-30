# Bonus 1. Constants, statics, and global state

**Historical scope:** First online edition, §3.26, `const` and `static`.

This optional chapter restores substantive material from an earlier online Rust Book; it teaches the feature using modern Rust 2024 idioms. It is not part of the official current textbook numbering.

## Constant expressions versus global allocations

A `const` names a value evaluated at compile time. Each use denotes that value rather than promising a single memory address. A `static` denotes a program-duration allocation; references to the same non-zero-sized static can identify that allocation. Both initializers generally must be const-evaluable. An immutable static is normally required to have a `Sync` type; this does not exclude controlled interior mutability.

**Why:** Embedded systems, lookup tables and protocol constants need values available without runtime initialization. Sometimes identity and a stable global address matter, while in other situations only the mathematical value matters.

**When:** Use `const` for buffer bounds, protocol limits and compile-time arithmetic. Use `static` for an actual shared global resource or table with meaningful identity. Prefer passing configuration to functions over hidden global mutable state.

```rust
const WIDTH: usize = 8;
const MASK: u8 = (1 << 4) - 1;
static LUT: [u8; WIDTH] = [0, 1, 4, 9, 16, 25, 36, 49];

fn main() {
    let data: [u8; WIDTH] = [MASK; WIDTH];
    assert_eq!(data[0], 15);
    assert_eq!(LUT[4], 16);
    assert!(std::ptr::eq(&LUT, &LUT));
}
```


A const function is permitted to execute during const evaluation if its arguments and body satisfy the relevant rules. It may also execute normally at runtime. A const function is not a guarantee that all calls are precomputed.

```rust
const fn bytes_for_bits(bits: usize) -> usize {
    bits / 8 + (bits % 8 != 0) as usize
}
const HEADER: usize = bytes_for_bits(13);
fn main() { assert_eq!(HEADER, 2); }
```


## Shared mutation and initialization

The historical book introduced mutable statics as an unsafe facility. Merely marking a global variable mutable does not make unsynchronized access valid: concurrent readers and writers may cause a data race, and conflicting references may violate aliasing rules even on one thread. In Rust 2024 the static_mut_refs lint denies references to mutable statics by default.

```rust
use std::sync::{atomic::{AtomicUsize, Ordering}, OnceLock};
static REQUESTS: AtomicUsize = AtomicUsize::new(0);
static LABEL: OnceLock<String> = OnceLock::new();

fn main() {
    REQUESTS.fetch_add(1, Ordering::Relaxed);
    assert_eq!(REQUESTS.load(Ordering::Relaxed), 1);
    assert_eq!(LABEL.get_or_init(|| "decoder".into()), "decoder");
}
```


Relaxed ordering is suitable for this isolated counter example, not for publishing other data or enforcing multi-field invariants. Use a mutex for related data that must change together. OnceLock handles initialization that cannot be expressed as a compile-time constant.

**Comparison:** C's macros and globals do not provide Rust's same type and aliasing discipline. C++ has constexpr, statics and atomics with many comparable capabilities. Rust's distinction is enforcing safe access through the type system and making the unsafe global-mutation boundary explicit.

**Pitfall:** A static lifetime does not mean a reference may be mutated arbitrarily; it describes validity duration, not exclusive access.

## Exam practice and answers

1. **Does const imply a unique storage address?**

   **Answer:** No. A const denotes a value, not a guaranteed single allocation.

2. **Why use OnceLock instead of static mut?**

   **Answer:** It provides a safe synchronized initialize-once abstraction.

3. **Does Relaxed impose ordering on unrelated memory accesses?**

   **Answer:** No; it is appropriate only when the atomic operation itself suffices.

## Why this material disappeared from the latest edition

**Which edition removed it?** The second online edition (2017–2018 rewrite, corresponding to the first printed edition) eliminated this standalone first-edition section. It was already absent as a separate heading in the Rust 1.25 archived second-edition contents (2018).

**Why was it removed?** No topic-specific editorial explanation has been located. The verified rewrite redistributed introductory constants and unsafe global access into chapters 3 and 20; the likely reason was a tighter introductory progression, not removal of global storage.

**What replaced it?** No single replacement. const and static remain. Const evaluation, const fn, OnceLock, LazyLock, atomics and locks offer modern safe patterns; Rust 2024 makes references to static mut a deny-by-default lint.

**Sources:** [Historical section](https://web.mit.edu/rust-lang_v1.25/arch/amd64_ubuntu1404/share/doc/rust/html/book/first-edition/const-and-static.html) · [Reference: constant items](https://doc.rust-lang.org/reference/items/constant-items.html) · [Reference: static items](https://doc.rust-lang.org/reference/items/static-items.html) · [Rust 2024 mutable-static migration](https://doc.rust-lang.org/edition-guide/rust-2024/static-mut-references.html) · [Second-edition contents](https://web.mit.edu/rust-lang_v1.25/arch/amd64_ubuntu1404/share/doc/rust/html/book/second-edition/index.html) · [Current Book](https://doc.rust-lang.org/stable/book/).
