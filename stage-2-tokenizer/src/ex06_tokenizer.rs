//! Exercise 6: the tokenizer itself.
//! Run with: cargo test --test ex06
//!
//! Do the functions in the order they appear. Each one leans on the exercises
//! before it.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::ex01_ownership::to_byte_tokens;
use crate::ex02_pairs::{Pair, add_pairs, most_common_pair};
use crate::ex03_merge::merge_in_place;
use crate::ex04_chunks::Chunks;
use crate::ex05_errors::{TokenizerError, parse_merge};

/// Ids 0 to 255 are bytes. Every merge adds one id after that, so merge number
/// `i` creates token `256 + i`.
#[derive(Debug, Clone, PartialEq)]
pub struct Tokenizer {
    /// The merges, in the order they were learned.
    merges: Vec<Pair>,
    /// The same merges as a lookup from a pair to the token it becomes.
    ids: HashMap<Pair, u32>,
    /// The bytes each token stands for, indexed by token id.
    vocab: Vec<Vec<u8>>,
}

impl Tokenizer {
    /// Build a tokenizer from a list of merges.
    /// Start `vocab` with the 256 single bytes. The bytes of a merged token are
    /// the bytes of its left half followed by those of its right half.
    /// If merge number `i` uses an id that doesn't exist yet, return
    /// BadLine(i + 1). `vocab.get(id as usize)` returns an Option.
    pub fn from_merges(merges: Vec<Pair>) -> Result<Self, TokenizerError> {
        todo!()
    }

    /// The number of tokens, counting the 256 bytes.
    pub fn vocab_size(&self) -> usize {
        self.vocab.len()
    }

    /// The bytes a token stands for, or None if there is no such token.
    /// The slice borrows from the tokenizer, so nothing is copied.
    pub fn token_bytes(&self, id: u32) -> Option<&[u8]> {
        self.vocab.get(id as usize).map(Vec::as_slice)
    }

    /// Learn merges from `text` until there are `vocab_size` tokens:
    ///
    ///   1. Return VocabTooSmall if `vocab_size` is below 256.
    ///   2. Cut the text into Chunks, and count how often each one appears.
    ///   3. Turn each distinct chunk into byte tokens, keeping its count.
    ///   4. Repeat: add up the pairs over all chunks, using the counts as
    ///      weights, pick the most common pair, and merge it everywhere.
    ///
    /// Stop early if there are no pairs left. Finish with `from_merges`.
    pub fn train(text: &str, vocab_size: usize) -> Result<Self, TokenizerError> {
        todo!()
    }

    /// Turn text into tokens. For each chunk, start from its bytes. Then, while
    /// any neighbouring pair has a merge, apply the one that was learned first,
    /// which is the one with the lowest new id.
    /// The order matters: later merges are built out of earlier ones.
    pub fn encode(&self, text: &str) -> Vec<u32> {
        todo!()
    }

    /// Turn tokens back into text. Join the bytes of all the tokens first, and
    /// only then convert with `String::from_utf8`, because one character can be
    /// spread over several tokens.
    pub fn decode(&self, tokens: &[u32]) -> Result<String, TokenizerError> {
        todo!()
    }

    /// Save the merges to a text file, one per line, such as "104 101".
    /// Everything else can be rebuilt from them. Use `fs::write`.
    pub fn save(&self, path: &Path) -> Result<(), TokenizerError> {
        todo!()
    }

    /// Load a file written by `save`. Use `fs::read_to_string` and
    /// `parse_merge`. An iterator of Results can be collected into a
    /// `Result<Vec<_>, _>`, which stops at the first error.
    pub fn load(path: &Path) -> Result<Self, TokenizerError> {
        todo!()
    }
}
