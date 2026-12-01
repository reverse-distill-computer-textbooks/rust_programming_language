//! @title Packages, Crates, Modules, Privacy & Re-Exports
//! @chapter Ch. 7 (Managing Growing Projects with Packages, Crates, and Modules)
//! @editions 2018, 2021, 2024
//! @summary Master package vs crate vs module tree boundaries, `pub` struct field rules, `crate::` / `super::` paths, and `pub use` facade design.
//! @order 3

use crate::outln;

/// Inner module model demonstrating Rust's privacy laws:
/// - Modules are private to ancestors by default (`private_helper` cannot be called outside `kitchen`),
///   whereas child modules CAN always see private items in ancestor modules!
/// - Struct fields are private by default even when the `struct` itself is `pub`.
/// - Enum variants are ALL `pub` as soon as the `enum` is `pub`.
pub mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist(guests: u8) -> String {
            let section = super::pick_section(guests); // `super::` accesses ancestor private fn!
            format!("waitlisted party of {guests} in {section}")
        }
    }

    fn pick_section(guests: u8) -> &'static str {
        if guests > 4 { "banquet" } else { "booth" }
    }

    pub struct Breakfast {
        pub toast: String,
        seasonal_fruit: String, // Private! External callers MUST go through an associated constructor.
    }

    impl Breakfast {
        pub fn summer(toast: &str) -> Breakfast {
            Breakfast {
                toast: String::from(toast),
                seasonal_fruit: String::from("peaches"),
            }
        }

        pub fn fruit(&self) -> &str {
            &self.seasonal_fruit
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Appetizer {
        Soup,  // Automatically public because Appetizer is pub!
        Salad, // Automatically public!
    }
}

/// Facade re-export (`pub use`): lets external callers write `restaurant::hosting::add_to_waitlist`
/// without knowing the internal module nesting.
pub mod restaurant {
    pub use super::front_of_house::hosting;
    pub use super::front_of_house::{Appetizer, Breakfast};
}

pub fn demo() -> String {
    let mut buf = String::new();
    let msg = restaurant::hosting::add_to_waitlist(6);
    outln!(buf, "Re-exported module call: {msg}");

    let mut meal = restaurant::Breakfast::summer("Rye");
    meal.toast = String::from("Sourdough"); // allowed: `toast` is `pub`
    // meal.seasonal_fruit = ...;           // would fail: private field enforces invariant!
    outln!(buf, "Breakfast with {} toast and private fruit={}", meal.toast, meal.fruit());
    outln!(buf, "Public enum variant automatically accessible: {:?}", restaurant::Appetizer::Soup);
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pub_use_reexport_and_privacy_invariants_hold() {
        assert_eq!(
            restaurant::hosting::add_to_waitlist(2),
            "waitlisted party of 2 in booth"
        );
        let b = restaurant::Breakfast::summer("Wheat");
        assert_eq!(b.toast, "Wheat");
        assert_eq!(b.fruit(), "peaches");
        assert_eq!(restaurant::Appetizer::Salad, front_of_house::Appetizer::Salad);
    }
}
