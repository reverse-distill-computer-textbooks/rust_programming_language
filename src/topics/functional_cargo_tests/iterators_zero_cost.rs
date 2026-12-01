//! @title Iterators, Lazy Combinators & Zero-Cost Abstractions
//! @chapter Ch. 13.2–13.4 (Iterators and Loops vs. Iterators)
//! @editions 2018, 2021, 2024
//! @summary Distinguish `.iter()`, `.into_iter()`, and `.iter_mut()`, contrast lazy iterator adaptors vs consuming adaptors, and implement custom `Iterator` state machines.
//! @order 3

use crate::outln;

/// Classic Ch. 13.2 custom `Iterator`: yields `1..=5`.
#[derive(Debug, Clone)]
pub struct Counter {
    count: u32,
    limit: u32,
}

impl Counter {
    pub fn new(limit: u32) -> Self {
        Self { count: 0, limit }
    }
}

impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.count < self.limit {
            self.count += 1;
            Some(self.count)
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shoe {
    pub size: u32,
    pub style: &'static str,
}

/// Consumes `Vec<Shoe>` via `.into_iter()` and filters by size without cloning Strings.
pub fn shoes_in_size(shoes: Vec<Shoe>, target_size: u32) -> Vec<Shoe> {
    shoes.into_iter().filter(|s| s.size == target_size).collect()
}

/// Case-insensitive substring search (Ch. 12 / 13 minigrep refactoring) using iterator adaptors cleanly.
pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let q = query.to_lowercase();
    contents
        .lines()
        .filter(|line| line.to_lowercase().contains(&q))
        .collect()
}

pub fn demo() -> String {
    let mut buf = String::new();

    // `.zip` stops when shorter iterator hits None; skip(1) pairs adjacent elements.
    let product_sum: u32 = Counter::new(5)
        .zip(Counter::new(5).skip(1))
        .map(|(a, b)| a * b)
        .filter(|x| x % 3 == 0)
        .sum();
    outln!(buf, "Custom Counter zip/map/filter/sum = {product_sum}");

    // `.iter()` borrows &T, `.iter_mut()` yields &mut T, `.into_iter()` moves T.
    let mut vals = vec![1, 2, 3];
    for x in vals.iter_mut() {
        *x *= 10;
    }
    let doubled: Vec<i32> = vals.iter().map(|&x| x + 1).collect();
    outln!(buf, "After iter_mut (*10) => {vals:?}, map (+1) => {doubled:?}");

    let sample = "Rust:\nsafe, fast, productive.\nPick three.\nTrust me.";
    outln!(buf, "search_case_insensitive(\"rUsT\") => {:?}", search_case_insensitive("rUsT", sample));
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_counter_and_zip_sum_match_book_example() {
        let sum: u32 = Counter::new(5)
            .zip(Counter::new(5).skip(1))
            .map(|(a, b)| a * b)
            .filter(|x| x % 3 == 0)
            .sum();
        assert_eq!(sum, 18); // 2*3=6 and 3*4=12 -> 18
    }

    #[test]
    fn into_iter_moves_matching_structs() {
        let stock = vec![
            Shoe { size: 10, style: "sneaker" },
            Shoe { size: 13, style: "sandal" },
            Shoe { size: 10, style: "boot" },
        ];
        assert_eq!(shoes_in_size(stock, 10).len(), 2);
    }

    #[test]
    fn search_finds_case_insensitive_lines() {
        let text = "Line one\nrUsT zero cost\nThree";
        assert_eq!(search_case_insensitive("rust", text), vec!["rUsT zero cost"]);
    }
}
