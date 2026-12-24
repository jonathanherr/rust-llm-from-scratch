//! Exercise 4: a struct that borrows, and your own iterator.
//! Run with: cargo test --test ex04
//!
//! GPT tokenizers cut text into word-like chunks first, and never merge across
//! a chunk boundary. Otherwise you would get tokens such as "e. T". The real
//! ones use a long regular expression. Ours follows simpler rules:
//!
//!   1. A chunk is a run of letters, a run of digits, or a run of anything
//!      else that isn't whitespace.
//!   2. One ordinary space directly before a run is part of its chunk.
//!   3. Any other whitespace character is a chunk by itself.
//!
//!   "Hi there, 42!" -> "Hi", " there", ",", " 42", "!"
//!   "a  b"          -> "a", " ", " b"

/// Walks over a text and yields its chunks. The struct holds a borrowed `&str`,
/// so it needs a lifetime: a `Chunks<'a>` can't outlive the text it reads.
pub struct Chunks<'a> {
    rest: &'a str,
}

impl<'a> Chunks<'a> {
    pub fn new(text: &'a str) -> Self {
        Chunks { rest: text }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharKind {
    Letter,
    Digit,
    Space,
    Other,
}

/// Classify a character with `is_alphabetic`, `is_numeric` and `is_whitespace`.
pub fn kind(c: char) -> CharKind {
    todo!()
}

/// Implementing `next` is all it takes: `for`, `map`, `collect` and the rest
/// then work on Chunks as well.
impl<'a> Iterator for Chunks<'a> {
    type Item = &'a str;

    /// Return the next chunk and move `self.rest` past it, or return None when
    /// there is no text left.
    /// Work out how many bytes the chunk has, then use `self.rest.split_at(n)`.
    /// `char_indices()` gives you each character with its byte position, and
    /// `strip_prefix(' ')` helps with rule 2.
    fn next(&mut self) -> Option<&'a str> {
        todo!()
    }
}
