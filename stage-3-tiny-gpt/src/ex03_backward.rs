//! Exercise 3: backpropagation.
//! Run with: cargo test --test ex03

use std::collections::HashSet;

use crate::ex01_value::Value;

impl Value {
    /// Work out the gradient of `self` with respect to every Value it was
    /// calculated from, however far back, and add it to their `grad`.
    ///
    ///   1. Collect every Value that can be reached through `inputs`, each one
    ///      only once. A Vec used as a stack and a HashSet of ids will do it.
    ///   2. Sort them by id, highest first. A Value is always newer than its
    ///      inputs, so each one is finished before its inputs need it.
    ///   3. Set the gradient of `self` to 1.
    ///   4. Go through the list. For each input, add
    ///      (local derivative) * (gradient of the current Value) to its grad.
    ///      This is the chain rule. It has to add, not overwrite, because one
    ///      Value can be used in several places.
    ///
    /// If you get a "RefCell already borrowed" panic, you still hold a
    /// `borrow()` of a node while writing to that same node.
    pub fn backward(&self) {
        todo!()
    }
}
