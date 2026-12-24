//! Exercise 4: printing text while it is being written.
//! Run with: cargo test --test ex04
//!
//! A token can end halfway through a character. If we printed the bytes as they
//! come in, "é" could show up as two pieces of nonsense.

/// Takes bytes in, and gives text out as soon as its characters are complete.
#[derive(Debug, Default)]
pub struct Utf8Buffer {
    waiting: Vec<u8>,
}

impl Utf8Buffer {
    /// Add bytes, and return all the text that is complete.
    ///
    /// `std::str::from_utf8` says how far the bytes are valid. Its error has
    /// two methods that help:
    ///
    ///   valid_up_to()  how many bytes at the start are fine
    ///   error_len()    None if the text just stops in the middle of a
    ///                  character, or Some(n) if the next n bytes can never
    ///                  become one
    ///
    /// Keep an unfinished character for next time. Replace bytes that can never
    /// be valid with '\u{FFFD}', which shows as �, and carry on after them.
    pub fn push(&mut self, bytes: &[u8]) -> String {
        todo!()
    }

    /// The text has ended. Return '\u{FFFD}' if half a character is left over,
    /// and otherwise an empty String.
    /// This takes `self` and not `&mut self`, so nobody can push afterwards.
    pub fn finish(self) -> String {
        todo!()
    }
}
