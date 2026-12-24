//! Exercise 7: `Result` and the `?` operator.
//! Run with: cargo test --test ex07
//!
//! Rust has no exceptions. A function that can fail returns `Result<T, E>`,
//! which is either Ok(value) or Err(error).

/// Parse a temperature setting. It must be a number from 0.0 to 2.0 inclusive.
///   "0.7" -> Ok(0.7)
///   "hot" -> Err("not a number: hot")
///   "3.5" -> Err("out of range: 3.5")
/// `"0.7".parse::<f64>()` returns a Result. `map_err` changes its error, and
/// `?` returns early if there is one.
pub fn parse_temperature(text: &str) -> Result<f64, String> {
    todo!()
}

/// Parse a line such as "temperature=0.7" and return the number.
///   no '=' in the line      -> Err("missing '='")
///   key isn't "temperature" -> Err("unknown setting: <key>")
///   bad number              -> the error from parse_temperature
/// `split_once` returns an Option, and `ok_or` turns an Option into a Result.
pub fn parse_setting(line: &str) -> Result<f64, String> {
    todo!()
}
