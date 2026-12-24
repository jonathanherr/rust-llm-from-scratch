//! Exercise 3: replacing pairs, first with a new list, then in place.
//! Run with: cargo test --test ex03

use crate::ex02_pairs::Pair;

/// Return a copy of `tokens` with every `pair` replaced by `new_id`.
/// Work from left to right, and never use a token twice:
/// merging (1, 1) into 9 in [1, 1, 1] gives [9, 1].
pub fn merge(tokens: &[u32], pair: Pair, new_id: u32) -> Vec<u32> {
    todo!()
}

/// Do the same, but change the list you were given and allocate nothing.
///
/// In C++ you might read with one iterator and write with another. Here the
/// borrow checker won't let you hold `tokens.iter()` while you write to
/// `tokens`. Use two indexes instead, one to read and one to write, then cut
/// off the leftover tail with `truncate`.
pub fn merge_in_place(tokens: &mut Vec<u32>, pair: Pair, new_id: u32) {
    todo!()
}
