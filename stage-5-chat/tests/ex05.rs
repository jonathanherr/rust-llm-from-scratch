use std::sync::mpsc::channel;
use std::thread;

use candle_core::{Device, Result};
use chat::ex05_engine::*;
use modern_gpt::ex08_sampling::Sampling;
use modern_gpt::{GptConfig, KvCache, checkpoint};
use rand::SeedableRng;
use rand::rngs::StdRng;

const STOP: u32 = 9;
const BEST: Sampling = Sampling {
    temperature: 0.0,
    top_k: 1,
};

/// Always wants to say the token after the last one it read: 1, 2, 3...
struct Counter {
    context: usize,
    /// Every call to `read` since the last reset.
    reads: Vec<Vec<u32>>,
}

impl Counter {
    fn new(context: usize) -> Self {
        // Left over from an earlier answer.
        let reads = vec![vec![7, 7, 7]];
        Self { context, reads }
    }
}

impl LanguageModel for Counter {
    fn context(&self) -> usize {
        self.context
    }

    fn reset(&mut self) {
        self.reads.clear();
    }

    fn read(&mut self, tokens: &[u32]) -> std::result::Result<Vec<f32>, AnyError> {
        self.reads.push(tokens.to_vec());
        let total: usize = self.reads.iter().map(Vec::len).sum();
        if total > self.context {
            return Err("read more than fits in the context".into());
        }
        let last = *tokens.last().ok_or("nothing to read")?;
        let mut scores = vec![0.0; 10];
        scores[last as usize + 1] = 1.0;
        Ok(scores)
    }
}

fn run(model: &mut Counter, prompt: &[u32]) -> (Ending, Vec<u32>) {
    let (sender, receiver) = channel();
    let mut rng = StdRng::seed_from_u64(0);
    let ending = answer(model, prompt, STOP, BEST, &mut rng, &sender).unwrap();
    drop(sender);
    (ending, receiver.iter().collect())
}

#[test]
fn answers_until_the_stop_token() {
    let mut model = Counter::new(100);
    assert_eq!(run(&mut model, &[3, 5]), (Ending::Finished, vec![6, 7, 8]));
    // The prompt in one go, and then only what is new.
    assert_eq!(model.reads, [vec![3, 5], vec![6], vec![7], vec![8]]);
}

#[test]
fn runs_out_of_room() {
    let mut model = Counter::new(4);
    let (ending, tokens) = run(&mut model, &[0, 1]);
    assert_eq!(ending, Ending::OutOfRoom);
    // After reading four tokens it can still choose a fifth.
    assert_eq!(tokens, [2, 3, 4]);
    assert_eq!(run(&mut model, &[0; 5]), (Ending::OutOfRoom, vec![]));
    assert!(model.reads.is_empty());
}

#[test]
fn stops_when_nobody_listens() {
    let (sender, receiver) = channel();
    drop(receiver);
    let mut model = Counter::new(100);
    let mut rng = StdRng::seed_from_u64(0);
    let ending = answer(&mut model, &[0], STOP, BEST, &mut rng, &sender).unwrap();
    assert_eq!(ending, Ending::Cancelled);
    assert_eq!(model.reads.len(), 1);
}

#[test]
fn works_from_another_thread() {
    let (sender, receiver) = channel();
    let worker = thread::spawn(move || {
        let mut rng = StdRng::seed_from_u64(0);
        answer(&mut Counter::new(100), &[4], STOP, BEST, &mut rng, &sender).unwrap()
    });
    assert_eq!(receiver.iter().collect::<Vec<_>>(), [5, 6, 7, 8]);
    assert_eq!(worker.join().unwrap(), Ending::Finished);
}

#[test]
fn wraps_the_real_model() -> Result<()> {
    let config = GptConfig {
        vocab_size: 10,
        context: 8,
        depth: 1,
        width: 8,
        heads: 2,
        kv_heads: 1,
    };
    let (gpt, weights) = checkpoint::create(config, &Device::Cpu)?;
    for var in weights.all_vars() {
        var.set(&var.randn_like(0.0, 1.0)?)?;
    }
    let expected = gpt.next_scores(&[1, 2, 3], &mut KvCache::new())?;

    let mut model = CachedGpt::new(gpt);
    assert_eq!(model.context(), 8);
    for _ in 0..2 {
        model.reset();
        model.read(&[1, 2]).unwrap();
        let scores = model.read(&[3]).unwrap();
        for (a, b) in scores.iter().zip(&expected) {
            assert!((a - b).abs() < 1e-3, "{scores:?} is not {expected:?}");
        }
    }
    Ok(())
}
