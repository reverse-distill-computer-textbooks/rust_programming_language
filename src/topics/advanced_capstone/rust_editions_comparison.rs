//! @title Rust Editions Guide: 2018 vs 2021 vs 2024 Textbook Deltas
//! @chapter Appendices A–E & Cross-Edition Chapter Map
//! @editions 2018, 2021, 2024
//! @summary Compare all three editions of *The Rust Programming Language* side-by-side: chapter renumbering, NLL, disjoint captures, prelude additions, `let-else`, and RPIT rules.
//! @order 6

use crate::outln;

/// Structured cross-edition comparison table covering exam-relevant breaking/ergonomic changes.
pub fn edition_deltas() -> Vec<(&'static str, &'static str, &'static str)> {
    vec![
        ("2018", "Modules & NLL", "crate:: paths, no `extern crate`, Non-Lexical Lifetimes"),
        ("2021", "Prelude & Captures", "Disjoint struct-field closure capture, [T; N]::into_iter(), TryFrom/FromIterator in prelude"),
        ("2024", "Async, Ergonomics & Safety", "New Ch. 17 Async/Pin/Streams, RPIT `+ use<..>`, `let-else` in Ch. 6, `unsafe extern`, gen reserved"),
    ]
}

/// Demonstrates Rust 2021+ array `into_iter` yielding owned Strings + `TryFrom` in prelude!
pub fn array_owned_iteration_and_tryfrom() -> (Vec<String>, Result<u8, std::num::TryFromIntError>) {
    let arr = [String::from("ed2018"), String::from("ed2021"), String::from("ed2024")];
    // Rust 2021+: `[T; N]::into_iter()` moves owned `String` values!
    let moved: Vec<String> = arr.into_iter().map(|mut s| { s.make_ascii_uppercase(); s }).collect();
    // Rust 2021+: `TryInto` / `TryFrom` is already in the prelude without `use std::convert::TryInto;`!
    let converted = 300i32.try_into();
    (moved, converted)
}

pub fn demo() -> String {
    let mut buf = String::new();
    for (ed, focus, highlights) in edition_deltas() {
        outln!(buf, "Rust {ed} ({focus}): {highlights}");
    }
    let (moved, conv) = array_owned_iteration_and_tryfrom();
    outln!(buf, "Owned array into_iter (2021+): {moved:?}; 300i32.try_into::<u8>() = {conv:?}");
    outln!(buf, "Book Chapter Mapping: Ch 1–16 identical; 3rd Ed. inserts Ch. 17 Async, shifting OOP/Patterns/Advanced/WebServer to Ch. 18–21.");
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn array_into_iter_and_prelude_try_into_work() {
        let (moved, conv) = array_owned_iteration_and_tryfrom();
        assert_eq!(moved, vec!["ED2018", "ED2021", "ED2024"]);
        assert!(conv.is_err());
        assert_eq!(42i32.try_into(), Ok(42u8));
    }
}
