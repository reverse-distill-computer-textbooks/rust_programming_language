# Bonus 6. Foreign function interfaces and cross-language interoperability

**Historical scope:** First online edition, §4.9 FFI.

This optional chapter restores substantive material from an earlier online Rust Book; it teaches the feature using modern Rust 2024 idioms. It is not part of the official current textbook numbering.

## The ABI boundary

A foreign function interface (FFI) allows Rust code to call code compiled in another language or to expose Rust functions to that language. Source-level agreement about a type is insufficient: callers and callees must agree on the application binary interface (ABI), calling convention, argument and return layouts, and symbol names. The C ABI is a common interoperability boundary because many systems tools support it. Rust's native ABI is not a stable general-purpose foreign interface.

**Why:** Systems projects often need existing C libraries, drivers, operating-system services or gradual migration of a large C/C++ application. FFI allows introducing Rust in one subsystem instead of rewriting everything at once.

**When:** Use an established, audited binding where possible. Write a narrow unsafe binding layer when necessary, with a safe Rust API that validates inputs, models ownership, and documents all external assumptions. Do not expose ordinary Rust String, Vec or trait objects as if they were C structures.

## Calling a foreign function

The declaration below assumes a hosted Unix-like environment with the standard C library and an appropriate linker. In Rust 2024, extern blocks must be marked unsafe. Foreign declarations are promises about external code; the compiler cannot check that a hand-written signature matches the real ABI.

```rust,ignore
use std::ffi::c_int;
unsafe extern "C" {
    fn abs(x: c_int) -> c_int;
}
fn main() {
    // SAFETY: the declaration matches C abs and -7 is representable after abs.
    let y = unsafe { abs(-7) };
    assert_eq!(y, 7);
}
```


Do not call abs on the minimum representable C int; its positive magnitude may be unrepresentable. For ordinary Rust arithmetic, prefer an appropriate Rust method such as checked_abs.

## Exporting a Rust function

```rust,ignore
// lib.rs: build as a cdylib or staticlib from a Cargo package.
// SAFETY: the exported symbol must be unique and match the caller's declaration.
#[unsafe(no_mangle)]
pub extern "C" fn increment_saturating(x: u32) -> u32 {
    x.saturating_add(1)
}
```


```toml
[lib]
crate-type = ["cdylib"]
```

```c
#include <stdint.h>
uint32_t increment_saturating(uint32_t x);
```


The C caller and Rust implementation must agree on linkage, the ABI and type representation. A foreign caller must not be expected to catch an ordinary Rust panic; use explicit status codes at boundaries and design an appropriate panic policy. Some ABIs allow unwinding, but that is a separate contract.

## Data ownership and strings

A C string typically ends at a NUL byte and its pointer carries no length. Rust's `CString` owns an appropriate NUL-terminated representation and rejects interior NUL bytes. `CStr` borrows such a representation. Constructing a CStr from a raw pointer requires an unsafe proof of pointer validity, readable memory and termination. Keep the CString alive for the full duration the foreign function uses its pointer.

```rust
use std::ffi::CString;
fn main() {
    let name = CString::new("device").unwrap();
    assert_eq!(name.as_bytes_with_nul(), b"device\0");
    assert!(CString::new(b"a\0b".as_slice()).is_err());
}
```


An opaque handle is often preferable to sharing a complex data layout. Allocate and free on the appropriate side of the boundary using the matching allocator/API. Avoid borrowing external data beyond its documented lifetime. For callbacks, ensure that the context outlives every callback and that concurrent calls and shutdown have a defined protocol.

**Comparison:** C already exposes ABI-oriented interfaces and C++ can use extern "C" to simplify linkage. Rust's added value is a safe wrapper that confines pointer validity, ownership and thread-safety assumptions to a small interface; FFI itself is not magically memory-safe.

**Pitfall:** A successful link says nothing about an ABI mismatch. The linker sees a symbol, not necessarily a type signature.

## Exam practice and answers

1. **What does extern C establish?**

   **Answer:** The specified calling ABI, not the validity of arguments or external implementation.

2. **Why retain a CString while C uses as_ptr()?**

   **Answer:** The pointer becomes invalid when its backing allocation is destroyed.

3. **Does repr(C) automatically make arbitrary Rust fields safe for FFI?**

   **Answer:** No; each field type and its valid values must also satisfy the agreed ABI.

## Why this material disappeared from the latest edition

**Which edition removed it?** The second online edition (2017–2018 rewrite, corresponding to the first printed edition) removed this as a standalone first-edition section. It is absent as a separate heading in the Rust 1.25 archived second-edition contents (2018).

**Why was it removed?** No topic-specific editorial justification has been located. The later Book keeps an introductory FFI discussion inside Unsafe Rust; comprehensive interoperability belongs to a specialized reference. The likely motivation is scope rather than obsolescence.

**What replaced it?** FFI was not replaced. The Rustonomicon and Reference expand the subject, and the ecosystem provides bindgen and cbindgen for generating bindings. Rust 2024 requires unsafe extern blocks and explicit unsafe attributes for certain linkage operations.

**Sources:** [Historical section](https://web.mit.edu/rust-lang_v1.25/arch/amd64_ubuntu1404/share/doc/rust/html/book/first-edition/ffi.html) · [Rustonomicon FFI](https://doc.rust-lang.org/nomicon/ffi.html) · [Unsafe extern blocks](https://doc.rust-lang.org/edition-guide/rust-2024/unsafe-extern.html) · [Unsafe attributes](https://doc.rust-lang.org/edition-guide/rust-2024/unsafe-attributes.html) · [Second-edition contents](https://web.mit.edu/rust-lang_v1.25/arch/amd64_ubuntu1404/share/doc/rust/html/book/second-edition/index.html) · [Current Book](https://doc.rust-lang.org/stable/book/).
