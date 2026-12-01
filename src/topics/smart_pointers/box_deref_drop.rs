//! @title Box<T> Recursive Types, Deref Coercion & Deterministic Drop
//! @chapter Ch. 15.1–15.3 (Box, Deref & Drop Traits)
//! @editions 2018, 2021, 2024
//! @summary Break infinite recursive type sizes with Box<T>, implement Deref/MyBox coercion chains, and force early cleanup safely with `std::mem::drop`.
//! @order 1

use crate::outln;
use std::ops::{Deref, DerefMut};

/// Classic Ch. 15.1 cons list: without `Box<List>`, `enum List { Cons(i32, List), Nil }`
/// has infinite size at compile time! `Box<List>` gives fixed pointer size (8 bytes on 64-bit).
#[derive(Debug, PartialEq, Eq)]
pub enum List {
    Cons(i32, Box<List>),
    Nil,
}

impl List {
    pub fn sum(&self) -> i32 {
        match self {
            List::Cons(head, tail) => head + tail.sum(),
            List::Nil => 0,
        }
    }
}

/// Custom smart pointer implementing `Deref` & `DerefMut` (Ch. 15.2 `MyBox<T>` pattern).
#[derive(Debug)]
pub struct MyBox<T>(pub T);

impl<T> MyBox<T> {
    pub fn new(x: T) -> Self {
        Self(x)
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> DerefMut for MyBox<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

pub fn greet_slice(name: &str) -> String {
    format!("Hello, {name}!")
}

/// Records `Drop` execution order, including early cleanup via `std::mem::drop(c)`.
#[derive(Debug)]
pub struct TraceDrop<'a> {
    pub tag: &'static str,
    pub log: &'a mut Vec<&'static str>,
}

/// Interior-safe drop tracer using `Rc<RefCell<...>>` so two live bindings can drop sequentially.
#[derive(Debug)]
pub struct Guard<'a> {
    pub id: &'static str,
    pub events: &'a std::cell::RefCell<Vec<&'static str>>,
}

impl Drop for Guard<'_> {
    fn drop(&mut self) {
        self.events.borrow_mut().push(self.id);
    }
}

pub fn trace_early_drop() -> Vec<&'static str> {
    let events = std::cell::RefCell::new(Vec::new());
    {
        let c = Guard { id: "first_created_dropped_early", events: &events };
        let _d = Guard { id: "second_created_dropped_last", events: &events };
        events.borrow_mut().push("inside_scope");
        drop(c); // Consumes `c` early (`pub fn drop<T>(_x: T) {}`)!
        events.borrow_mut().push("after_early_drop");
    }
    events.into_inner()
}

pub fn demo() -> String {
    let mut buf = String::new();
    let list = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Cons(3, Box::new(List::Nil))))));
    outln!(buf, "Box recursive List sum = {}, size_of::<List>()={}B", list.sum(), std::mem::size_of::<List>());

    // Double Deref coercion chain: `&MyBox<String>` -> `&String` -> `&str` (resolved at compile time!)
    let boxed_name = MyBox::new(String::from("Rust"));
    outln!(buf, "Deref coercion (&MyBox<String> -> &str): {}", greet_slice(&boxed_name));

    let trace = trace_early_drop();
    outln!(buf, "Early drop trace: {trace:?}");
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recursive_box_list_computes_sum_and_finite_size() {
        let l = List::Cons(10, Box::new(List::Cons(20, Box::new(List::Nil))));
        assert_eq!(l.sum(), 30);
        assert!(std::mem::size_of::<List>() <= 16);
    }

    #[test]
    fn deref_coercion_chain_works_with_zero_runtime_cost() {
        let m = MyBox::new(String::from("Undergrad"));
        assert_eq!(greet_slice(&m), "Hello, Undergrad!");
        let mut num = MyBox::new(5);
        *num += 10;
        assert_eq!(*num, 15);
    }

    #[test]
    fn early_std_mem_drop_runs_before_scope_end() {
        assert_eq!(
            trace_early_drop(),
            vec![
                "inside_scope",
                "first_created_dropped_early",
                "after_early_drop",
                "second_created_dropped_last",
            ]
        );
    }
}
