//! Train a model on a text file. Nothing to fill in here.
//!
//!   cargo run --release --bin train -- <text file> <tokenizer> <output folder> [depth] [steps]
//!
//! Add `--features metal` after `--release` to use an Apple GPU.

use std::env;
use std::error::Error;
use std::fs;
use std::path::Path;
use std::thread;
use std::time::Instant;

use candle_core::{Device, Tensor};
use candle_nn::{AdamW, Optimizer, ParamsAdamW};
use modern_gpt::ex01_tensors::batch_loss;
use modern_gpt::ex06_muon::{Muon, split_parameters};
use modern_gpt::ex07_data::{Batch, parallel_encode, random_batch, spawn_batches};
use modern_gpt::ex08_sampling::Sampling;
use modern_gpt::{Gpt, GptConfig, KvCache, best_device, checkpoint};
use rand::SeedableRng;
use rand::rngs::StdRng;
use tokenizer::Tokenizer;

const ROWS: usize = 16;
const CONTEXT: usize = 128;
const MUON_RATE: f64 = 0.02;
const ADAM_RATE: f64 = 0.002;

fn loss(model: &Gpt, batch: Batch, device: &Device) -> candle_core::Result<Tensor> {
    let inputs = Tensor::from_vec(batch.inputs, (ROWS, CONTEXT), device)?;
    let targets = Tensor::from_vec(batch.targets, (ROWS, CONTEXT), device)?;
    batch_loss(&model.forward(&inputs, &mut KvCache::new())?, &targets)
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [text, tokenizer, output, options @ ..] = args.as_slice() else {
        return Err("usage: train <text file> <tokenizer> <output folder> [depth] [steps]".into());
    };
    let depth: usize = options.first().map_or(Ok(3), |depth| depth.parse())?;
    let steps: usize = options.get(1).map_or(Ok(400), |steps| steps.parse())?;

    let tokenizer = Tokenizer::load(Path::new(tokenizer))?;
    let text = fs::read_to_string(text)?;
    let threads = thread::available_parallelism()?.get();
    let tokens = parallel_encode(&text, threads, |part| tokenizer.encode(part));
    // Keep the last tenth aside, to see how the model does on text it never saw.
    let (training, testing) = tokens.split_at(tokens.len() * 9 / 10);
    if testing.len() <= CONTEXT {
        return Err("the text file is too short".into());
    }

    let device = best_device()?;
    // Stage 5 adds a few special tokens, so leave some room after the vocabulary.
    let config = GptConfig::builder(tokenizer.vocab_size() + 16)
        .depth(depth)
        .context(2 * CONTEXT)
        .build()?;
    let (model, weights) = checkpoint::create(config, &device)?;
    let count: usize = weights.all_vars().iter().map(|v| v.elem_count()).sum();
    println!("{} tokens, {count} parameters, {device:?}", tokens.len());

    let (matrices, others) = split_parameters(&weights);
    let mut muon = Muon::new(matrices, MUON_RATE)?;
    let mut adam = AdamW::new(
        others,
        ParamsAdamW {
            lr: ADAM_RATE,
            weight_decay: 0.0,
            ..Default::default()
        },
    )?;

    let mut rng = StdRng::seed_from_u64(1);
    let (batches, _) = spawn_batches(training.into(), ROWS, CONTEXT, 0, 4);
    let start = Instant::now();
    for (step, batch) in batches.iter().take(steps).enumerate() {
        // Keep the learning rates steady, then slow down over the last half.
        let remaining = (2.0 * (1.0 - step as f64 / steps as f64)).min(1.0);
        muon.learning_rate = MUON_RATE * remaining;
        adam.set_learning_rate(ADAM_RATE * remaining);

        let training_loss = loss(&model, batch, &device)?;
        let gradients = training_loss.backward()?;
        muon.step(&gradients)?;
        adam.step(&gradients)?;

        if (step + 1) % 50 == 0 || step + 1 == steps {
            let batch = random_batch(testing, ROWS, CONTEXT, &mut rng);
            println!(
                "step {:5}  training loss {:.3}  test loss {:.3}  {:.0?}",
                step + 1,
                training_loss.to_scalar::<f32>()?,
                loss(&model, batch, &device)?.to_scalar::<f32>()?,
                start.elapsed()
            );
        }
    }
    checkpoint::save(Path::new(output), &model.config, &weights)?;

    let sampling = Sampling {
        temperature: 0.8,
        top_k: 50,
    };
    let sample = model.generate(&tokenizer.encode("\n"), 200, sampling, &mut rng)?;
    // Leave out any special tokens, and don't fail on half a character.
    let bytes: Vec<u8> = sample
        .iter()
        .filter_map(|&token| tokenizer.token_bytes(token))
        .flatten()
        .copied()
        .collect();
    println!("\n{}", String::from_utf8_lossy(&bytes));
    Ok(())
}
