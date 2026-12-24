//! Exercise 2: the builder pattern, and derives from other crates.
//! Run with: cargo test --test ex02
//!
//! Rust has no default or named arguments. When something has many settings, a
//! builder is the usual answer.

use std::fmt;

use serde::{Deserialize, Serialize};

/// `Serialize` and `Deserialize` come from the serde crate. They let
/// `serde_json` turn this struct into JSON and back.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GptConfig {
    pub vocab_size: usize,
    /// The longest sequence the model can handle.
    pub context: usize,
    /// The number of layers.
    pub depth: usize,
    pub width: usize,
    pub heads: usize,
    /// Heads for the keys and values. Fewer than `heads` saves memory.
    pub kv_heads: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ConfigError {
    /// This setting is zero.
    Zero(&'static str),
    HeadsDontDivideWidth,
    KvHeadsDontDivideHeads,
    /// Rotary embeddings work on pairs of numbers.
    OddHeadSize,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Zero(name) => write!(f, "{name} must be more than zero"),
            Self::HeadsDontDivideWidth => write!(f, "width must be a multiple of heads"),
            Self::KvHeadsDontDivideHeads => write!(f, "heads must be a multiple of kv_heads"),
            Self::OddHeadSize => write!(f, "width / heads must be even"),
        }
    }
}

impl std::error::Error for ConfigError {}

/// Settings that were not given stay None.
#[derive(Debug, Clone)]
pub struct GptConfigBuilder {
    vocab_size: usize,
    context: usize,
    depth: usize,
    width: Option<usize>,
    heads: Option<usize>,
    kv_heads: Option<usize>,
}

impl GptConfig {
    /// Start building. The vocabulary size has no sensible default, so it is
    /// asked for here. `context` starts at 256 and `depth` at 4.
    pub fn builder(vocab_size: usize) -> GptConfigBuilder {
        GptConfigBuilder {
            vocab_size,
            context: 256,
            depth: 4,
            width: None,
            heads: None,
            kv_heads: None,
        }
    }

    /// The size of one head.
    pub fn head_size(&self) -> usize {
        self.width / self.heads
    }
}

impl GptConfigBuilder {
    /// Each method takes the builder and returns it, so that calls chain:
    ///   GptConfig::builder(1024).depth(6).context(512).build()?
    pub fn context(mut self, context: usize) -> Self {
        self.context = context;
        self
    }

    pub fn depth(mut self, depth: usize) -> Self {
        todo!()
    }

    pub fn width(mut self, width: usize) -> Self {
        todo!()
    }

    pub fn heads(mut self, heads: usize) -> Self {
        todo!()
    }

    pub fn kv_heads(mut self, kv_heads: usize) -> Self {
        todo!()
    }

    /// Fill in what is missing, and check the result.
    ///
    /// As in nanochat, `depth` is the one dial that sets the rest: `width`
    /// defaults to 64 * depth, `heads` to depth, and `kv_heads` to `heads`.
    ///
    /// Return an error in this order: Zero for vocab_size, context, depth,
    /// width, heads or kv_heads, then the other errors as listed in the enum.
    pub fn build(self) -> Result<GptConfig, ConfigError> {
        todo!()
    }
}
