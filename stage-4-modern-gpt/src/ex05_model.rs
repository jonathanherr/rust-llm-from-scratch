//! Exercise 5: the whole model.
//! Run with: cargo test --test ex05

use candle_core::{Result, Tensor};
use candle_nn::{Embedding, Linear, Module, VarBuilder, embedding, linear_no_bias};

use crate::ex01_tensors::rms_norm;
use crate::ex02_config::GptConfig;
use crate::ex03_rope::Rope;
use crate::ex04_attention::{Attention, KvCache, linear_from_zero};

/// The small network after attention, up to 4 times the width and back down.
pub struct Mlp {
    up: Linear,
    down: Linear,
}

impl Mlp {
    pub fn new(width: usize, vb: VarBuilder) -> Result<Self> {
        Ok(Self {
            up: linear_no_bias(width, 4 * width, vb.pp("up"))?,
            down: linear_from_zero(4 * width, width, vb.pp("down"))?,
        })
    }
}

/// Candle's trait for anything that turns one tensor into another.
impl Module for Mlp {
    /// down(relu(up(x)) squared). Squaring the relu is a small change that was
    /// found to train better than a plain one.
    fn forward(&self, x: &Tensor) -> Result<Tensor> {
        todo!()
    }
}

pub struct Block {
    attention: Attention,
    mlp: Mlp,
}

impl Block {
    pub fn new(config: &GptConfig, layer: usize, vb: VarBuilder) -> Result<Self> {
        Ok(Self {
            attention: Attention::new(config, layer, vb.pp("attention"))?,
            mlp: Mlp::new(config.width, vb.pp("mlp"))?,
        })
    }

    /// x = x + attention(rms_norm(x)), then x = x + mlp(rms_norm(x)).
    pub fn forward(&self, x: &Tensor, rope: &Rope, cache: &mut KvCache) -> Result<Tensor> {
        todo!()
    }
}

pub struct Gpt {
    pub config: GptConfig,
    embedding: Embedding,
    blocks: Vec<Block>,
    head: Linear,
    rope: Rope,
}

impl Gpt {
    /// Where the weights are: the CPU or a GPU.
    pub fn device(&self) -> &candle_core::Device {
        self.head.weight().device()
    }

    /// Create the parts, giving each its own name:
    ///
    ///   embedding   `candle_nn::embedding(vocab_size, width, vb.pp("embedding"))`
    ///   blocks      a Vec of `depth` Blocks, named "blocks.0", "blocks.1"...
    ///   head        `linear_from_zero(width, vocab_size, vb.pp("head"))`
    ///   rope        from the head size and the context, on `vb.device()`
    ///
    /// The names matter. The optimizer and the saved files rely on them.
    pub fn new(config: GptConfig, vb: VarBuilder) -> Result<Self> {
        todo!()
    }

    /// `tokens` is (B, T), and the result is (B, T, vocab_size): for every
    /// position, a score for each token that could come next.
    ///
    ///   x = rms_norm(embedding(tokens))
    ///   x = each block in turn
    ///   scores = head(rms_norm(x))
    ///
    /// Use a new, empty cache for training. When writing text, keep the cache
    /// and pass only the tokens that the model hasn't seen yet.
    pub fn forward(&self, tokens: &Tensor, cache: &mut KvCache) -> Result<Tensor> {
        todo!()
    }
}
