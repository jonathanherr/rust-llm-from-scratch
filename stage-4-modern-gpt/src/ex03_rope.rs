//! Exercise 3: rotary position embeddings (RoPE).
//! Run with: cargo test --test ex03
//!
//! Stage 3 learned a vector for each position and added it to the token. RoPE
//! learns nothing. It turns each query and key by an angle that grows with its
//! position. When a query meets a key, only the difference between their
//! angles matters, so attention sees how far apart two tokens are.

use candle_core::{D, Device, Result, Tensor};

/// The cosines and sines of all the angles, worked out once.
/// Both have the shape (context, head_size / 2).
pub struct Rope {
    cos: Tensor,
    sin: Tensor,
}

impl Rope {
    /// The angle for position p and pair i is p / 10000^(2i / head_size).
    /// So the first pair turns quickly and the last one very slowly.
    pub fn new(head_size: usize, context: usize, device: &Device) -> Result<Self> {
        todo!()
    }

    /// Turn `x`, which is (B, H, T, D). The first of its T tokens is at
    /// position `start`.
    ///
    /// Pair i is made of number i from the first half of D and number i from
    /// the second half. For halves a and b, the result is
    ///   a * cos - b * sin   and   a * sin + b * cos
    /// joined together again. `narrow(dim, start, length)` cuts out a part, and
    /// `Tensor::cat` joins.
    pub fn apply(&self, x: &Tensor, start: usize) -> Result<Tensor> {
        todo!()
    }
}
