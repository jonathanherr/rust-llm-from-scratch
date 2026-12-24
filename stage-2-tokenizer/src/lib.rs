//! Stage 2: a byte pair encoding (BPE) tokenizer.

// Quietens warnings from code the `todo!()` stubs don't use yet.
// Delete this line when you finish the stage.
#![allow(unused_variables, unused_imports, unused_mut, dead_code)]

pub mod ex01_ownership;
pub mod ex02_pairs;
pub mod ex03_merge;
pub mod ex04_chunks;
pub mod ex05_errors;
pub mod ex06_tokenizer;

// Re-exports, so other crates can write `use tokenizer::Tokenizer`.
pub use ex05_errors::TokenizerError;
pub use ex06_tokenizer::Tokenizer;
