//! Exercise 5: the GPT itself.
//! Run with: cargo test --test ex05
//!
//! The model reads one token at a time and returns a score for every token
//! that could come next.

use crate::ex01_value::Value;
use crate::ex04_layers::{Matrix, add, dot, linear, matrix, rms_norm, softmax};

#[derive(Debug, Clone, Copy)]
pub struct Config {
    pub vocab_size: usize,
    /// The longest sequence the model can handle.
    pub context: usize,
    /// How many numbers represent each token inside the model.
    pub width: usize,
    /// Must divide `width` evenly.
    pub heads: usize,
    pub layers: usize,
}

pub struct Layer {
    // Attention, each `width` by `width`.
    query: Matrix,
    key: Matrix,
    value: Matrix,
    output: Matrix,
    // The small network after it: up to 4 times the width, and back down.
    up: Matrix,
    down: Matrix,
}

pub struct Gpt {
    pub config: Config,
    /// One row per token.
    token_embedding: Matrix,
    /// One row per position.
    position_embedding: Matrix,
    layers: Vec<Layer>,
    /// `vocab_size` by `width`: turns the final vector into scores.
    head: Matrix,
}

/// What the model remembers about the tokens so far: for each layer, the key
/// and value vector of every token. `Default` gives an empty one.
#[derive(Default)]
pub struct Memory {
    layers: Vec<LayerMemory>,
}

#[derive(Default, Clone)]
struct LayerMemory {
    keys: Vec<Vec<Value>>,
    values: Vec<Vec<Value>>,
}

/// One attention head. `query` says what this token is looking for, and there
/// is one key and one value for each token so far, this one included.
///
///   1. Score each key: its dot product with the query, divided by the square
///      root of the query's length.
///   2. Turn the scores into weights with softmax.
///   3. Return the weighted sum of the values.
///
/// So each token gathers information from the tokens that match its query.
pub fn attention(query: &[Value], keys: &[&[Value]], values: &[&[Value]]) -> Vec<Value> {
    todo!()
}

impl Gpt {
    /// Make a model with every weight taken from `init`.
    /// Nothing to fill in here: check the shapes against the structs above.
    pub fn new(config: Config, mut init: impl FnMut() -> f64) -> Self {
        assert!(config.width.is_multiple_of(config.heads));
        let init = &mut init;
        let width = config.width;
        Self {
            config,
            token_embedding: matrix(config.vocab_size, width, init),
            position_embedding: matrix(config.context, width, init),
            layers: (0..config.layers)
                .map(|_| Layer {
                    query: matrix(width, width, init),
                    key: matrix(width, width, init),
                    value: matrix(width, width, init),
                    output: matrix(width, width, init),
                    up: matrix(4 * width, width, init),
                    down: matrix(width, 4 * width, init),
                })
                .collect(),
            head: matrix(config.vocab_size, width, init),
        }
    }

    /// Every weight in the model, for the optimizer. The clones are pointers to
    /// the same weights. Any order will do, as long as it is always the same.
    /// `flatten` turns a list of rows into one long list.
    pub fn parameters(&self) -> Vec<Value> {
        todo!()
    }

    /// Read one token and return a score for each possible next token.
    /// `position` counts from 0, and `memory` holds the tokens before this one.
    ///
    ///   x = rms_norm(token embedding + position embedding)
    ///   for each layer:
    ///       x = x + attend(rms_norm(x))
    ///       x = x + down(relu(up(rms_norm(x))))
    ///   scores = head(x)
    ///
    /// Adding to x, rather than replacing it, lets gradients reach the early
    /// layers easily. These are called residual connections.
    pub fn forward(&self, token: usize, position: usize, memory: &mut Memory) -> Vec<Value> {
        todo!()
    }

    /// Attention with several heads. Do this before `forward`.
    ///
    ///   1. Make the query, key and value for this token with `linear`.
    ///   2. Push the key and the value onto the memory.
    ///   3. Cut the vectors into `heads` equal parts, and run `attention` on
    ///      each part separately. Each head can look for something different.
    ///   4. Join the results, and pass them through `layer.output`.
    fn attend(&self, layer: &Layer, x: &[Value], memory: &mut LayerMemory) -> Vec<Value> {
        todo!()
    }
}
