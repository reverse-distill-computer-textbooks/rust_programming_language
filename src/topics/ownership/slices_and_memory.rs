//! @title Slices, Fat Pointers, UTF-8 Boundaries & Deref Coercion
//! @chapter Ch. 4.3 (The Slice Type)
//! @editions 2018, 2021, 2024
//! @summary Examine `&str` and `&[T]` as 2-word fat pointers `(ptr, len)`, deref coercion ergonomics, and why slices prevent stale-index bugs.
//! @order 3

use crate::outln;

/// Classic Ch. 4.3 `first_word` returning `&str` tied directly to the input borrow's lifetime.
/// Unlike returning a `usize` index, the borrow checker rejects clearing the `String` while the slice lives.
pub fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[..i];
        }
    }
    s
}

/// Safely splits at a character count (not raw bytes!) using `char_indices`.
pub fn split_at_nth_char(s: &str, char_count: usize) -> (&str, &str) {
    match s.char_indices().nth(char_count) {
        Some((byte_idx, _)) => s.split_at(byte_idx),
        None => (s, ""),
    }
}

/// Binary search operating on `&[i32]` so it works identically for arrays, `Vec<i32>`, and sub-slices.
pub fn binary_search_slice(slice: &[i32], target: i32) -> Option<usize> {
    let mut lo = 0;
    let mut hi = slice.len();
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if slice[mid] == target {
            return Some(mid);
        } else if slice[mid] < target {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    None
}

pub fn demo() -> String {
    let mut buf = String::new();
    let owned = String::from("ownership prevents dangling indices");
    let w = first_word(&owned); // Deref coercion: &String -> &str
    outln!(buf, "first_word({owned:?}) = {w:?}");
    outln!(
        buf,
        "Pointer sizes => &u8:{}B (thin) vs &str:{}B (fat) vs &[i32]:{}B (fat) vs String:{}B (ptr+len+cap)",
        std::mem::size_of::<&u8>(),
        std::mem::size_of::<&str>(),
        std::mem::size_of::<&[i32]>(),
        std::mem::size_of::<String>(),
    );

    let utf8 = "🦀Rust!"; // crab emoji = 4 UTF-8 bytes
    let (head, tail) = split_at_nth_char(utf8, 1);
    outln!(buf, "split_at_nth_char({utf8:?}, 1) => ({head:?} [{}B], {tail:?})", head.len());

    let arr = [2, 5, 8, 13, 21];
    outln!(buf, "binary_search_slice(&arr[1..4], 13) => {:?}", binary_search_slice(&arr[1..4], 13));
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_word_handles_spaces_and_single_words() {
        assert_eq!(first_word("hello world"), "hello");
        assert_eq!(first_word("singleword"), "singleword");
        assert_eq!(first_word(""), "");
    }

    #[test]
    fn fat_pointer_is_twice_word_size() {
        assert_eq!(std::mem::size_of::<&str>(), 2 * std::mem::size_of::<usize>());
        assert_eq!(std::mem::size_of::<&[u8]>(), 2 * std::mem::size_of::<usize>());
    }

    #[test]
    fn utf8_safe_split_respects_multibyte_boundaries() {
        let (a, b) = split_at_nth_char("🦀Rust", 1);
        assert_eq!(a, "🦀");
        assert_eq!(a.len(), 4);
        assert_eq!(b, "Rust");
    }

    #[test]
    fn slice_search_works_on_vec_and_array() {
        let v = vec![10, 20, 30, 40];
        assert_eq!(binary_search_slice(&v, 30), Some(2));
        assert_eq!(binary_search_slice(&v[1..3], 30), Some(1));
        assert_eq!(binary_search_slice(&v, 99), None);
    }
}
