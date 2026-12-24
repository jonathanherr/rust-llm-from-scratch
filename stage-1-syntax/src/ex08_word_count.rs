//! Exercise 8: putting it together with a HashMap.
//! Run with: cargo test --test ex08

use std::collections::HashMap;

/// Count how often each word appears. Words are separated by whitespace and
/// case is ignored, so "The the" is "the" twice. Leave punctuation alone.
/// Look up `split_whitespace` and `HashMap::entry`.
pub fn count_words(text: &str) -> HashMap<String, usize> {
    todo!()
}

/// Return the `n` most common words with their counts, most common first.
/// Put words with equal counts in alphabetical order.
/// If there are fewer than `n` words, return them all.
/// Build on count_words, collect into a Vec, then sort it.
pub fn top_words(text: &str, n: usize) -> Vec<(String, usize)> {
    todo!()
}
