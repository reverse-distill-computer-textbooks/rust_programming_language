//! @title Error Handling: panic! vs Result<T, E>, ? Operator & Validation Types
//! @chapter Ch. 9 (Error Handling)
//! @editions 2018, 2021, 2024
//! @summary Contrast unrecoverable panics with recoverable Result<T, E> values, trace `?` desugaring + `From` conversion, and enforce invariants with the Guess newtype.
//! @order 2

use crate::outln;
use std::fmt;
use std::num::ParseIntError;

/// Domain error unifying multiple lower-level failure causes cleanly via `From`.
#[derive(Debug, PartialEq, Eq)]
pub enum ScoreError {
    EmptyInput,
    NotAnInteger(ParseIntError),
    OutOfRange { value: i32, min: i32, max: i32 },
}

impl fmt::Display for ScoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ScoreError::EmptyInput => write!(f, "input was empty"),
            ScoreError::NotAnInteger(e) => write!(f, "invalid integer: {e}"),
            ScoreError::OutOfRange { value, min, max } => {
                write!(f, "score {value} outside [{min}, {max}]")
            }
        }
    }
}

impl std::error::Error for ScoreError {}

impl From<ParseIntError> for ScoreError {
    fn from(err: ParseIntError) -> Self {
        ScoreError::NotAnInteger(err)
    }
}

/// Ch. 9.3 validation newtype pattern: `value` field is private so a `ValidScore`
/// can ONLY exist if it passed `[0, 100]` validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ValidScore(u8);

impl ValidScore {
    pub fn parse(raw: &str) -> Result<Self, ScoreError> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(ScoreError::EmptyInput);
        }
        // `?` invokes `From<ParseIntError>::from` automatically if parsing fails!
        let parsed: i32 = trimmed.parse()?;
        if !(0..=100).contains(&parsed) {
            return Err(ScoreError::OutOfRange {
                value: parsed,
                min: 0,
                max: 100,
            });
        }
        Ok(ValidScore(parsed as u8))
    }

    pub fn get(self) -> u8 {
        self.0
    }
}

/// Sums two scores, short-circuiting immediately via `?` on the first error.
pub fn average_two_scores(a: &str, b: &str) -> Result<f64, ScoreError> {
    let s1 = ValidScore::parse(a)?.get();
    let s2 = ValidScore::parse(b)?.get();
    Ok((f64::from(s1) + f64::from(s2)) / 2.0)
}

pub fn demo() -> String {
    let mut buf = String::new();
    for (a, b) in [("85", "95"), ("110", "90"), ("abc", "90"), ("", "50")] {
        outln!(buf, "average_two_scores({a:?}, {b:?}) => {:?}", average_two_scores(a, b));
    }
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_scores_parse_and_average() {
        assert_eq!(average_two_scores("80", "90"), Ok(85.0));
        assert_eq!(ValidScore::parse("100").unwrap().get(), 100);
    }

    #[test]
    fn question_mark_propagates_specific_errors() {
        assert_eq!(ValidScore::parse("  "), Err(ScoreError::EmptyInput));
        assert!(matches!(ValidScore::parse("xyz"), Err(ScoreError::NotAnInteger(_))));
        assert_eq!(
            ValidScore::parse("105"),
            Err(ScoreError::OutOfRange {
                value: 105,
                min: 0,
                max: 100,
            })
        );
    }
}
