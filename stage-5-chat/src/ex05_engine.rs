//! Exercise 5: generating on one thread while printing on another.
//! Run with: cargo test --test ex05

use std::error::Error;
use std::sync::mpsc::Sender;

use modern_gpt::ex08_sampling::{Sampling, sample};
use modern_gpt::{Gpt, KvCache};
use rand::rngs::StdRng;

/// An error that may travel between threads.
pub type AnyError = Box<dyn Error + Send + Sync>;

/// Anything that can score the next token. With a trait in between, the engine
/// can be tested with a fake model that follows a script.
pub trait LanguageModel {
    /// The longest sequence the model can handle.
    fn context(&self) -> usize;

    /// Forget everything that was read.
    fn reset(&mut self);

    /// Read `tokens`, which follow whatever was read before, and return the
    /// scores for the token after them.
    fn read(&mut self, tokens: &[u32]) -> Result<Vec<f32>, AnyError>;
}

/// Your model from stage 4, together with its cache.
pub struct CachedGpt {
    model: Gpt,
    cache: KvCache,
}

impl CachedGpt {
    pub fn new(model: Gpt) -> Self {
        Self {
            model,
            cache: KvCache::new(),
        }
    }
}

/// Use `next_scores` from stage 4 for `read`.
impl LanguageModel for CachedGpt {
    fn context(&self) -> usize {
        todo!()
    }

    fn reset(&mut self) {
        todo!()
    }

    fn read(&mut self, tokens: &[u32]) -> Result<Vec<f32>, AnyError> {
        todo!()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    /// The model wrote the stop token.
    Finished,
    /// There is no more room in the context.
    OutOfRoom,
    /// Nobody is listening any more.
    Cancelled,
}

/// Write an answer to `prompt`, sending each token to `output` right away.
///
/// Reset the model and read the prompt. Then repeat: choose a token with
/// `sample`. If it is `stop`, the answer is Finished, and `stop` itself isn't
/// sent. Otherwise send it. If `send` fails, the answer was Cancelled.
/// Then let the model read the new token.
///
/// The model must never read more than `context()` tokens in total. When the
/// next one wouldn't fit, stop with OutOfRoom. A prompt that is too long is
/// OutOfRoom right away, without reading it.
///
/// `&mut dyn LanguageModel` would work too. With `impl`, the compiler makes a
/// separate copy of this function for each type of model, like a template.
pub fn answer(
    model: &mut impl LanguageModel,
    prompt: &[u32],
    stop: u32,
    sampling: Sampling,
    rng: &mut StdRng,
    output: &Sender<u32>,
) -> Result<Ending, AnyError> {
    todo!()
}
