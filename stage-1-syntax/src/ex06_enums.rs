//! Exercise 6: enums that carry data, and `match`.
//! Run with: cargo test --test ex06
//!
//! A Rust enum is closer to std::variant or a TypeScript tagged union than to
//! a C enum: each variant can hold different data.

/// Something typed into a chat app.
#[derive(Debug, PartialEq)]
pub enum Command {
    Quit,
    SwitchModel(String),
    Say { text: String },
}

/// Turn a line of input into a Command:
///   "/quit"        -> Quit
///   "/model llama" -> SwitchModel("llama")
///   anything else  -> Say, with the whole line as its text
/// Ignore whitespace at both ends of the line. `strip_prefix` is useful here.
pub fn parse_command(line: &str) -> Command {
    todo!()
}

/// Describe a command:
///   Quit        -> "quitting"
///   SwitchModel -> "switching to llama"
///   Say         -> "saying 5 characters"
/// Use `match`. Then try deleting one arm to see what the compiler does.
pub fn describe(command: &Command) -> String {
    todo!()
}
