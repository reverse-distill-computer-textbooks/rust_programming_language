//! @title Vec<T>, UTF-8 String Internals & HashMap Entry API
//! @chapter Ch. 8 (Common Collections)
//! @editions 2018, 2021, 2024
//! @summary Contrast heap-allocated Vec<T>, String (Vec<u8> UTF-8), and HashMap<K, V>, focusing on borrow invalidation during push, indexing vs `.get()`, and `.entry()`.
//! @order 1

use crate::outln;
use std::collections::HashMap;

/// Heterogeneous vector elements using an enum wrapper (`SpreadsheetCell` pattern from Ch. 8.1).
#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    Int(i32),
    Float(f64),
    Text(String),
}

/// Counts word frequencies in O(n) average time using `HashMap::entry` without double lookups.
pub fn word_counts(text: &str) -> HashMap<&str, usize> {
    let mut map = HashMap::new();
    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        *count += 1;
    }
    map
}

/// Concatenates strings using `format!` (borrows operands) vs `+` (`fn add(self, s: &str)` moves lhs).
pub fn string_concat_comparison(a: String, b: &str) -> (String, String) {
    let borrowed = format!("{a}-{b}"); // `a` is ONLY borrowed, so `a` remains valid below!
    let moved = a + "-" + b;           // moves `a` into `String::add(self, &str)` -> reuses buffer!
    (borrowed, moved)
}

pub fn demo() -> String {
    let mut buf = String::new();
    let v = [10, 20, 30];
    outln!(buf, "Safe indexing: v.get(1)={:?}, v.get(99)={:?}", v.get(1), v.get(99));

    let row = vec![Cell::Int(3), Cell::Float(2.5), Cell::Text(String::from("blue"))];
    outln!(buf, "Heterogeneous Vec via Enum: {row:?}");

    let (f, m) = string_concat_comparison(String::from("tic"), "tac");
    outln!(buf, "format!={f:?}, `+` operator={m:?}");

    let counts = word_counts("hello world wonderful world");
    outln!(buf, "HashMap count['world'] = {}", counts["world"]);
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_frequency_counts_correctly() {
        let map = word_counts("rust is fast and rust is safe");
        assert_eq!(map.get("rust"), Some(&2));
        assert_eq!(map.get("is"), Some(&2));
        assert_eq!(map.get("missing"), None);
    }

    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn direct_indexing_panics_out_of_bounds() {
        let v = vec![1, 2, 3];
        let idx = std::hint::black_box(10);
        let _ = v[idx];
    }

    #[test]
    fn concat_produces_identical_output() {
        let (x, y) = string_concat_comparison("alpha".into(), "beta");
        assert_eq!(x, "alpha-beta");
        assert_eq!(y, "alpha-beta");
    }
}
