//! Exercise 1: shared, mutable data with `Rc<RefCell<T>>`.
//! Run with: cargo test --test ex01
//!
//! A `Value` is a number that remembers how it was calculated, so that we can
//! work out gradients later. One Value can feed into many others, so no single
//! one of them can own it. And its gradient has to change after it is shared.
//!
//!   Rc<T>       counts owners and frees T with the last one (shared_ptr)
//!   RefCell<T>  checks the borrow rules at run time instead of compile time
//!
//! `node.borrow()` lets you read, and `node.borrow_mut()` lets you write. If a
//! write overlaps with any other borrow, the program panics.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Cloning a Value copies the pointer, not the number.
#[derive(Clone)]
pub struct Value(pub(crate) Rc<RefCell<Node>>);

pub(crate) struct Node {
    /// Counts up, so a Value always has a higher id than its inputs.
    pub(crate) id: u64,
    pub(crate) data: f64,
    pub(crate) grad: f64,
    /// Each input this was calculated from, with the local derivative: how much
    /// this value changes per unit of change in that input.
    pub(crate) inputs: Vec<(Value, f64)>,
}

/// Hand out the next id. Nothing to fill in here.
fn next_id() -> u64 {
    thread_local! {
        static NEXT: Cell<u64> = const { Cell::new(0) };
    }
    NEXT.with(|next| {
        next.set(next.get() + 1);
        next.get()
    })
}

impl Value {
    /// The result of a calculation. The gradient starts at 0, and `next_id()`
    /// gives the id.
    pub(crate) fn from_inputs(data: f64, inputs: Vec<(Value, f64)>) -> Self {
        todo!()
    }

    /// A plain number with no inputs, such as a weight.
    pub fn new(data: f64) -> Self {
        todo!()
    }

    pub fn data(&self) -> f64 {
        todo!()
    }

    pub fn grad(&self) -> f64 {
        todo!()
    }

    /// Note `&self`, not `&mut self`. RefCell allows changes through a shared
    /// reference. This is called interior mutability.
    pub fn set_data(&self, data: f64) {
        todo!()
    }

    pub fn set_grad(&self, grad: f64) {
        todo!()
    }

    /// Whether both are the same node, not just equal numbers.
    /// Look at `Rc::ptr_eq`.
    pub fn is_same(&self, other: &Value) -> bool {
        todo!()
    }
}

impl std::fmt::Debug for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Value({}, grad {})", self.data(), self.grad())
    }
}
