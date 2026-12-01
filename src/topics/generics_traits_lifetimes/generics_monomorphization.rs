//! @title Generic Types, Monomorphization & Turbofish Syntax
//! @chapter Ch. 10.1 (Generic Data Types)
//! @editions 2018, 2021, 2024
//! @summary Extract duplicate logic via generic structs/enums/methods, trace compile-time monomorphization vs runtime cost, and specialize `impl` blocks.
//! @order 1

use crate::outln;

/// Generic coordinate pair allowing mixed X and Y types (`Point<T, U>`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point<T, U> {
    pub x: T,
    pub y: U,
}

impl<T, U> Point<T, U> {
    /// Mixes type parameters from the struct (`T, U`) with fresh method parameters (`V, W`).
    pub fn mixup<V, W>(self, other: Point<V, W>) -> Point<T, W> {
        Point {
            x: self.x,
            y: other.y,
        }
    }
}

/// Concrete specialization: `distance_from_origin` ONLY exists on `Point<f64, f64>`,
/// NOT on `Point<i32, i32>` or `Point<f64, i32>`.
impl Point<f64, f64> {
    pub fn distance_from_origin(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

/// Generic slice max using trait bound `PartialOrd` (monomorphized per element type `T`).
pub fn largest<T: PartialOrd>(list: &[T]) -> &T {
    assert!(!list.is_empty(), "largest requires a non-empty slice");
    let mut best = &list[0];
    for item in &list[1..] {
        if item > best {
            best = item;
        }
    }
    best
}

pub fn demo() -> String {
    let mut buf = String::new();
    let p1 = Point { x: 5i32, y: 10.4f64 };
    let p2 = Point { x: "Hello", y: 'c' };
    let mixed = p1.mixup(p2); // Concrete monomorphized type: Point<i32, char>
    outln!(buf, "Point::mixup => {mixed:?}");

    let origin_dist = Point { x: 3.0f64, y: 4.0f64 }.distance_from_origin();
    outln!(buf, "Specialized Point<f64, f64>::distance_from_origin = {origin_dist:.1}");

    let ints = [34, 50, 25, 100, 65];
    let chars = ['y', 'm', 'a', 'q'];
    outln!(buf, "Monomorphized largest::<i32> = {}", largest::<i32>(&ints));
    outln!(buf, "Monomorphized largest::<char> = {}", largest::<char>(&chars));
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixup_combines_distinct_generic_parameters() {
        let a = Point { x: 10u8, y: false };
        let b = Point { x: 2.5f32, y: "rust" };
        assert_eq!(a.mixup(b), Point { x: 10u8, y: "rust" });
    }

    #[test]
    fn concrete_impl_and_largest_work() {
        assert!((Point { x: 3.0, y: 4.0 }.distance_from_origin() - 5.0).abs() < 1e-12);
        assert_eq!(*largest(&[10, 99, 42]), 99);
        assert_eq!(*largest(&['a', 'z', 'm']), 'z');
    }
}
