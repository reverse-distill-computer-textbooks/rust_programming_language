//! @title Advanced Traits, Newtypes, Operator Overloading, `!` & ?Sized
//! @chapter Ch. 19.2–19.4 (2018/2021) / Ch. 20.2–20.4 (3rd Ed. 2024)
//! @editions 2018, 2021, 2024
//! @summary Contrast associated types vs generic traits, operator overloading (`Add`), fully qualified disambiguation (`<T as Trait>::fn`), DSTs/`?Sized`, `!` never type, and `fn` pointers.
//! @order 3

use crate::outln;
use std::fmt;
use std::ops::Add;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Millimeters(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Meters(pub u32);

/// Operator overloading with a non-default RHS type (`Add<Meters>` instead of `Add<Self>`).
impl Add<Meters> for Millimeters {
    type Output = Millimeters;
    fn add(self, other: Meters) -> Millimeters {
        Millimeters(self.0 + other.0 * 1000)
    }
}

/// Supertrait pattern (`OutlinePrint: fmt::Display`) and Disambiguation (`<Self as Pilot>::fly`).
pub trait Pilot {
    fn fly(&self) -> &'static str;
}
pub trait Wizard {
    fn fly(&self) -> &'static str;
}
pub struct Human;

impl Pilot for Human {
    fn fly(&self) -> &'static str { "This is your captain speaking." }
}
impl Wizard for Human {
    fn fly(&self) -> &'static str { "Up!" }
}
impl Human {
    pub fn fly(&self) -> &'static str { "*waving arms furiously*" }
}

/// Newtype wrapper bypassing the Orphan Rule to implement `fmt::Display` on `Vec<String>`.
pub struct Wrapper(pub Vec<String>);

impl fmt::Display for Wrapper {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}]", self.0.join(", "))
    }
}

/// Dynamically Sized Type (`?Sized`) generic function accepting both `Sized` values AND unsized `str`!
pub fn byte_len_unsized<T: AsRef<[u8]> + ?Sized>(item: &T) -> usize {
    item.as_ref().len()
}

/// Function pointer `fn(i32) -> i32` implements all three (`Fn`, `FnMut`, `FnOnce`)!
pub fn do_twice(f: fn(i32) -> i32, arg: i32) -> i32 {
    f(arg) + f(arg)
}

fn add_one(x: i32) -> i32 {
    x + 1
}

pub fn demo() -> String {
    let mut buf = String::new();
    let total = Millimeters(450) + Meters(2);
    outln!(buf, "450mm + 2m = {total:?}");

    let person = Human;
    outln!(
        buf,
        "Disambiguation => inherent={}, Pilot={}, Wizard={}",
        person.fly(),
        Pilot::fly(&person),
        <Human as Wizard>::fly(&person)
    );

    let w = Wrapper(vec!["hello".into(), "world".into()]);
    outln!(buf, "Newtype Display for Vec<String>: {w}");
    outln!(buf, "DST ?Sized byte_len(\"rust\") = {}", byte_len_unsized("rust"));
    outln!(buf, "fn pointer do_twice(add_one, 5) = {}", do_twice(add_one, 5));
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_addition_and_disambiguation_work() {
        assert_eq!(Millimeters(150) + Meters(1), Millimeters(1150));
        let h = Human;
        assert_eq!(h.fly(), "*waving arms furiously*");
        assert_eq!(<Human as Pilot>::fly(&h), "This is your captain speaking.");
        assert_eq!(<Human as Wizard>::fly(&h), "Up!");
    }

    #[test]
    fn wrapper_display_and_fn_pointer_work() {
        assert_eq!(format!("{}", Wrapper(vec!["a".into(), "b".into()])), "[a, b]");
        assert_eq!(do_twice(add_one, 5), 12);
        assert_eq!(byte_len_unsized("abc"), 3);
    }
}
