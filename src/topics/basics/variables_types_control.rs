//! @title Variables, Shadowing, Primitive Types & Control Flow
//! @chapter Ch. 2–3 (Guessing Game & Common Programming Concepts)
//! @editions 2018, 2021, 2024
//! @summary Contrast immutability, `mut`, variable shadowing, scalar/compound layouts, expressions vs statements, and value-returning loops.
//! @order 2

use crate::outln;

/// Computes Collatz steps using a value-returning `loop` and `let` shadowing.
pub fn collatz_steps_with_loop(start: u64) -> (u64, u32) {
    assert!(start > 0, "Collatz requires a positive starting integer");
    let mut n = start;
    let mut steps = 0u32;

    // `loop` is an expression in Rust: `break value;` returns a value from the loop.
    let final_n = loop {
        if n == 1 {
            break n;
        }
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        steps += 1;
    };
    (final_n, steps)
}

/// Demonstrates labeled loops: breaking cleanly out of nested loops to an outer label.
pub fn find_first_pair_sum(grid: &[&[i32]], target: i32) -> Option<(usize, usize)> {
    let mut found = None;
    'outer: for (r, row) in grid.iter().enumerate() {
        for (c, &val) in row.iter().enumerate() {
            if val + (r as i32) == target {
                found = Some((r, c));
                break 'outer;
            }
        }
    }
    found
}

/// Demonstrates expression blocks, tuple destructuring, and `shadowing` (including type changes).
pub fn shadow_vs_mutate() -> (usize, i32) {
    let spaces = "   "; // &str
    let spaces = spaces.len(); // shadowed to usize (would fail with `mut spaces = ...`!)

    let tuple = (10, 20, 30);
    let (_, middle, _) = tuple;

    // Block expression evaluates to its final expression (no trailing semicolon).
    let computed = {
        let base = middle * 2;
        base + (spaces as i32)
    };
    (spaces, computed)
}

pub fn demo() -> String {
    let mut buf = String::new();
    let (sp, comp) = shadow_vs_mutate();
    outln!(buf, "Shadowed `spaces` len={sp}, block expression result={comp}");
    let (end_val, steps) = collatz_steps_with_loop(6);
    outln!(buf, "Collatz(6) reached {end_val} in {steps} steps via value-returning `loop`");
    let grid: &[&[i32]] = &[&[1, 5, 9], &[2, 8, 4]];
    outln!(buf, "Labeled break first match (val + row == 9): {:?}", find_first_pair_sum(grid, 9));
    outln!(
        buf,
        "Stack sizes => char:{}B bool:{}B (u8,u64):{}B [u8;3]:{}B",
        std::mem::size_of::<char>(),
        std::mem::size_of::<bool>(),
        std::mem::size_of::<(u8, u64)>(),
        std::mem::size_of::<[u8; 3]>()
    );
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collatz_known_values() {
        assert_eq!(collatz_steps_with_loop(1), (1, 0));
        assert_eq!(collatz_steps_with_loop(6), (1, 8));
    }

    #[test]
    fn labeled_break_stops_at_first_outer_hit() {
        let g: &[&[i32]] = &[&[0, 2, 10], &[8, 8, 8]];
        assert_eq!(find_first_pair_sum(g, 9), Some((1, 0)));
    }

    #[test]
    fn block_and_shadowing_work() {
        assert_eq!(shadow_vs_mutate(), (3, 43));
    }
}
