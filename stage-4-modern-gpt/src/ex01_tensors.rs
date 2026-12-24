//! Exercise 1: working with tensors.
//! Run with: cargo test --test ex01
//!
//! A tensor is a grid of numbers with any number of dimensions. Candle's look
//! a lot like PyTorch's, with two differences:
//!
//!   - Every operation returns a Result, because shapes are checked at run
//!     time. You will write `?` a lot: `x.sqr()?.sum_all()?`.
//!   - Stretching a tensor to fit another has to be asked for by name, such as
//!     `x.broadcast_mul(&y)?`. Plain `(x * y)?` needs equal shapes.
//!
//! Shapes in comments use B for batch, T for time (position), H for heads and
//! D for the size of the last dimension.

use candle_core::{D, Device, Result, Tensor};

/// Divide each vector in the last dimension by the root of the mean of its
/// squares, as in stage 3. Add 1e-5 to the mean before taking the root.
/// `mean_keepdim(D::Minus1)` keeps the last dimension with a size of 1, which
/// is what lets you broadcast the division.
pub fn rms_norm(x: &Tensor) -> Result<Tensor> {
    todo!()
}

/// A mask that stops tokens from looking ahead.
///
/// The model has already read `past` tokens and is now reading `new` more. The
/// result has the shape (new, past + new). Row i is for new token i, which may
/// see every past token, the new ones before it, and itself. Put 0 where it may
/// look and `f32::NEG_INFINITY` where it may not. This gets added to the
/// scores, and softmax turns minus infinity into a probability of 0.
///
/// Fill a Vec<f32> row by row, then use `Tensor::from_vec`.
pub fn causal_mask(past: usize, new: usize, device: &Device) -> Result<Tensor> {
    todo!()
}

/// Turn (B, H, T, D) into (B, H * times, T, D) by repeating each head `times`
/// times in a row: heads [a, b] become [a, a, b, b].
/// Add a dimension with `unsqueeze`, stretch it with `broadcast_as`, and fold
/// it back in with `reshape`.
pub fn repeat_heads(x: &Tensor, times: usize) -> Result<Tensor> {
    todo!()
}

/// The average loss of a batch. `scores` is (B, T, vocab) and `targets` is
/// (B, T). `candle_nn::loss::cross_entropy` wants (N, vocab) and (N), so
/// flatten the first two dimensions of each.
pub fn batch_loss(scores: &Tensor, targets: &Tensor) -> Result<Tensor> {
    todo!()
}
