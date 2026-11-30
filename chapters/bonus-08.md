# Bonus 8. Rust without the standard library: bare-metal and embedded systems

**Historical scope:** First online edition, §4.12 Using Rust without the standard library.

This optional chapter restores substantive material from an earlier online Rust Book; it teaches the feature using modern Rust 2024 idioms. It is not part of the official current textbook numbering.

## Three layers of the library

Rust separates facilities requiring only language-level primitives from those needing allocation and operating-system support. `core` supplies fundamental traits, iterators, slices, Option, Result and many other portable APIs. `alloc` supplies heap-owning collections and smart pointers when a suitable allocator is available. `std` provides hosted-environment functionality such as filesystem I/O, OS threads and many networking APIs, along with re-exports of core and alloc facilities.

The crate attribute `#![no_std]` opts out of the implicit std dependency and uses the core prelude instead. It does not turn Rust into C or disable ownership and borrow checking. Dependencies must also be selected and configured appropriately; a transitive std dependency can defeat a freestanding build.

**Why:** A microcontroller, bootloader, firmware image, kernel or custom processor may have no operating system, filesystem, conventional thread runtime or heap allocator. Rust's abstraction and safety model can still be useful before those services exist.

**When:** Use no_std for bare-metal targets, OS kernels, resource-constrained firmware, or portable libraries intended to work in such environments. Use ordinary std for normal desktop and server applications unless a concrete requirement demands otherwise.

## Portable, allocation-free library logic

Create a library package, replace src/lib.rs with this file, then run cargo check --lib. It has no entry point and does not need a panic handler of its own.

```rust,ignore
#![no_std]

pub fn checksum(data: &[u8]) -> u8 {
    data.iter().copied().fold(0_u8, u8::wrapping_add)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wraps() {
        assert_eq!(checksum(&[250, 10]), 4);
    }
}
```


Tests on the host can exercise portable logic. Checking the actual target is still necessary: host success does not prove ABI, linker, interrupt or device assumptions.

```bash
rustup target add thumbv7em-none-eabihf
cargo check --lib --target thumbv7em-none-eabihf
```


This target is an illustrative Arm Cortex-M target, not a universal firmware target. Select the target and hardware support appropriate to the actual processor.

## What a bare-metal executable additionally needs

A final firmware image needs an entry point and startup mechanism, memory layout/linker configuration, a panic policy and, if using allocation, an allocator. Hardware frameworks often provide these pieces. An executable may use `#![no_main]`, a runtime-specific entry attribute and a panic handler. Those are not needed in every no_std library.

```rust,ignore
#![no_std]
#![no_main]
use core::panic::PanicInfo;

// A real target runtime supplies the entry point and linker configuration.
#[panic_handler]
fn panic(_: &PanicInfo<'_>) -> ! {
    loop { core::hint::spin_loop(); }
}
```


This fragment deliberately omits a target entry point: it is not a complete bootable program. An endless spin is merely one possible panic policy, not a recommendation for every safety-critical device.

## Hardware access and resource control

A memory-mapped register is not ordinary program memory. Volatile accesses may be needed to preserve externally observable reads and writes, but volatile operations do not by themselves establish atomicity or synchronize threads. Use a hardware abstraction layer or peripheral access crate when available. Encapsulate the low-level address and access rules behind an audited interface. Consider explicit fixed-capacity collections when heap allocation is undesirable.

**Comparison:** C can target bare metal through a freestanding implementation; C++ can use restricted runtime configurations. Rust adds ownership and type-level modeling of exclusive peripheral access while retaining low-level control over layout and compilation. Correct device behavior, real-time deadlines and register semantics still require system-specific validation.

**Pitfall:** no_std does not mean no heap, no panics, no runtime support or automatically deterministic timing. Those are independent design decisions.

## Exam practice and answers

1. **Can a no_std crate use Option and iterators?**

   **Answer:** Yes, they are available in core.

2. **Can it use Vec?**

   **Answer:** Yes if alloc and a suitable allocator are available in the final program.

3. **What extra work does a firmware binary need beyond a no_std library?**

   **Answer:** A target-appropriate startup, entry point, linker/memory setup and panic policy, plus allocator support if needed.

## Why this material disappeared from the latest edition

**Which edition removed it?** The second online edition (2017–2018 rewrite, corresponding to the first printed edition) removed this as a standalone first-edition section. It is absent as a separate heading in the Rust 1.25 archived second-edition contents (2018).

**Why was it removed?** No specific editorial rationale was located. The newer Book is predominantly a hosted Rust introduction, and bare-metal application development requires a separate toolchain and hardware-specific context. This is an inferred scope explanation.

**What replaced it?** no_std remains supported. The Embedded Rust Book, core and alloc documentation, target-specific runtimes, and peripheral/HAL ecosystems now teach or provide the specialized building blocks. They supplement rather than replace the attribute.

**Sources:** [Historical section](https://web.mit.edu/rust-lang_v1.25/arch/amd64_ubuntu1404/share/doc/rust/html/book/first-edition/using-rust-without-the-standard-library.html) · [Embedded Rust Book: no_std](https://doc.rust-lang.org/embedded-book/intro/no-std.html) · [core](https://doc.rust-lang.org/core/) · [alloc](https://doc.rust-lang.org/alloc/) · [Second-edition contents](https://web.mit.edu/rust-lang_v1.25/arch/amd64_ubuntu1404/share/doc/rust/html/book/second-edition/index.html) · [Current Book](https://doc.rust-lang.org/stable/book/).
