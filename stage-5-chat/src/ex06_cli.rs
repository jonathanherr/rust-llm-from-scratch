//! Exercise 6: the command line.
//! Run with: cargo test --test ex06
//!
//! In a larger program you would use the clap crate for the options. Doing it
//! by hand once shows how little there is to it.

use std::path::PathBuf;
use std::str::FromStr;

/// The options of the chat program.
#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    pub model: PathBuf,
    pub tokenizer: PathBuf,
    pub temperature: f32,
    pub top_k: usize,
}

impl Options {
    /// Parse the arguments, without the name of the program:
    ///
    ///   --model <folder>        required
    ///   --tokenizer <file>      required
    ///   --temperature <number>  0.7 if it isn't given
    ///   --top-k <number>        50 if it isn't given
    ///
    /// They can come in any order. The errors are:
    ///
    ///   "unknown option: --speed"
    ///   "--model needs a value"
    ///   "bad value for --top-k: many"
    ///   "--model is required"          (check the model before the tokenizer)
    pub fn parse(mut args: impl Iterator<Item = String>) -> Result<Self, String> {
        todo!()
    }
}

/// Parse the value of an option as any type that can be made from text. The
/// error is "bad value for <name>: <text>".
/// `T: FromStr` is what `text.parse::<T>()` needs.
pub fn parse_value<T: FromStr>(name: &str, text: &str) -> Result<T, String> {
    todo!()
}

/// Something typed during the chat.
#[derive(Debug, Clone, PartialEq)]
pub enum Input {
    Say(String),
    Reset,
    Temperature(f32),
    Quit,
    /// Nothing but whitespace.
    Nothing,
}

/// Implementing FromStr lets you write `line.parse::<Input>()`.
impl FromStr for Input {
    type Err = String;

    /// Ignore whitespace at both ends.
    ///
    ///   "/reset", "/quit"   the matching command
    ///   "/temperature 0.5"  Temperature(0.5), using parse_value with the name
    ///                       "/temperature"
    ///   "/dance"            the error "unknown command: /dance"
    ///   ""                  Nothing
    ///   anything else       Say
    fn from_str(line: &str) -> Result<Self, String> {
        todo!()
    }
}
