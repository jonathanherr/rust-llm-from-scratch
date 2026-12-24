//! Exercise 1: moving, borrowing and lifetimes.
//! Run with: cargo test --test ex01
//!
//! Token ids are `u32` throughout the course.

/// Turn text into its UTF-8 bytes, one token per byte. This is where every
/// BPE tokenizer starts: ids 0 to 255 are the raw bytes.
/// `text` is only borrowed. The Vec is new, so the caller owns it.
pub fn to_byte_tokens(text: &str) -> Vec<u32> {
    todo!()
}

/// Add `end` to the list and hand the list back.
/// This takes ownership (no `&`), so nothing is copied: the caller's Vec moves
/// in here and moves out again. `mut` belongs to our variable, not to the type.
pub fn with_end_token(mut tokens: Vec<u32>, end: u32) -> Vec<u32> {
    todo!()
}

/// Empty the caller's buffer and return what was in it, without cloning.
/// You can't move a value out from behind a `&mut`, because that would leave a
/// hole. Look at `std::mem::take`, which leaves an empty Vec behind.
pub fn drain_buffer(buffer: &mut Vec<u32>) -> Vec<u32> {
    todo!()
}

/// Return the longest word in `text`, without copying it. Words are separated
/// by whitespace. The first one wins a tie, and empty text gives "".
///
/// `'a` says that the result points into `text`, so it can't outlive it. The
/// compiler would work that out by itself here; it is written out so you can
/// see it. In C++ this is a string_view that the compiler checks for you.
pub fn longest_word<'a>(text: &'a str) -> &'a str {
    todo!()
}

/// Double every id that is below `limit`, changing the list in place.
/// Borrow each element mutably with `iter_mut`, and write through it with `*`.
pub fn double_below(tokens: &mut [u32], limit: u32) {
    todo!()
}
