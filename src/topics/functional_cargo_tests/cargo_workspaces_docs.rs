//! @title CLI Architecture, Cargo Workspaces & Doc Tests
//! @chapter Ch. 12 (CLI Program) & Ch. 14 (Cargo, Crates.io & Workspaces)
//! @editions 2018, 2021, 2024
//! @summary Structure CLI config parsing cleanly, route errors to `stderr` (`eprintln!`), share a workspace `Cargo.lock`, and write testable `///` documentation.
//! @order 4

use crate::outln;

/// Parsed CLI configuration decoupled from `std::env::args()` so it is 100% unit-testable!
#[derive(Debug, PartialEq, Eq)]
pub struct Config {
    pub query: String,
    pub file_path: String,
    pub ignore_case: bool,
}

impl Config {
    /// Parses an arbitrary iterator of strings (Ch. 13.3 improvement over indexing `Vec<String>`).
    pub fn build(mut args: impl Iterator<Item = String>, ignore_case_env: bool) -> Result<Self, &'static str> {
        let _program = args.next();
        let query = match args.next() {
            Some(q) => q,
            None => return Err("Didn't get a query string"),
        };
        let file_path = match args.next() {
            Some(f) => f,
            None => return Err("Didn't get a file path"),
        };
        Ok(Self {
            query,
            file_path,
            ignore_case: ignore_case_env,
        })
    }
}

/// Computes `x + 1` — documented function illustrating `///` doc comments (and `# Example` doc-tests).
///
/// ```
/// assert_eq!(trpl_notes::topics::functional_cargo_tests::cargo_workspaces_docs::add_one(5), 6);
/// ```
pub fn add_one(x: i32) -> i32 {
    x + 1
}

pub fn demo() -> String {
    let mut buf = String::new();
    let fake_args = vec![
        "minigrep".to_string(),
        "ownership".to_string(),
        "notes.txt".to_string(),
    ]
    .into_iter();
    let cfg = Config::build(fake_args, true).unwrap();
    outln!(buf, "Parsed CLI Config from iterator: {cfg:?}");
    outln!(buf, "add_one(41) = {}", add_one(41));
    outln!(buf, "Workspace rule: all workspace member crates share ONE root Cargo.lock & target/ dir.");
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_build_succeeds_and_reports_missing_args() {
        let ok = Config::build(["bin".into(), "needle".into(), "hay.txt".into()].into_iter(), false);
        assert!(ok.is_ok());

        let missing = Config::build(["bin".into(), "needle".into()].into_iter(), false);
        assert_eq!(missing, Err("Didn't get a file path"));
    }

    #[test]
    fn add_one_increments() {
        assert_eq!(add_one(-1), 0);
        assert_eq!(add_one(99), 100);
    }
}
