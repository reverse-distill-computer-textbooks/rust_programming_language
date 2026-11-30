# Bonus 7. Borrow, AsRef, and generic borrowed interfaces

**Historical scope:** First online edition, §4.10 Borrow and AsRef.

This optional chapter restores substantive material from an earlier online Rust Book; it teaches the feature using modern Rust 2024 idioms. It is not part of the official current textbook numbering.

## Adapting representations without taking ownership

A function may need access to a path or string without caring whether the caller has an owned buffer, a borrowed reference, or a wrapper. Generic reference-conversion traits make this design possible without demanding unnecessary allocation or cloning. They encode different contracts, however, and should not be used interchangeably.

`AsRef<T>` describes a cheap reference-to-reference conversion to a target view. `Borrow<T>` additionally requires behavioral compatibility of the borrowed and owning representations, particularly for Eq, Ord and Hash when implemented. The stronger contract lets a collection look up an owned key using an equivalent borrowed key.

**Why:** API flexibility is useful only if it preserves the invariants that the consumer needs. A generic file-reading interface needs a path view, while a hash table needs borrowed keys to compare and hash consistently with stored keys.

## AsRef: accepting several path or text representations

```rust
use std::path::{Path, PathBuf};
fn file_name(p: impl AsRef<Path>) -> Option<String> {
    p.as_ref().file_name()
        .map(|s| s.to_string_lossy().into_owned())
}
fn main() {
    let owned = PathBuf::from("src/main.rs");
    assert_eq!(file_name(&owned).as_deref(), Some("main.rs"));
    assert_eq!(file_name("src/main.rs").as_deref(), Some("main.rs"));
}
```


The function accesses a path through the supplied type, but returns owned text to avoid a lifetime tied to a temporary input. Converting non-Unicode names lossily is appropriate only when exact round-trip fidelity is unnecessary. An interface that must preserve exact filenames should use OsString or OsStr instead.

**When:** Use `&str` or `&Path` directly when a simple borrowed type covers the intended callers. Use `impl AsRef<Path>` when several conventional representations should be accepted by a single convenience API. Do not introduce generics solely to avoid a trivial conversion that callers can understand.

## Borrow: semantic equivalence for lookup

```rust
use std::{borrow::Borrow, collections::HashMap};
fn borrowed<T: Borrow<str>>(s: &T) -> &str {
    s.borrow()
}
fn main() {
    let mut index = HashMap::new();
    index.insert(String::from("core"), 7);
    assert_eq!(index.get("core"), Some(&7));
    let owned = String::from("core");
    assert_eq!(borrowed(&owned), "core");
}
```


HashMap can accept a borrowed key without allocating a new String because its lookup relies on the equivalence contract. Suppose a wrapper defines case-insensitive equality and hashing while its underlying str uses case-sensitive behavior. Implementing Borrow<str> for that wrapper would violate the contract. Implementing AsRef<str> to expose the textual representation can still make sense.

## Other conversion tools

`AsMut` supplies an adaptable mutable view, while `BorrowMut` adds mutable borrowing to the Borrow contract. `Deref` is intended for pointer-like transparent access. `From`, `Into`, `TryFrom`, and `TryInto` produce values, not necessarily borrowed views. `ToOwned` supports creating an owned representation from borrowed data; `Cow` can hold either borrowed or owned data and defer cloning until needed.

```rust
use std::borrow::Cow;
fn normalized(s: &str) -> Cow<'_, str> {
    if s.contains('\t') {
        Cow::Owned(s.replace('\t', " "))
    } else {
        Cow::Borrowed(s)
    }
}
fn main() {
    assert!(matches!(normalized("plain"), Cow::Borrowed(_)));
    assert_eq!(normalized("a\tb"), "a b");
}
```


**Comparison:** C++ provides overloads, views, transparent lookup and conversion facilities; Java interfaces provide generic behavioral abstractions. Rust's conversion traits distinguish ownership, borrowing and semantic equivalence at the API level. They allow allocation-free lookup and view adaptation without relaxing lifetime checking.

**Pitfall:** AsRef is not universally reflexive for every type T, so do not assume all possible types automatically implement AsRef<T> for themselves.

## Exam practice and answers

1. **Why is Borrow stronger than AsRef for hash-map keys?**

   **Answer:** Hashing and equality of owned and borrowed forms must agree.

2. **Which trait fits viewing the text of a case-insensitive key?**

   **Answer:** AsRef<str>, if it exposes ordinary case-sensitive str semantics.

3. **When is Cow useful?**

   **Answer:** When a transformation often returns input unchanged but sometimes needs an owned modified value.

## Why this material disappeared from the latest edition

**Which edition removed it?** The second online edition (2017–2018 rewrite, corresponding to the first printed edition) removed this as a standalone first-edition section. It is absent as a separate heading in the Rust 1.25 archived second-edition contents (2018).

**Why was it removed?** No specific author rationale was found. The current book demonstrates borrowed lookup and reference conversions in individual chapters rather than maintaining a standalone treatment. The likely reason is curriculum prioritization.

**What replaced it?** Neither trait was replaced. They remain standard-library traits documented in std::borrow and std::convert. Cow, ToOwned, and conversion traits are complementary tools, not mandatory successors.

**Sources:** [Historical section](https://web.mit.edu/rust-lang_v1.25/arch/amd64_ubuntu1404/share/doc/rust/html/book/first-edition/borrow-and-asref.html) · [Borrow contract](https://doc.rust-lang.org/std/borrow/trait.Borrow.html) · [AsRef contract](https://doc.rust-lang.org/std/convert/trait.AsRef.html) · [Cow](https://doc.rust-lang.org/std/borrow/enum.Cow.html) · [Second-edition contents](https://web.mit.edu/rust-lang_v1.25/arch/amd64_ubuntu1404/share/doc/rust/html/book/second-edition/index.html) · [Current Book](https://doc.rust-lang.org/stable/book/).
