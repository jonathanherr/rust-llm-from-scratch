//! Exercise 4: attention with fewer key heads, and a cache.
//! Run with: cargo test --test ex04

use candle_core::{D, Result, Tensor};
use candle_nn::{Init, Linear, Module, VarBuilder, linear_no_bias};

use crate::ex01_tensors::{causal_mask, repeat_heads, rms_norm};
use crate::ex02_config::GptConfig;
use crate::ex03_rope::Rope;

/// The keys and values of the tokens read so far, for each layer.
///
/// Without it, writing token 100 would mean reading the other 99 again. It is
/// the Memory from stage 3, stored as tensors.
#[derive(Default)]
pub struct KvCache {
    /// A key tensor and a value tensor per layer, each (B, kv_heads, T, D).
    layers: Vec<(Tensor, Tensor)>,
}

impl KvCache {
    pub fn new() -> Self {
        Self::default()
    }

    /// How many tokens layer number `layer` has seen. It is 0 for a layer that
    /// isn't in the cache yet. `dim(2)` is the size of dimension T.
    pub fn len(&self, layer: usize) -> Result<usize> {
        todo!()
    }

    /// Add new keys and values after the ones already there, and return all of
    /// them. Layers arrive in order, so a layer that is missing can be pushed.
    /// Cloning a Tensor is cheap: it only copies a pointer, like Rc.
    pub fn append(
        &mut self,
        layer: usize,
        keys: Tensor,
        values: Tensor,
    ) -> Result<(Tensor, Tensor)> {
        todo!()
    }
}

/// A linear layer that starts at zero, so that a new block changes nothing and
/// the model can switch it on gradually. Nothing to fill in here.
pub(crate) fn linear_from_zero(inputs: usize, outputs: usize, vb: VarBuilder) -> Result<Linear> {
    let weight = vb.get_with_hints((outputs, inputs), "weight", Init::Const(0.0))?;
    Ok(Linear::new(weight, None))
}

pub struct Attention {
    layer: usize,
    heads: usize,
    kv_heads: usize,
    head_size: usize,
    query: Linear,
    key: Linear,
    value: Linear,
    output: Linear,
}

impl Attention {
    /// Nothing to fill in here. A VarBuilder creates the weights, or finds them
    /// in a file that was loaded. `pp` adds a name to the path, so the query
    /// weights of layer 0 are called "blocks.0.attention.query.weight".
    pub fn new(config: &GptConfig, layer: usize, vb: VarBuilder) -> Result<Self> {
        let (width, size) = (config.width, config.head_size());
        Ok(Self {
            layer,
            heads: config.heads,
            kv_heads: config.kv_heads,
            head_size: size,
            query: linear_no_bias(width, config.heads * size, vb.pp("query"))?,
            key: linear_no_bias(width, config.kv_heads * size, vb.pp("key"))?,
            value: linear_no_bias(width, config.kv_heads * size, vb.pp("value"))?,
            output: linear_from_zero(width, width, vb.pp("output"))?,
        })
    }

    /// Turn (B, T, heads * D) into (B, heads, T, D). Use `reshape` to split the
    /// last dimension, then `transpose`. Finish with `contiguous()`, which
    /// puts the numbers back in order in memory.
    fn split_heads(&self, x: &Tensor, heads: usize) -> Result<Tensor> {
        todo!()
    }

    /// `x` is (B, T, width), and so is the result.
    ///
    ///   1. Make queries, keys and values, and split them into heads.
    ///   2. Turn the queries and keys with `rope`. These tokens start at
    ///      position `cache.len(layer)`.
    ///   3. Use rms_norm on the queries and keys. This "QK norm" keeps the
    ///      scores from exploding, which makes training steadier.
    ///   4. Append the keys and values to the cache, and carry on with all of
    ///      them. Repeat their heads to match the number of query heads.
    ///   5. scores = queries times keys transposed, divided by sqrt(D). Add the
    ///      causal mask, and take the softmax over the last dimension with
    ///      `candle_nn::ops::softmax`.
    ///   6. Multiply by the values, put the heads back together into
    ///      (B, T, width), and apply `output`.
    pub fn forward(&self, x: &Tensor, rope: &Rope, cache: &mut KvCache) -> Result<Tensor> {
        todo!()
    }
}
