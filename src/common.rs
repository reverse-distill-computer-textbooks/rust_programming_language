//! Shared output formatting helpers for deterministic study demos.

#[macro_export]
macro_rules! outln {
    ($buf:expr) => {{
        use std::fmt::Write as _;
        writeln!($buf).unwrap();
    }};
    ($buf:expr, $($arg:tt)*) => {{
        use std::fmt::Write as _;
        writeln!($buf, $($arg)*).unwrap();
    }};
}
