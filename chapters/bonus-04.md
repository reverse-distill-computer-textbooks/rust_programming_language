# Bonus 4. The stack, heap, memory layout, and allocation costs

**Historical scope:** First online edition, §4.1 The Stack and the Heap.

This optional chapter restores substantive material from an earlier online Rust Book; it teaches the feature using modern Rust 2024 idioms. It is not part of the official current textbook numbering.

## Storage duration and indirection

A traditional machine-level model places function activation records on a stack and dynamic allocations in a heap. Stack allocation often has a simple lifetime tied to a call; heap allocation supports independently sized or longer-lived data. Rust ownership is a semantic property, not a storage-location rule: a local variable may own a heap allocation, an owned value may live inside another heap object, and the compiler may place values in registers or optimize them away.

**Why:** Performance and resource lifetime are central to systems work. Distinguishing the value from its backing storage helps explain why a String move can be cheap and why references into a growing vector may be invalidated.

```rust
use std::mem::size_of;
fn main() {
    let inline = [0_u8; 128];
    let heap = Box::new([0_u8; 128]);
    let buf = vec![0_u8; 128];
    assert_eq!(size_of::<[u8; 128]>(), 128);
    assert_eq!(size_of::<Box<[u8; 128]>>(), size_of::<usize>());
    assert_eq!(inline.len(), heap.len());
    assert_eq!(buf.len(), 128);
}
```


A Box of a sized ordinary value is represented as a single pointer; Box of a dynamically sized type can include metadata. A Vec contains a handle with length, capacity and allocation information. Zero-sized element types have special behavior and need not allocate normal element storage.

## Alignment, padding and representations

Hardware imposes alignment constraints, so fields may need padding between them. Rust's default representation intentionally does not guarantee source-order field layout. repr(C) specifies a C-oriented layout for appropriate interoperability, but the target ABI, endianness and individual field types remain important.

```rust
use std::mem::{align_of, size_of};
#[repr(C)]
struct Header { tag: u8, value: u32 }
fn main() {
    assert!(size_of::<Header>() >= 5);
    assert_eq!(size_of::<Header>() % align_of::<Header>(), 0);
    println!("size={}, alignment={}", size_of::<Header>(), align_of::<Header>());
}
```


Do not use the in-memory representation of a struct as a portable network or disk encoding: define the byte order and serialization explicitly. Avoid repr(packed) unless a foreign representation requires it; creating references to unaligned fields is not valid.

## Choosing an allocation strategy

**When:** Inline arrays suit fixed-size buffers and predictable footprints; Vec suits runtime-variable contiguous data; Box suits owned indirection and recursive types. A shared immutable buffer might use Arc, while a borrowed slice can avoid allocations altogether. Arena allocation may suit workloads that create and destroy many related nodes together. Measure locality and allocation rates before introducing extra complexity.

**Comparison:** C offers manual stack/heap allocation and C++ offers RAII containers and explicit allocation. Managed runtimes often control physical allocation and garbage collection on behalf of programs. Rust retains native control but ties resource access to static ownership and borrowing. It does not promise that heap allocation is always slow or that stack allocation is always free.

**Pitfall:** Moving a Vec usually moves its handle, not its elements, but moving a large inline array may involve copying its bytes if the optimizer cannot elide the move. Borrowing can avoid unnecessary transfers.

## Exam practice and answers

1. **Does ownership imply stack allocation?**

   **Answer:** No. Ownership tracks resource responsibility independently of physical placement.

2. **Why can Vec growth invalidate references?**

   **Answer:** The underlying buffer may be reallocated.

3. **Is repr(C) a portable serialization format?**

   **Answer:** No; padding, endianness and target ABI still matter.

## Why this material disappeared from the latest edition

**Which edition removed it?** The second online edition (2017–2018 rewrite, corresponding to the first printed edition) eliminated this standalone first-edition section. It was already absent as a separate heading in the Rust 1.25 archived second-edition contents (2018).

**Why was it removed?** No topic-specific statement of intent was located. The current chapter on ownership retains the introductory stack/heap explanation, and smart pointers cover explicit heap allocation. The likely editorial decision was consolidation, not rejection of the memory model.

**What replaced it?** No replacement language technology: stack and heap remain relevant. The current Book chapters 4 and 15, Reference type-layout documentation and standard library memory APIs provide the material in different places.

**Sources:** [Historical section](https://web.mit.edu/rust-lang_v1.25/arch/amd64_ubuntu1404/share/doc/rust/html/book/first-edition/the-stack-and-the-heap.html) · [Reference: type layout](https://doc.rust-lang.org/reference/type-layout.html) · [Current ownership](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html) · [Second-edition contents](https://web.mit.edu/rust-lang_v1.25/arch/amd64_ubuntu1404/share/doc/rust/html/book/second-edition/index.html) · [Current Book](https://doc.rust-lang.org/stable/book/).
