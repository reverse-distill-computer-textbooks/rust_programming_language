//! @title Enums, Niche Optimization, Exhaustive Match, if let & let-else
//! @chapter Ch. 6 (Enums and Pattern Matching) & Ch. 18/19 (Patterns)
//! @editions 2018, 2021, 2024
//! @summary Contrast algebraic data types with C unions, verify niche layout compression, and use exhaustive `match`, guards, `@` bindings, and `let ... else`.
//! @order 2

use crate::outln;

/// Algebraic Data Type carrying heterogeneous payloads in a single enum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(u8, u8, u8),
}

/// Evaluates commands using exhaustive `match`, match guards (`if`), and `@` range bindings.
pub fn describe_command(cmd: &Command) -> String {
    match cmd {
        Command::Quit => String::from("terminate process"),
        Command::Move { x: x @ 0..=10, y } if *y >= 0 => format!("short positive step ({x}, {y})"),
        Command::Move { x, y } => format!("jump to ({x}, {y})"),
        Command::Write(msg) if msg.is_empty() => String::from("no-op empty write"),
        Command::Write(msg) => format!("write {} bytes", msg.len()),
        Command::ChangeColor(r, g, b) => format!("rgb({r},{g},{b})"),
    }
}

/// Rust 2021+ / 3rd Edition Ch. 6.3 `let ... else` pattern for clean early returns without rightward drift.
pub fn parse_positive_pair(input: &str) -> Result<(u32, u32), &'static str> {
    let Some((lhs, rhs)) = input.split_once(',') else {
        return Err("missing comma separator");
    };
    let Ok(a) = lhs.trim().parse::<u32>() else {
        return Err("left side is not a u32");
    };
    let Ok(b) = rhs.trim().parse::<u32>() else {
        return Err("right side is not a u32");
    };
    if a == 0 || b == 0 {
        return Err("values must be non-zero");
    }
    Ok((a, b))
}

/// Option chaining and `if let` convenience vs full `match`.
pub fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}

pub fn demo() -> String {
    let mut buf = String::new();
    let cmds = [
        Command::Quit,
        Command::Move { x: 4, y: 9 },
        Command::Move { x: -3, y: 2 },
        Command::Write(String::from("hello")),
        Command::ChangeColor(255, 128, 0),
    ];
    for c in &cmds {
        outln!(buf, "  {c:?} -> {}", describe_command(c));
    }

    outln!(buf, "let-else valid  : {:?}", parse_positive_pair("12, 34"));
    outln!(buf, "let-else invalid: {:?}", parse_positive_pair("12"));

    // Niche optimization: Option<&T>, Option<Box<T>>, and Option<bool> require ZERO extra tag bytes!
    outln!(
        buf,
        "Niche layout => size_of::<&u64>={}B, Option<&u64>={}B, Option<bool>={}B (bool uses 0/1, tag uses 2)",
        std::mem::size_of::<&u64>(),
        std::mem::size_of::<Option<&u64>>(),
        std::mem::size_of::<Option<bool>>()
    );
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exhaustive_match_and_guards_work() {
        assert_eq!(describe_command(&Command::Move { x: 5, y: 1 }), "short positive step (5, 1)");
        assert_eq!(describe_command(&Command::Move { x: 5, y: -1 }), "jump to (5, -1)");
        assert_eq!(describe_command(&Command::Write(String::new())), "no-op empty write");
    }

    #[test]
    fn let_else_early_returns_cleanly() {
        assert_eq!(parse_positive_pair(" 7 , 9 "), Ok((7, 9)));
        assert_eq!(parse_positive_pair("bad"), Err("missing comma separator"));
        assert_eq!(parse_positive_pair("0, 5"), Err("values must be non-zero"));
    }

    #[test]
    fn niche_optimization_avoids_overhead() {
        assert_eq!(std::mem::size_of::<Option<&u64>>(), std::mem::size_of::<&u64>());
        assert_eq!(std::mem::size_of::<Option<bool>>(), 1);
    }
}
