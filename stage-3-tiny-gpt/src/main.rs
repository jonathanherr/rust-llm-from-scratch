//! Train the tiny GPT on a list of names, then invent some. Nothing to fill in.
//!
//!   cargo run --release -- names.txt [steps]

use std::env;
use std::error::Error;
use std::fs;
use std::time::Instant;

use tiny_gpt::ex05_model::{Config, Gpt};
use tiny_gpt::ex06_optim::{Adam, Optimizer};
use tiny_gpt::ex07_text::{CharVocab, generate, sequence_loss};
use tiny_gpt::rng::Rng;

const LEARNING_RATE: f64 = 0.01;

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let path = args.next().ok_or("usage: tiny-gpt <names file> [steps]")?;
    let steps: usize = args.next().map_or(Ok(1000), |steps| steps.parse())?;

    let text = fs::read_to_string(path)?;
    let mut names: Vec<&str> = text.lines().filter(|line| !line.is_empty()).collect();
    if names.is_empty() {
        return Err("the file has no names in it".into());
    }
    let mut rng = Rng::new(42);
    rng.shuffle(&mut names);

    let vocab = CharVocab::new(&names);
    let config = Config {
        vocab_size: vocab.size(),
        context: 16,
        width: 16,
        heads: 4,
        layers: 1,
    };
    let model = Gpt::new(config, || rng.normal(0.08));
    let parameters = model.parameters();
    println!("{} names, {} parameters", names.len(), parameters.len());

    let mut optimizer = Adam::default();
    let mut average = 0.0;
    let start = Instant::now();
    for step in 0..steps {
        let name = names[step % names.len()];
        let tokens = vocab.encode(name).ok_or("unknown character")?;
        let loss = sequence_loss(&model, &tokens);
        loss.backward();
        let learning_rate = LEARNING_RATE * (1.0 - step as f64 / steps as f64);
        optimizer.step(&parameters, learning_rate);
        optimizer.zero_grad(&parameters);

        average += loss.data() / 100.0;
        if (step + 1) % 100 == 0 {
            println!("step {:5}  loss {average:.3}", step + 1);
            average = 0.0;
        }
    }
    println!("trained in {:.1?}\n\nNew names:", start.elapsed());

    for _ in 0..20 {
        println!("  {}", generate(&model, &vocab, 0.5, || rng.uniform()));
    }
    Ok(())
}
