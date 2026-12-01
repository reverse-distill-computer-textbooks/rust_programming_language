//! @title Automated Testing, Panics, Result Tests & Test Organization
//! @chapter Ch. 11 (Writing Automated Tests)
//! @editions 2018, 2021, 2024
//! @summary Master `#[test]`, `assert_eq!`/`assert_ne!`, `#[should_panic(expected = "...")]`, `Result<(), E>` tests, unit vs integration tests, and doc-tests.
//! @order 1

use crate::outln;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoundsCheck {
    pub value: i32,
}

impl BoundsCheck {
    pub fn new(value: i32) -> Self {
        assert!((1..=100).contains(&value), "Guess value must be between 1 and 100, got {value}.");
        Self { value }
    }

    pub fn try_new(value: i32) -> Result<Self, String> {
        if (1..=100).contains(&value) {
            Ok(Self { value })
        } else {
            Err(format!("out of range: {value}"))
        }
    }
}

pub fn demo() -> String {
    let mut buf = String::new();
    let ok = BoundsCheck::new(42);
    let err = BoundsCheck::try_new(200);
    outln!(buf, "Valid BoundsCheck: {ok:?}");
    outln!(buf, "Result-based check(200): {err:?}");
    outln!(buf, "Unit tests live in `#[cfg(test)] mod tests` (even for private fns);");
    outln!(buf, "Integration tests live in `tests/*.rs` and test ONLY the public `pub` API.");
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn result_returning_test_works_with_question_mark() -> Result<(), String> {
        let g = BoundsCheck::try_new(55)?;
        assert_eq!(g.value, 55);
        Ok(())
    }

    #[test]
    #[should_panic(expected = "between 1 and 100")]
    fn panics_with_expected_substring() {
        let _ = BoundsCheck::new(150);
    }

    #[test]
    fn custom_failure_message_format_is_supported() {
        let sum = 2 + 2;
        assert_eq!(sum, 4, "arithmetic failed: expected 4, got {sum}");
    }
}
