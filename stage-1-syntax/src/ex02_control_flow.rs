//! Exercise 2: `if` as an expression, loops and ranges.
//! Run with: cargo test --test ex02

/// Describe a model's sampling temperature:
///   below 0.3            -> "focused"
///   0.3 up to, not incl. 1.0 -> "balanced"
///   1.0 and above        -> "creative"
/// Try it as a single `if` expression with no `return` and no semicolons.
pub fn describe_temperature(temperature: f64) -> &'static str {
    todo!()
}

/// Add up every number from 1 to `n` inclusive that divides by 3 or 5.
/// Use a `for` loop over a range, and a `mut` variable.
pub fn sum_of_multiples(n: u32) -> u32 {
    todo!()
}

/// Return the smallest power of two that is >= `n`. For 0, return 1.
/// The standard library can do this, but use `loop` and `break <value>` here.
pub fn next_power_of_two(n: u32) -> u32 {
    todo!()
}
