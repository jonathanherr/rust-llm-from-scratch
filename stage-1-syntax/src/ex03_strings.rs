//! Exercise 3: `&str`, `String` and `char`.
//! Run with: cargo test --test ex03

/// Build a chat prompt that looks like this (note the newline):
///   System: Be brief.
///   User: Hello
/// `format!` works a lot like a Python f-string.
pub fn build_prompt(system: &str, user: &str) -> String {
    todo!()
}

/// Return at most the first `max` characters of `text`. If anything was cut
/// off, add "..." to the end.
/// Strings are UTF-8, so `text[0..max]` counts bytes and can panic in the
/// middle of a character. Look at `.chars()` instead.
pub fn truncate(text: &str, max: usize) -> String {
    todo!()
}
