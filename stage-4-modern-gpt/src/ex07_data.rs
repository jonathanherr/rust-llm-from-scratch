//! Exercise 7: threads and channels.
//! Run with: cargo test --test ex07
//!
//! The borrow rules also rule out data races. If two threads could change the
//! same thing at once, the program doesn't compile.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, sync_channel};
use std::thread::{self, JoinHandle};

use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

/// Training examples, laid out row after row. The target for each input token
/// is the token that follows it in the text.
#[derive(Debug, Clone, PartialEq)]
pub struct Batch {
    pub inputs: Vec<u32>,
    pub targets: Vec<u32>,
}

/// Cut `rows` pieces out of random places in `tokens`. Each has `columns`
/// inputs, and the same number of targets, which start one token later.
/// So a row needs `columns + 1` tokens. Use `rng.random_range(a..b)`, and make
/// sure that the very last position can be picked too.
/// You can assume that `tokens` is long enough.
pub fn random_batch(tokens: &[u32], rows: usize, columns: usize, rng: &mut StdRng) -> Batch {
    todo!()
}

/// Prepare batches on another thread, so the GPU never has to wait for one.
///
///   1. Make a channel with `sync_channel(ahead)`. It holds at most `ahead`
///      batches, and `send` waits while it is full.
///   2. Spawn a thread with a `move` closure, which takes ownership of what it
///      uses. It makes an `StdRng::seed_from_u64(seed)`, and sends one random
///      batch after another.
///   3. Return the receiving end, and the handle of the thread.
///
/// The thread must stop when nobody is listening. `send` returns an Err once
/// the Receiver has been dropped.
///
/// `Arc` is an Rc that is safe to share between threads. If you try this with
/// an Rc, the compiler will refuse.
pub fn spawn_batches(
    tokens: Arc<[u32]>,
    rows: usize,
    columns: usize,
    seed: u64,
    ahead: usize,
) -> (Receiver<Batch>, JoinHandle<()>) {
    todo!()
}

/// Encode a long text on several threads. The result has to be the same as
/// `encode(text)`.
///
///   1. Cut the text into at most `threads` parts of about the same size, each
///      ending just after a newline. The stage 2 tokenizer never merges across
///      a newline, so nothing changes there.
///   2. Give each part a thread of its own inside `thread::scope`. Scoped
///      threads can borrow `text`, because they must finish before it returns.
///   3. Join the results in the original order.
///
/// `Sync` means that several threads may use `encode` at the same time.
///
/// For step 1, look for the first newline at or after the point where a part
/// should end. Search the bytes (`as_bytes()`), since that point may be in the
/// middle of a character. A newline is always a single byte.
pub fn parallel_encode(
    text: &str,
    threads: usize,
    encode: impl Fn(&str) -> Vec<u32> + Sync,
) -> Vec<u32> {
    todo!()
}
