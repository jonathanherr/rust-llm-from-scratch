//! Exercise 1: functions, numeric types and casts.
//! Run with: cargo test --test ex01

/// Estimate how many tokens a language model would see in a text of
/// `char_count` characters. Use the rule of thumb of 4 characters per token,
/// rounding up. So 0 -> 0, 1 -> 1, 4 -> 1, 5 -> 2.
pub fn estimate_tokens(char_count: usize) -> usize {
    todo!()
}

/// Return `used / limit` as a percentage, so 1 of 4 -> 25.0.
/// Rust never converts between number types for you: you need `as f64`.
/// You can assume `limit` is not zero.
pub fn percent_used(used: u32, limit: u32) -> f64 {
    todo!()
}
