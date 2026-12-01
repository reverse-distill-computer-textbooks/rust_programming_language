//! @title Structs, Memory Layout, Struct Update Syntax & Methods
//! @chapter Ch. 5 (Using Structs to Structure Related Data)
//! @editions 2018, 2021, 2024
//! @summary Understand named/tuple/unit structs, field reordering/padding, partial moves in `..update` syntax, `impl` blocks, and automatic referencing on method calls.
//! @order 1

use crate::outln;

/// Classic Rectangle type demonstrating `impl` methods taking `&self`, `&mut self`, and `self`, plus associated functions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rectangle {
    pub width: u32,
    pub height: u32,
}

impl Rectangle {
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    pub fn square(size: u32) -> Self {
        Self { width: size, height: size }
    }

    pub fn area(&self) -> u64 {
        u64::from(self.width) * u64::from(self.height)
    }

    pub fn scale(&mut self, factor: u32) {
        self.width *= factor;
        self.height *= factor;
    }

    pub fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    /// Consumes `self` by value (`self`), transforming into `(width, height)`.
    pub fn into_dimensions(self) -> (u32, u32) {
        (self.width, self.height)
    }
}

/// Tuple struct (Newtype pattern) for type-safe units without runtime overhead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Meters(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seconds(pub u32);

/// Unit-like struct occupying zero bytes at runtime (`size_of::<Marker>() == 0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZeroSizedMarker;

/// Demonstrates struct update syntax (`..base`) where non-`Copy` fields move while `Copy` fields copy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    pub active: bool,
    pub username: String,
    pub email: String,
    pub sign_in_count: u64,
}

pub fn clone_template_replacing_username(base: User, new_name: &str) -> User {
    User {
        username: String::from(new_name),
        ..base // moves `base.email` (String) and copies `base.active`, `base.sign_in_count`
    }
}

pub fn demo() -> String {
    let mut buf = String::new();
    let mut r = Rectangle::new(12, 8);
    outln!(buf, "Rectangle {r:?} area = {}", r.area()); // auto-ref: `(&r).area()`
    r.scale(2); // auto-mut-ref: `(&mut r).scale(2)`
    let small = Rectangle::square(10);
    outln!(buf, "After scale(2): {r:?}, can_hold(10x10) = {}", r.can_hold(&small));

    let u1 = User {
        active: true,
        username: String::from("ada"),
        email: String::from("ada@cs.edu"),
        sign_in_count: 3,
    };
    let u2 = clone_template_replacing_username(u1, "grace");
    // Notice `u1.email` moved into `u2` while `u1.username` stayed behind (and was dropped).
    outln!(buf, "Updated user via `..base`: username={}, email={}, logins={}", u2.username, u2.email, u2.sign_in_count);
    outln!(
        buf,
        "Zero-overhead wrapper sizes => Meters:{}B, ZeroSizedMarker:{}B",
        std::mem::size_of::<Meters>(),
        std::mem::size_of::<ZeroSizedMarker>()
    );
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn methods_and_associated_fns_work() {
        let mut r = Rectangle::new(3, 5);
        assert_eq!(r.area(), 15);
        r.scale(3);
        assert_eq!(r.area(), 135);
        assert!(r.can_hold(&Rectangle::square(8)));
        assert_eq!(r.into_dimensions(), (9, 15));
    }

    #[test]
    fn struct_update_moves_non_copy_remaining_fields() {
        let u1 = User {
            active: true,
            username: "first".into(),
            email: "shared@uni.edu".into(),
            sign_in_count: 7,
        };
        let u2 = clone_template_replacing_username(u1, "second");
        assert_eq!(u2.username, "second");
        assert_eq!(u2.email, "shared@uni.edu");
        assert_eq!(u2.sign_in_count, 7);
    }

    #[test]
    fn zero_sized_and_newtype_layouts() {
        assert_eq!(std::mem::size_of::<ZeroSizedMarker>(), 0);
        assert_eq!(std::mem::size_of::<Meters>(), std::mem::size_of::<u32>());
    }
}
