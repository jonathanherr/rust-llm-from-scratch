//! Exercise 6: the Muon optimizer.
//! Run with: cargo test --test ex06
//!
//! A gradient matrix is often dominated by a few directions, so ordinary steps
//! mostly move the weights along those. Muon evens the directions out before
//! taking the step. It is for the matrices inside the blocks. The embedding and
//! the head keep using AdamW.

use candle_core::backprop::GradStore;
use candle_core::{Result, Tensor, Var};
use candle_nn::VarMap;

/// Make a matrix nearly orthogonal: keep its directions, but bring all of its
/// singular values (how far it stretches each direction) close to 1.
///
/// Divide X by its norm, the root of the sum of all the squares, plus 1e-7.
/// Then repeat 5 times, where X' is X transposed:
///
///   A = X X'
///   X = 3.4445 X - 4.7750 A X + 2.0315 A A X
///
/// This is called a Newton-Schulz iteration. It uses only multiplication, which
/// is what GPUs are good at. The numbers were chosen to get near 1 quickly, not
/// to land on it exactly.
///
/// If the matrix has more rows than columns, work on its transpose and turn the
/// result back. A is then the smaller of the two possible sizes.
pub fn orthogonalise(gradient: &Tensor) -> Result<Tensor> {
    todo!()
}

pub struct Muon {
    pub learning_rate: f64,
    /// How much of the running average to keep at each step.
    pub momentum: f64,
    /// Each weight matrix with its running average, which starts at zero.
    /// A `Var` is a tensor whose contents can be changed with `set`.
    parameters: Vec<(Var, Tensor)>,
}

impl Muon {
    /// Start each running average with `zeros_like`. Momentum is 0.95.
    pub fn new(parameters: Vec<Var>, learning_rate: f64) -> Result<Self> {
        todo!()
    }

    /// `loss.backward()?` returns the GradStore. For every parameter that has a
    /// gradient g in it (`gradients.get(var)`):
    ///
    ///   average = momentum * average + (1 - momentum) * g
    ///   step    = momentum * average + (1 - momentum) * g
    ///   weights = weights - learning_rate * orthogonalise(step)
    ///
    /// Mixing in g a second time looks a little further ahead. That is known as
    /// Nesterov momentum. Call `detach()` on g first, so that nothing keeps
    /// the old calculation in memory.
    pub fn step(&mut self, gradients: &GradStore) -> Result<()> {
        todo!()
    }
}

/// Split the weights into those for Muon, which have names that start with
/// "blocks.", and all the others, which go to AdamW.
/// `weights.data()` is an `Arc<Mutex<HashMap<String, Var>>>`. The map can only
/// be reached by locking it, so unlike in C++ or Java you can't forget to.
/// `partition` splits an iterator in two.
pub fn split_parameters(weights: &VarMap) -> (Vec<Var>, Vec<Var>) {
    todo!()
}
