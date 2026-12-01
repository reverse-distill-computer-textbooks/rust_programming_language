//! @title Lifetimes, Elision Rules, Struct Borrows & Variance
//! @chapter Ch. 10.3 (Validating References with Lifetimes)
//! @editions 2018, 2021, 2024
//! @summary Trace generic lifetime constraints `'a`, memorize the 3 compiler elision rules, hold borrows inside structs, and distinguish `&'static str` vs `T: 'static`.
//! @order 3

use crate::outln;
use std::fmt::Display;

/// Output lifetime `'a` equals the *intersection* (shorter) of `x` and `y`.
pub fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

/// Notice when only ONE input reference can ever be returned, `y` needs no `'a` tie!
pub fn always_first<'a>(x: &'a str, _y: &str) -> &'a str {
    x
}

/// Struct holding a borrowed slice MUST declare lifetime `'a`:
/// an instance of `ImportantExcerpt<'a>` cannot outlive the string referenced by `part`.
#[derive(Debug, PartialEq, Eq)]
pub struct ImportantExcerpt<'a> {
    pub part: &'a str,
}

impl<'a> ImportantExcerpt<'a> {
    /// Elision Rule 3 applies: return `&str` gets `&self`'s lifetime `'a` automatically!
    pub fn announce_and_return_part(&self, announcement: &str) -> &str {
        let _ = announcement;
        self.part
    }
}

/// Combines generics, trait bounds, and explicit lifetime annotations cleanly.
pub fn longest_with_announcement<'a, T>(x: &'a str, y: &'a str, ann: T) -> (&'a str, String)
where
    T: Display,
{
    let note = format!("Announcement! {ann}");
    (longest(x, y), note)
}

/// Proves `T: 'static` allows *owned* non-`'static` runtime values like `String`!
/// (`T: 'static` means "contains NO short-lived borrows", NOT "lives forever as a global literal".)
pub fn requires_static_bound<T: 'static + Display>(item: T) -> String {
    format!("owned/static: {item}")
}

pub fn demo() -> String {
    let mut buf = String::new();
    let s1 = String::from("long string is long");
    let first_only;
    {
        let s2 = String::from("xyz");
        outln!(buf, "longest(s1, s2) = {:?}", longest(&s1, &s2));
        // Because `always_first` does NOT tie `y` to `'a`, `first_only` survives `s2` dropping!
        first_only = always_first(&s1, &s2);
    }
    outln!(buf, "always_first survived inner s2 drop: {first_only:?}");

    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().unwrap();
    let ex = ImportantExcerpt { part: first_sentence };
    outln!(buf, "Struct lifetime excerpt: {:?}", ex.announce_and_return_part("exam"));

    let runtime_owned = String::from("heap string created at runtime");
    outln!(buf, "{}", requires_static_bound(runtime_owned));
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longest_picks_longer_and_respects_shorter_scope() {
        let a = String::from("abcd");
        let b = "xyz";
        assert_eq!(longest(&a, b), "abcd");
    }

    #[test]
    fn always_first_outlives_unrelated_second_arg() {
        let outer = String::from("outer-survivor");
        let kept = {
            let inner = String::from("dies-at-brace");
            always_first(&outer, &inner)
        };
        assert_eq!(kept, "outer-survivor");
    }

    #[test]
    fn owned_string_satisfies_t_static_bound() {
        let dynamic = format!("val-{}", 99);
        assert_eq!(requires_static_bound(dynamic), "owned/static: val-99");
    }
}
