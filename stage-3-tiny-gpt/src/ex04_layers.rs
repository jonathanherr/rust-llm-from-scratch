//! Exercise 4: the building blocks of a neural network.
//! Run with: cargo test --test ex04
//!
//! A vector is a `&[Value]`, and a matrix is a list of rows. Everything here
//! is made of the operations from exercise 2, so gradients come for free.

use crate::ex01_value::Value;

pub type Matrix = Vec<Vec<Value>>;

/// Make a matrix, calling `init` once for each number in it.
/// `impl FnMut() -> f64` accepts any closure that returns an f64. It is FnMut
/// because a random number generator changes each time it is called.
pub fn matrix(rows: usize, columns: usize, init: &mut impl FnMut() -> f64) -> Matrix {
    todo!()
}

/// Multiply matching elements and add up the results.
pub fn dot(a: &[Value], b: &[Value]) -> Value {
    todo!()
}

/// Add matching elements.
pub fn add(a: &[Value], b: &[Value]) -> Vec<Value> {
    todo!()
}

/// Multiply a matrix by a vector: one dot product for each row.
/// This is where all the learning happens. The matrix holds the weights.
pub fn linear(weights: &Matrix, x: &[Value]) -> Vec<Value> {
    todo!()
}

/// Turn any scores into probabilities that add up to 1: e^score divided by the
/// sum of all the e^scores.
/// Subtract the largest score from each one first, as a constant
/// (`Value::new`). The answer is the same, but e^1000 would be infinite.
pub fn softmax(scores: &[Value]) -> Vec<Value> {
    todo!()
}

/// Rescale a vector so that the average of its squares is about 1:
///   x / sqrt(mean of x^2 + 0.00001)
/// It keeps numbers from growing or shrinking as they go through the layers.
/// The small constant avoids dividing by zero.
pub fn rms_norm(x: &[Value]) -> Vec<Value> {
    todo!()
}

/// How wrong a prediction was: minus the logarithm of the probability given to
/// the right answer. Being certain and right gives 0. Guessing evenly among 27
/// options gives ln(27), about 3.3.
pub fn cross_entropy(scores: &[Value], target: usize) -> Value {
    todo!()
}
