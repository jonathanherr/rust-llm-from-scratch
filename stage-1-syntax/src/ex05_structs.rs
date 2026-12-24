//! Exercise 5: structs and methods.
//! Run with: cargo test --test ex05
//!
//! Data goes in `struct`, behaviour goes in `impl`. There is no inheritance
//! and no constructor syntax: `new` is an ordinary function by convention.

/// Tracks how much of a model's context window has been used.
/// `derive` asks the compiler to write debug printing and == for us.
#[derive(Debug, PartialEq)]
pub struct TokenBudget {
    limit: u32,
    used: u32,
}

impl TokenBudget {
    /// A budget with nothing used yet.
    pub fn new(limit: u32) -> Self {
        todo!()
    }

    /// `&self` can read the struct but not change it, like a C++ const method.
    pub fn remaining(&self) -> u32 {
        todo!()
    }

    /// If `tokens` fits in what is left, use it up and return true.
    /// Otherwise change nothing and return false.
    /// `&mut self` is allowed to change the struct.
    pub fn spend(&mut self, tokens: u32) -> bool {
        todo!()
    }
}
