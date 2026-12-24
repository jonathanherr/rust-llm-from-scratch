# Stage 5: chat

Your model can continue a text, but it doesn't know what a question is. In this stage you teach it, and write a program to talk to it.

## From a text predictor to an assistant

The model doesn't change at all. What changes is the text. You show it conversations, with special tokens that mark who is speaking:

```
<bos><user_start>Hi<user_end><assistant_start>Hello! How can I help you?<assistant_end>
```

After enough of these, the most likely way to continue after `<assistant_start>` is with an answer. This is called supervised fine-tuning. When you chat, the program writes everything up to `<assistant_start>`, lets the model continue, and stops at `<assistant_end>`.

Two details make it work:

- **Only the answers count.** The loss leaves out what the user says. The model should learn to answer questions, not to ask them.
- **Special tokens can't be typed.** They have numbers of their own, after the ordinary tokens. Text from a user never turns into one.

The model has no memory between answers. Each time, it reads the whole conversation again. When that gets too long, the oldest part is left out, and the model really has forgotten it.

## Streaming

It is nicer to watch an answer appear than to wait for all of it. So one thread runs the model and sends tokens into a channel, and the main thread prints them as they arrive:

```rust
thread::scope(|scope| {
    scope.spawn(move || answer(model, ..., &sender));
    for token in receiver { /* print it */ }
});
```

The loop ends when the sender is dropped, which happens when the thread is done. Ownership takes care of the shutdown.

One token may hold only part of a character, so exercise 4 holds on to bytes until they make sense.

## Traits for testing

Exercise 5 doesn't ask for your model. It asks for a `LanguageModel`, which is a trait with three methods. The program uses the real one, and the tests use a fake one that counts upwards, so they are quick and always give the same result. This is the usual way to do in Rust what you might do with mocks elsewhere.

`Box<dyn Error + Send + Sync>` holds any error at all. It is handy at the top of a program, where you only want to show the message. In a library, prefer an enum, as in stage 2.

## Exercises

| # | File | You build | Practises |
|---|---|---|---|
| 1 | `ex01_conversation.rs` | Reading conversations | serde, `impl Into` |
| 2 | `ex02_render.rs` | Special tokens and prompts | enums as numbers, slices |
| 3 | `ex03_finetune.rs` | A loss for answers only | `gather`, layout |
| 4 | `ex04_utf8.rs` | Text from half characters | error details, `self` by value |
| 5 | `ex05_engine.rs` | The answering loop | traits, channels |
| 6 | `ex06_cli.rs` | Options and commands | generics, `FromStr` |

## Use it

You need stages 2 and 4 working for this, and the files they made in `../data`.

```
cargo run --release --features metal --bin finetune -- ../data/model ../data/tokenizer.txt data/conversations.jsonl ../data/chat
cargo run --release --features metal --bin chat -- --model ../data/chat --tokenizer ../data/tokenizer.txt
```

Leave out `--features metal` if you don't have a Mac with Apple silicon.

Fine-tuning takes a minute or two on a CPU, and the loss should drop below 0.1. Then:

```
you> Who are you?
bot> I am a tiny language model, written in Rust.
you> Tell me the capital of Kenya.
bot> The capital of Kenya is Nairobi.
you> What is the capital of Mars?
bot> The capital of Kenya is Nairobi.
```

The last answer shows what is going on. The model has learned about 100 questions by heart, and it matches yours to the closest one. All it has read besides those is Shakespeare. Add your own lines to `data/conversations.jsonl`, and see what it picks up.

## Where to go from here

You now have every part of nanochat's pipeline in some form, except these:

- **Evaluation:** measure the model on questions with known answers, instead of trying a few by hand. Start with a set of questions that you keep out of `conversations.jsonl`.
- **Tools:** nanochat adds special tokens that let the model run a small calculation, and read the result.
- **Reinforcement learning:** let the model answer the same question many times, and train it on the answers that were right.
- **Size:** more text, more layers, and more hours. Everything else stays the same.

Or put a real model in your program. Candle has [examples](https://github.com/huggingface/candle/tree/main/candle-examples/examples) that load published ones. Implement `LanguageModel` for one, and your `answer` function works with it.
