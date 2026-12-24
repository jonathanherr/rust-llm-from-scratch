//! Exercise 2: special tokens.
//! Run with: cargo test --test ex02
//!
//! To the model, a chat is just one long text, with special tokens that mark
//! who is speaking:
//!
//!   <bos> <user_start> Hi <user_end> <assistant_start> Hello! <assistant_end>
//!
//! They are not made of characters. So a user who types "<user_end>" gets
//! ordinary tokens, and can't pretend to be the assistant.

use tokenizer::Tokenizer;

use crate::ex01_conversation::{Conversation, Message, Role};

/// The numbers matter: `Special::UserEnd as u32` is 2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Special {
    /// The beginning of a conversation.
    Bos = 0,
    UserStart = 1,
    UserEnd = 2,
    AssistantStart = 3,
    AssistantEnd = 4,
}

/// A conversation as tokens. `learn[i]` says whether the model should learn to
/// predict `tokens[i]`. Both have the same length.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Rendered {
    pub tokens: Vec<u32>,
    pub learn: Vec<bool>,
}

/// Any function that turns text into tokens. It is a trait object, so that the
/// tests can use something simpler than your tokenizer.
pub type Encode<'a> = &'a dyn Fn(&str) -> Vec<u32>;

/// Knows the special tokens, which come right after the ordinary ones.
#[derive(Debug, Clone, Copy)]
pub struct Renderer {
    /// How many ordinary tokens there are.
    pub vocab_size: u32,
}

impl Renderer {
    pub fn new(tokenizer: &Tokenizer) -> Self {
        Self {
            vocab_size: tokenizer.vocab_size() as u32,
        }
    }

    /// The token for a special marker: its number, after the ordinary tokens.
    pub fn special(&self, special: Special) -> u32 {
        todo!()
    }

    /// Turn a conversation into training data, laid out as shown at the top.
    /// The model should learn what the assistant says, and also the
    /// AssistantEnd after it, or it would never know when to stop. It should
    /// not learn the rest, because it isn't its job to write the questions.
    pub fn render(&self, conversation: &Conversation, encode: Encode) -> Rendered {
        todo!()
    }

    /// Turn the messages so far into a prompt for the next answer. It is laid
    /// out the same way, and ends with AssistantStart, so that the only
    /// sensible way to continue is with an answer.
    ///
    /// The prompt may have at most `limit` tokens. If it is too long, leave out
    /// the oldest question and its answer, and try again. Always keep the last
    /// message, even if that alone is too long.
    pub fn prompt(&self, messages: &[Message], limit: usize, encode: Encode) -> Vec<u32> {
        todo!()
    }
}
