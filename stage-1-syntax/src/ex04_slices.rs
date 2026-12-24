//! Exercise 4: slices, `Vec` and a first look at `Option`.
//! Run with: cargo test --test ex04
//!
//! `&[f64]` is a borrowed view of a run of f64s: a pointer and a length, like
//! std::span in C++. A `&Vec<f64>` can be passed wherever `&[f64]` is wanted.

/// The dot product: multiply matching elements and add up the results.
/// You can assume both slices have the same length.
pub fn dot(a: &[f64], b: &[f64]) -> f64 {
    todo!()
}

/// Return a new Vec with every score divided by the total of all scores.
/// You can assume the total is not zero.
pub fn normalise(scores: &[f64]) -> Vec<f64> {
    todo!()
}

/// Return the index of the largest score, or None if the slice is empty.
/// If there is a tie, return the first one.
pub fn index_of_max(scores: &[f64]) -> Option<usize> {
    todo!()
}
