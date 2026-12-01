//! @title Traits, Trait Bounds, Orphan Rule & Edition 2024 RPIT Capture
//! @chapter Ch. 10.2 (Traits: Defining Shared Behavior)
//! @editions 2018, 2021, 2024
//! @summary Define trait interfaces, default methods, `+` / `where` bounds, coherence (orphan rule), blanket impls, and Rust 2024 RPIT lifetime capture (`use<..>`).
//! @order 2

use crate::outln;
use std::fmt::Display;

pub trait Summary {
    fn summarize_author(&self) -> String;

    /// Default implementation may call required trait methods cleanly!
    fn summarize(&self) -> String {
        format!("(Read more from {}...)", self.summarize_author())
    }
}

#[derive(Debug, Clone)]
pub struct Article {
    pub headline: String,
    pub author: String,
    pub content: String,
}

impl Summary for Article {
    fn summarize_author(&self) -> String {
        self.author.clone()
    }

    fn summarize(&self) -> String {
        format!("{}, by {}", self.headline, self.author)
    }
}

#[derive(Debug, Clone)]
pub struct Note {
    pub handle: String,
    pub body: String,
}

impl Summary for Note {
    fn summarize_author(&self) -> String {
        format!("@{}", self.handle)
    }
    // Uses default `Summary::summarize()`!
}

/// Conditional method availability (Ch. 10.2 `Pair<T>` pattern):
/// `cmp_display` only exists when `T` satisfies `Display + PartialOrd`.
pub struct Pair<T> {
    pub x: T,
    pub y: T,
}

impl<T> Pair<T> {
    pub fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

impl<T: Display + PartialOrd> Pair<T> {
    pub fn max_formatted(&self) -> String {
        if self.x >= self.y {
            format!("largest is {}", self.x)
        } else {
            format!("largest is {}", self.y)
        }
    }
}

/// Trait bound syntax with `where` + returning `impl Trait` (RPIT).
pub fn make_brief_note<T: Display>(author: T, text: &str) -> impl Summary {
    Note {
        handle: author.to_string(),
        body: text.to_string(),
    }
}

/// Rust 2024 RPIT precise capture (`+ use<T>`):
/// In Rust 2024, `-> impl Trait` captures all in-scope lifetimes (like `'a`) unless restricted
/// with `+ use<...>`. Here `use<>` proves the returned iterator does NOT borrow `_tag`.
pub fn repeating_numbers(_tag: &str, count: usize) -> impl Iterator<Item = usize> + use<> {
    0..count
}

pub fn demo() -> String {
    let mut buf = String::new();
    let art = Article {
        headline: "Ownership in 2024".into(),
        author: "Klabnik & Nichols".into(),
        content: "...".into(),
    };
    let n = Note {
        handle: "ferris".into(),
        body: "blanket impls rock".into(),
    };
    outln!(buf, "Custom impl summary : {}", art.summarize());
    outln!(buf, "Default impl summary: {}", n.summarize());

    let p = Pair::new(17, 42);
    outln!(buf, "Conditional impl    : {}", p.max_formatted());

    let produced = make_brief_note("undergrad", "exam prep");
    outln!(buf, "Returned impl Summary: {}", produced.summarize());

    // Proves `repeating_numbers` return value outlives dropped `_tag` via `use<>`!
    let iter = {
        let temp = String::from("temporary-tag");
        repeating_numbers(&temp, 4)
    };
    let collected: Vec<usize> = iter.collect();
    outln!(buf, "Rust 2024 RPIT + use<> detached from temp borrow: {collected:?}");
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_and_overridden_trait_methods_work() {
        let a = Article {
            headline: "Rust".into(),
            author: "Alice".into(),
            content: String::new(),
        };
        let n = Note {
            handle: "bob".into(),
            body: String::new(),
        };
        assert_eq!(a.summarize(), "Rust, by Alice");
        assert_eq!(n.summarize(), "(Read more from @bob...)");
    }

    #[test]
    fn rust_2024_rpit_use_empty_outlives_arg_borrow() {
        let iter = {
            let s = String::from("ephemeral");
            repeating_numbers(&s, 3)
        };
        assert_eq!(iter.collect::<Vec<_>>(), vec![0, 1, 2]);
    }
}
