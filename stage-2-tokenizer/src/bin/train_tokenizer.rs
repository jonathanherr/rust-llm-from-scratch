//! Train a tokenizer on a text file and save it. Nothing to fill in here.
//!
//!   cargo run --release --bin train_tokenizer -- <text file> <vocab size> <output file>

use std::env;
use std::error::Error;
use std::fs;
use std::path::Path;
use std::time::Instant;

use tokenizer::Tokenizer;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [input, vocab_size, output] = args.as_slice() else {
        return Err("usage: train_tokenizer <text file> <vocab size> <output file>".into());
    };

    let text = fs::read_to_string(input)?;
    let start = Instant::now();
    let tokenizer = Tokenizer::train(&text, vocab_size.parse()?)?;
    println!(
        "trained {} tokens in {:.1?}",
        tokenizer.vocab_size(),
        start.elapsed()
    );
    tokenizer.save(Path::new(output))?;

    let tokens = tokenizer.encode(&text);
    println!(
        "{} bytes became {} tokens ({:.2} bytes per token)",
        text.len(),
        tokens.len(),
        text.len() as f64 / tokens.len() as f64
    );
    assert_eq!(tokenizer.decode(&tokens)?, text, "round trip failed");

    print!("the last tokens learned:");
    let size = tokenizer.vocab_size();
    for id in size.saturating_sub(10).max(256)..size {
        let bytes = tokenizer.token_bytes(id as u32).unwrap_or_default();
        print!(" {:?}", String::from_utf8_lossy(bytes));
    }
    println!();
    Ok(())
}
