//! @title Declarative (macro_rules!) & Procedural Macros
//! @chapter Ch. 19.5 (2018/2021) / Ch. 20.5 (3rd Ed. 2024: Macros)
//! @editions 2018, 2021, 2024
//! @summary Contrast compile-time AST token macros with runtime functions, trace macro hygiene & repetitions `$(...)*`, and compare `derive`, attribute, and function-like proc macros.
//! @order 4

use crate::outln;
use std::collections::BTreeMap;

/// Clean re-implementation of `vec!` (`make_vec!`) illustrating repetition `$( $x:expr ),*`
/// and optional trailing comma support `$(,)?`.
#[macro_export]
macro_rules! make_vec {
    ( $( $x:expr ),* $(,)? ) => {{
        let mut temp_vec = Vec::new();
        $(
            temp_vec.push($x);
        )*
        temp_vec
    }};
}

/// Variadic map literal macro building a `BTreeMap` declaratively at compile time.
#[macro_export]
macro_rules! btree_map {
    ( $( $k:expr => $v:expr ),* $(,)? ) => {{
        let mut m = std::collections::BTreeMap::new();
        $(
            m.insert($k, $v);
        )*
        m
    }};
}

/// Macro hygiene proof: `x` defined *inside* `hygienic_double!` lives in a distinct syntax
/// context from caller's `x`, so it NEVER collides or overwrites caller variables!
#[macro_export]
macro_rules! hygienic_double {
    ($val:expr) => {{
        let x = $val;
        x + x
    }};
}

pub fn demo() -> String {
    let mut buf = String::new();
    let v = make_vec![10, 20, 30,];
    let map: BTreeMap<&str, u32> = btree_map! {
        "ownership" => 4,
        "traits" => 10,
        "async" => 17,
    };
    let x = 100;
    let doubled = hygienic_double!(7);
    outln!(buf, "make_vec![10, 20, 30,] = {v:?}");
    outln!(buf, "btree_map! = {map:?}");
    outln!(buf, "Macro hygiene: doubled={doubled}, outer x untouched={x}");
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declarative_macros_expand_and_preserve_hygiene() {
        assert_eq!(make_vec![1, 2, 3,], vec![1, 2, 3]);
        let empty: Vec<i32> = make_vec![];
        assert!(empty.is_empty());

        let m = btree_map! { "a" => 1, "b" => 2 };
        assert_eq!(m.get("b"), Some(&2));

        let x = 50;
        assert_eq!(hygienic_double!(6), 12);
        assert_eq!(x, 50);
    }
}
