//! @title Rc<T>, RefCell<T> Interior Mutability & Weak<T> Cycle Breaking
//! @chapter Ch. 15.4–15.6 (Rc, RefCell & Reference Cycles)
//! @editions 2018, 2021, 2024
//! @summary Contrast compile-time borrow rules with RefCell runtime panic checks, share DAG ownership with Rc<T>, and prevent memory leaks using Weak<T> parent links.
//! @order 2

use crate::outln;
use std::cell::RefCell;
use std::rc::{Rc, Weak};

/// Classic Ch. 15.5 MockMessenger interior-mutability pattern:
/// trait signature takes immutable `&self`, yet test doubles mutate `sent_messages` via `RefCell`.
pub trait Messenger {
    fn send(&self, msg: &str);
}

#[derive(Default)]
pub struct RecordingMessenger {
    pub sent: RefCell<Vec<String>>,
}

impl Messenger for RecordingMessenger {
    fn send(&self, msg: &str) {
        self.sent.borrow_mut().push(msg.to_string());
    }
}

/// Tree node using `Rc<RefCell<...>>` for downward child ownership and `Weak<RefCell<...>>`
/// for non-owning parent pointers (Ch. 15.6 — avoids Rc memory-leak cycles!).
#[derive(Debug)]
pub struct TreeNode {
    pub value: i32,
    pub parent: RefCell<Weak<TreeNode>>,
    pub children: RefCell<Vec<Rc<TreeNode>>>,
}

impl TreeNode {
    pub fn new(value: i32) -> Rc<Self> {
        Rc::new(Self {
            value,
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(Vec::new()),
        })
    }

    pub fn add_child(parent: &Rc<TreeNode>, child: Rc<TreeNode>) {
        *child.parent.borrow_mut() = Rc::downgrade(parent);
        parent.children.borrow_mut().push(child);
    }
}

pub fn trace_tree_counts() -> (usize, usize, Option<i32>, Option<i32>) {
    let leaf = TreeNode::new(3);
    let strong_before = Rc::strong_count(&leaf);
    let parent_before = leaf.parent.borrow().upgrade().map(|p| p.value);

    {
        let branch = TreeNode::new(5);
        TreeNode::add_child(&branch, Rc::clone(&leaf));
        let _weak_inside = Rc::weak_count(&branch); // 1 (`leaf.parent` holds Weak)
        assert_eq!(Rc::strong_count(&branch), 1);
        assert_eq!(leaf.parent.borrow().upgrade().map(|p| p.value), Some(5));
    } // `branch` drops cleanly here even though `leaf.parent` holds a `Weak<TreeNode>`!

    let strong_after = Rc::strong_count(&leaf);
    let parent_after = leaf.parent.borrow().upgrade().map(|p| p.value);
    (strong_before, strong_after, parent_before, parent_after)
}

pub fn demo() -> String {
    let mut buf = String::new();
    let rec = RecordingMessenger::default();
    rec.send("borrow check enforced at runtime");
    outln!(buf, "RefCell interior mutability recorded: {:?}", *rec.sent.borrow());

    let (sb, sa, pb, pa) = trace_tree_counts();
    outln!(buf, "Weak parent cycle prevention => leaf strong before={sb}, after={sa}");
    outln!(buf, "Weak::upgrade before branch={pb:?}, while branch alive=Some(5), after drop={pa:?}");
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tree_with_weak_parent_drops_without_leak() {
        let (sb, sa, pb, pa) = trace_tree_counts();
        assert_eq!(sb, 1);
        assert_eq!(sa, 1);
        assert_eq!(pb, None);
        assert_eq!(pa, None);
    }

    #[test]
    #[should_panic(expected = "already borrowed")]
    fn refcell_double_mutable_borrow_panics_at_runtime() {
        let cell = RefCell::new(10);
        let _b1 = cell.borrow_mut();
        let _b2 = cell.borrow_mut(); // violates aliasing XOR mutability at runtime!
    }
}
