//! Exercise 8: writing text.
//! Run with: cargo test --test ex08

use candle_core::{Result, Tensor};
use rand::RngExt;
use rand::rngs::StdRng;

use crate::ex04_attention::KvCache;
use crate::ex05_model::Gpt;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sampling {
    /// 0 always takes the best token. Higher values take more risks.
    pub temperature: f32,
    /// Only choose among this many of the best tokens.
    pub top_k: usize,
}

/// Choose the next token from its scores.
///
///   1. If the temperature is 0, return the index of the highest score.
///   2. Sort the indexes by score, highest first, and keep the first `top_k`
///      (at least one). An f32 isn't fully ordered because of NaN, so `sort`
///      won't take it. Use `sort_by` with `total_cmp`.
///   3. Give each a weight of e^((score - best score) / temperature).
///   4. Pick one with a chance in proportion to its weight. `rng.random::<f32>()`
///      is a number from 0 up to 1.
pub fn sample(scores: &[f32], sampling: Sampling, rng: &mut StdRng) -> u32 {
    todo!()
}

impl Gpt {
    /// Read `tokens`, which come after whatever is in the cache, and return the
    /// scores for the token that follows the last one.
    /// Make a (1, T) tensor with `Tensor::new(tokens, device)?.unsqueeze(0)?`,
    /// and get the last row out with `i` from `IndexOp`, or with `get`.
    /// `to_vec1::<f32>()` copies a tensor from the GPU into a Vec.
    pub fn next_scores(&self, tokens: &[u32], cache: &mut KvCache) -> Result<Vec<f32>> {
        todo!()
    }

    /// Continue `prompt` with up to `count` new tokens, and return only those.
    /// Read the whole prompt at once, and after that one new token at a time.
    /// Stop early once the prompt and the new tokens fill the context.
    pub fn generate(
        &self,
        prompt: &[u32],
        count: usize,
        sampling: Sampling,
        rng: &mut StdRng,
    ) -> Result<Vec<u32>> {
        todo!()
    }
}
