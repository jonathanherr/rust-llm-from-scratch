//! Talk to your model. Nothing to fill in here.
//!
//!   cargo run --release --bin chat -- --model <folder> --tokenizer <file>
//!
//! Add `--features metal` after `--release` to use an Apple GPU.

use std::env;
use std::error::Error;
use std::io::{self, Write};
use std::sync::mpsc::channel;
use std::thread;

use chat::ex01_conversation::{Message, Role};
use chat::ex02_render::{Renderer, Special};
use chat::ex04_utf8::Utf8Buffer;
use chat::ex05_engine::{CachedGpt, Ending, LanguageModel, answer};
use chat::ex06_cli::{Input, Options};
use modern_gpt::ex08_sampling::Sampling;
use modern_gpt::{best_device, checkpoint};
use rand::rngs::StdRng;
use tokenizer::Tokenizer;

fn main() -> Result<(), Box<dyn Error>> {
    let options = Options::parse(env::args().skip(1))?;
    let tokenizer = Tokenizer::load(&options.tokenizer)?;
    let (model, _) = checkpoint::load(&options.model, &best_device()?)?;
    let mut model = CachedGpt::new(model);
    let renderer = Renderer::new(&tokenizer);
    let mut sampling = Sampling {
        temperature: options.temperature,
        top_k: options.top_k,
    };
    let mut rng: StdRng = rand::make_rng();
    let mut messages: Vec<Message> = Vec::new();
    println!("Commands: /reset, /temperature <number>, /quit");

    loop {
        print!("\nyou> ");
        io::stdout().flush()?;
        let mut line = String::new();
        if io::stdin().read_line(&mut line)? == 0 {
            return Ok(());
        }
        let text = match line.parse() {
            Ok(Input::Say(text)) => text,
            Ok(Input::Nothing) => continue,
            Ok(Input::Quit) => return Ok(()),
            Ok(Input::Reset) => {
                messages.clear();
                println!("(starting over)");
                continue;
            }
            Ok(Input::Temperature(temperature)) => {
                sampling.temperature = temperature;
                continue;
            }
            Err(message) => {
                println!("({message})");
                continue;
            }
        };

        messages.push(Message::new(Role::User, text));
        // Leave at least a quarter of the context for the answer.
        let limit = model.context() * 3 / 4;
        let prompt = renderer.prompt(&messages, limit, &|text| tokenizer.encode(text));
        let stop = renderer.special(Special::AssistantEnd);

        print!("bot> ");
        let (sender, receiver) = channel();
        let (reply, ending) = thread::scope(|scope| {
            let (model, rng) = (&mut model, &mut rng);
            // `move` hands the sender to the thread. When the thread is done, the
            // sender goes away, and that ends the loop below.
            let worker = scope.spawn(move || answer(model, &prompt, stop, sampling, rng, &sender));
            let mut buffer = Utf8Buffer::default();
            let mut reply = String::new();
            let mut show = |text: String| {
                print!("{text}");
                reply.push_str(&text);
                io::stdout().flush()
            };
            for token in receiver {
                // Special tokens have no bytes, so they don't show.
                show(buffer.push(tokenizer.token_bytes(token).unwrap_or_default()))?;
            }
            show(buffer.finish())?;
            let ending = worker.join().expect("the model thread panicked");
            Ok::<_, io::Error>((reply, ending))
        })?;
        match ending {
            Ok(Ending::OutOfRoom) => println!(" (out of room)"),
            Ok(_) => println!(),
            Err(error) => return Err(error),
        }
        messages.push(Message::new(Role::Assistant, reply));
    }
}
