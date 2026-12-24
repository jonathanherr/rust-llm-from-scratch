//! Teach a trained model to chat. Nothing to fill in here.
//!
//!   cargo run --release --bin finetune -- <model folder> <tokenizer> <conversations> <output folder> [steps]
//!
//! Add `--features metal` after `--release` to use an Apple GPU.

use std::env;
use std::error::Error;
use std::fs;
use std::path::Path;
use std::time::Instant;

use candle_nn::{AdamW, Optimizer, ParamsAdamW};
use chat::ex01_conversation::parse_conversations;
use chat::ex02_render::{Rendered, Renderer};
use chat::ex03_finetune::{chat_batch, weighted_loss};
use modern_gpt::{KvCache, best_device, checkpoint};
use rand::SeedableRng;
use rand::rngs::StdRng;
use rand::seq::IndexedRandom;
use tokenizer::Tokenizer;

const ROWS: usize = 16;
const LEARNING_RATE: f64 = 0.001;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [model, tokenizer, conversations, output, options @ ..] = args.as_slice() else {
        return Err(
            "usage: finetune <model folder> <tokenizer> <conversations> <output folder> [steps]"
                .into(),
        );
    };
    let steps: usize = options.first().map_or(Ok(300), |steps| steps.parse())?;

    let device = best_device()?;
    let tokenizer = Tokenizer::load(Path::new(tokenizer))?;
    let (model, weights) = checkpoint::load(Path::new(model), &device)?;
    let renderer = Renderer::new(&tokenizer);
    let conversations: Vec<Rendered> = parse_conversations(&fs::read_to_string(conversations)?)?
        .iter()
        .map(|conversation| renderer.render(conversation, &|text| tokenizer.encode(text)))
        .collect();
    println!("{} conversations, {device:?}", conversations.len());

    let mut optimizer = AdamW::new(
        weights.all_vars(),
        ParamsAdamW {
            lr: LEARNING_RATE,
            weight_decay: 0.0,
            ..Default::default()
        },
    )?;
    let mut rng = StdRng::seed_from_u64(0);
    let start = Instant::now();
    for step in 0..steps {
        let rows: Vec<&Rendered> = conversations.sample(&mut rng, ROWS).collect();
        let batch = chat_batch(&rows, model.config.context);
        let (inputs, targets, weights) = batch.into_tensors(&device)?;
        let scores = model.forward(&inputs, &mut KvCache::new())?;
        let loss = weighted_loss(&scores, &targets, &weights)?;
        optimizer.set_learning_rate(LEARNING_RATE * (1.0 - step as f64 / steps as f64));
        optimizer.backward_step(&loss)?;
        if (step + 1) % 25 == 0 || step + 1 == steps {
            println!(
                "step {:5}  loss {:.3}  {:.0?}",
                step + 1,
                loss.to_scalar::<f32>()?,
                start.elapsed()
            );
        }
    }
    checkpoint::save(Path::new(output), &model.config, &weights)
}
