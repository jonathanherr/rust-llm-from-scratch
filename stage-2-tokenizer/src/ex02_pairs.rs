//! Exercise 2: iterators and counting.
//! Run with: cargo test --test ex02

use std::collections::HashMap;

/// Two neighbouring tokens. A type alias, like `using` in C++.
pub type Pair = (u32, u32);

/// Count each pair of neighbouring tokens.
/// [1, 2, 1, 2] has (1, 2) twice and (2, 1) once.
/// `tokens.windows(2)` gives you every neighbouring pair as a slice.
pub fn count_pairs(tokens: &[u32]) -> HashMap<Pair, usize> {
    todo!()
}

/// Add the pairs in `tokens` to counts that already exist, counting each one
/// `weight` times. Training uses this: if " the" appears 900 times in the
/// text, it is much quicker to look at it once with a weight of 900.
/// Once this works, you can write `count_pairs` in terms of it.
pub fn add_pairs(counts: &mut HashMap<Pair, usize>, tokens: &[u32], weight: usize) {
    todo!()
}

/// Return the pair with the highest count, or None if there are no pairs.
/// If several share the highest count, return the smallest pair. Tuples
/// compare element by element, so (1, 9) < (2, 0).
///
/// The tie rule matters: a HashMap iterates in a random order, so without it
/// you would get a different tokenizer on every run.
/// Try `iter()` with `max_by_key`, and `std::cmp::Reverse` for the tie.
pub fn most_common_pair(counts: &HashMap<Pair, usize>) -> Option<Pair> {
    todo!()
}
