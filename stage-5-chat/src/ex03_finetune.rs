//! Exercise 3: a loss that only counts the answers.
//! Run with: cargo test --test ex03

use candle_core::{D, Device, Result, Tensor};

use crate::ex02_render::Rendered;

/// Conversations of different lengths, laid out as equally long rows.
#[derive(Debug, PartialEq)]
pub struct ChatBatch {
    pub rows: usize,
    pub columns: usize,
    pub inputs: Vec<u32>,
    pub targets: Vec<u32>,
    /// 1 where the target counts towards the loss, and 0 where it doesn't.
    pub weights: Vec<f32>,
}

/// Lay out one conversation per row. The inputs are all of its tokens except
/// the last, and the targets are all except the first. The weight of a target
/// comes from its own `learn`.
///
/// Every row is as long as the longest, but never longer than `limit`: cut off
/// what doesn't fit. Fill short rows with token 0 and weight 0.
/// You can assume that every conversation has at least two tokens.
pub fn chat_batch(conversations: &[&Rendered], limit: usize) -> ChatBatch {
    todo!()
}

/// The average loss over the targets with weight 1.
///
/// `scores` is (rows, columns, vocab), and the other two are (rows, columns).
///
///   1. Take `candle_nn::ops::log_softmax` over the last dimension.
///   2. Pick out the value of each target with `gather`. It needs an index with
///      a last dimension of 1, which `unsqueeze` adds and `squeeze` removes.
///   3. Multiply by the weights, add everything up, change the sign, and divide
///      by the sum of the weights.
pub fn weighted_loss(scores: &Tensor, targets: &Tensor, weights: &Tensor) -> Result<Tensor> {
    todo!()
}

impl ChatBatch {
    /// The inputs, targets and weights as tensors. Nothing to fill in here.
    /// `self` is taken by value, so the lists move into the tensors.
    pub fn into_tensors(self, device: &Device) -> Result<(Tensor, Tensor, Tensor)> {
        let shape = (self.rows, self.columns);
        Ok((
            Tensor::from_vec(self.inputs, shape, device)?,
            Tensor::from_vec(self.targets, shape, device)?,
            Tensor::from_vec(self.weights, shape, device)?,
        ))
    }
}
