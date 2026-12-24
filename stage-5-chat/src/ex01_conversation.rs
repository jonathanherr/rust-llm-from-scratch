//! Exercise 1: conversations as JSON.
//! Run with: cargo test --test ex01
//!
//! The training data has one conversation on each line, as JSON:
//!   {"messages":[{"role":"user","content":"Hi"},{"role":"assistant","content":"Hello!"}]}

use std::fmt;

use serde::{Deserialize, Serialize};

/// `rename_all` makes the JSON say "user" while the code says `User`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    User,
    Assistant,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub role: Role,
    pub content: String,
}

impl Message {
    /// `impl Into<String>` accepts a String, a &str, and anything else that can
    /// be turned into a String.
    pub fn new(role: Role, content: impl Into<String>) -> Self {
        todo!()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Conversation {
    pub messages: Vec<Message>,
}

#[derive(Debug, PartialEq)]
pub enum ConversationError {
    Empty,
    /// The message at this index is from the wrong side.
    WrongRole(usize),
    /// This line, counted from 1, isn't a valid conversation in JSON.
    BadJson {
        line: usize,
        reason: String,
    },
}

impl fmt::Display for ConversationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "the conversation has no messages"),
            Self::WrongRole(index) => write!(f, "message {index} is from the wrong side"),
            Self::BadJson { line, reason } => write!(f, "line {line}: {reason}"),
        }
    }
}

impl std::error::Error for ConversationError {}

impl Conversation {
    /// Check that the user goes first and that the two sides take turns.
    /// Return Empty, or WrongRole with the index of the first bad message.
    pub fn check(&self) -> Result<(), ConversationError> {
        todo!()
    }
}

/// Read a file with one conversation per line. Skip blank lines, but do count
/// them. Turn errors from `serde_json::from_str` into BadJson, with the
/// message of the original error as the reason. Check every conversation.
pub fn parse_conversations(text: &str) -> Result<Vec<Conversation>, ConversationError> {
    todo!()
}
