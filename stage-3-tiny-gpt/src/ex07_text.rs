//! Exercise 7: from text to a loss, and from scores back to text.
//! Run with: cargo test --test ex07

use crate::ex01_value::Value;
use crate::ex04_layers::{cross_entropy, softmax};
use crate::ex05_model::{Gpt, Memory};

/// One token per character, which is enough for names. One extra token marks
/// both the start and the end of a name.
pub struct CharVocab {
    /// Every different character, sorted. A character's token is its index.
    characters: Vec<char>,
}

impl CharVocab {
    /// Collect the characters used in `names`.
    /// `sort` and then `dedup` leave one of each.
    pub fn new(names: &[&str]) -> Self {
        todo!()
    }

    /// The token that marks the start and end of a name: the one after the
    /// last character.
    pub fn boundary(&self) -> usize {
        self.characters.len()
    }

    /// The number of tokens, counting the boundary.
    pub fn size(&self) -> usize {
        self.characters.len() + 1
    }

    /// Turn a name into tokens, with a boundary at both ends. Return None if it
    /// has a character that isn't in the vocabulary.
    /// An iterator of Options can be collected into an `Option<Vec<_>>`.
    pub fn encode(&self, name: &str) -> Option<Vec<usize>> {
        todo!()
    }

    /// The character for a token, or None for the boundary.
    pub fn character(&self, token: usize) -> Option<char> {
        self.characters.get(token).copied()
    }
}

/// The average cross-entropy when predicting each token from those before it.
/// tokens[0] predicts tokens[1], then tokens[0..2] predict tokens[2], and so
/// on. Start with an empty Memory, and call `forward` once for each prediction.
/// If there are more predictions than `config.context`, stop at that many.
pub fn sequence_loss(model: &Gpt, tokens: &[usize]) -> Value {
    todo!()
}

/// Pick an index at random, where `probabilities[i]` is the chance of i.
/// `random` is a number from 0 up to 1. Walk along the list adding up the
/// probabilities, and return the first index where the total goes above it.
/// Rounding can leave the total just short of 1, so fall back to the last index.
pub fn pick(probabilities: &[f64], random: f64) -> usize {
    todo!()
}

/// Make up a new name. Start with the boundary token. Then keep picking the
/// next token until the boundary comes up, or the context is full.
/// Divide the scores by `temperature` before the softmax: a low temperature
/// plays it safe, and a high one takes risks.
pub fn generate(
    model: &Gpt,
    vocab: &CharVocab,
    temperature: f64,
    mut random: impl FnMut() -> f64,
) -> String {
    todo!()
}
