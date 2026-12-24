//! Exercise 6: optimizers behind a trait.
//! Run with: cargo test --test ex06
//!
//! A trait is like a Java interface. Unlike in Java, you can also implement
//! your own trait for types you didn't write.

use crate::ex01_value::Value;

pub trait Optimizer {
    /// Move every parameter a little in the direction that lowers the loss.
    /// `parameters` has the same length and order on every call.
    fn step(&mut self, parameters: &[Value], learning_rate: f64);

    /// Set every gradient back to 0. Traits can have default methods, so this
    /// is written once for all optimizers.
    fn zero_grad(&self, parameters: &[Value]) {
        todo!()
    }
}

/// Plain gradient descent: subtract learning_rate * grad.
pub struct Sgd;

impl Optimizer for Sgd {
    fn step(&mut self, parameters: &[Value], learning_rate: f64) {
        todo!()
    }
}

/// Adam keeps running averages of each gradient and of its square, so that
/// every weight gets a step size of its own.
pub struct Adam {
    pub beta1: f64,
    pub beta2: f64,
    pub epsilon: f64,
    /// How many steps have been taken.
    steps: i32,
    /// One of each per parameter. Both are empty until the first step.
    mean: Vec<f64>,
    square: Vec<f64>,
}

impl Default for Adam {
    fn default() -> Self {
        Self {
            beta1: 0.85,
            beta2: 0.99,
            epsilon: 1e-8,
            steps: 0,
            mean: Vec::new(),
            square: Vec::new(),
        }
    }
}

impl Optimizer for Adam {
    /// Add 1 to `steps`, and make sure `mean` and `square` have the right
    /// length (`resize`). Then, for each parameter with gradient g:
    ///
    ///   mean   = beta1 * mean   + (1 - beta1) * g
    ///   square = beta2 * square + (1 - beta2) * g * g
    ///   m = mean   / (1 - beta1^steps)
    ///   s = square / (1 - beta2^steps)
    ///   data -= learning_rate * m / (sqrt(s) + epsilon)
    ///
    /// The divisions make up for the averages having started at 0.
    fn step(&mut self, parameters: &[Value], learning_rate: f64) {
        todo!()
    }
}
