//! Exercise 5: a proper error type.
//! Run with: cargo test --test ex05
//!
//! Stage 1 used String for errors. Libraries define an enum instead, so callers
//! can `match` on what went wrong.

use std::fmt;

#[derive(Debug)]
pub enum TokenizerError {
    /// The requested vocabulary can't even hold the 256 byte tokens.
    VocabTooSmall(usize),
    /// A token id that isn't in the vocabulary.
    UnknownToken(u32),
    /// The decoded bytes are not valid UTF-8.
    InvalidUtf8,
    /// A line in a saved tokenizer that makes no sense. Lines count from 1.
    BadLine(usize),
    /// Reading or writing the file failed.
    Io(std::io::Error),
}

/// `Display` is what `{}` and `to_string()` use, like Java's toString.
impl fmt::Display for TokenizerError {
    /// Write these messages, using `write!(f, "...")`:
    ///   VocabTooSmall(10) -> "vocabulary size 10 is below 256"
    ///   UnknownToken(999) -> "unknown token 999"
    ///   InvalidUtf8       -> "tokens do not decode to valid UTF-8"
    ///   BadLine(3)        -> "line 3 is not a valid merge"
    ///   Io(e)             -> "file error: " and then the message of e
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

/// Marks this as an error type. Nothing to fill in: it builds on Debug and
/// Display. It is what lets `main` return `Result<(), Box<dyn Error>>`.
impl std::error::Error for TokenizerError {}

/// `?` calls `From` to convert errors. With this in place, a function that
/// returns TokenizerError can use `?` directly on file operations.
impl From<std::io::Error> for TokenizerError {
    fn from(error: std::io::Error) -> Self {
        todo!()
    }
}

/// Parse a line such as "104 101" into a pair. Return BadLine(line_number) if
/// it isn't exactly two numbers.
pub fn parse_merge(line: &str, line_number: usize) -> Result<(u32, u32), TokenizerError> {
    todo!()
}
