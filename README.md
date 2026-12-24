# Rust LLM from scratch

Learning Rust by building a small language model, from a tokenizer to a chat program. The end point is a small Rust version of Andrej Karpathy's [nanochat](https://github.com/karpathy/nanochat).

This is a learning project, written for someone who already knows languages such as C++, Java, Python or JavaScript. The lessons and exercises are written with Claude.

## Stages

| Stage | What gets built | Rust | LLM idea | Status |
|---|---|---|---|---|
| [1. Syntax sprint](stage-1-syntax) | Eight small exercises | Syntax, structs, enums, `Result` | Tokens, prompts, dot products | Exercises ready |
| 2. Tokenizer | A byte pair encoding trainer, encoder and decoder | Ownership, borrowing, lifetimes, iterators | How text becomes numbers | Planned |
| 3. Tiny GPT | Automatic differentiation and a GPT, with no libraries | Traits, `Rc<RefCell<T>>`, closures, generics | Backpropagation, attention, training | Planned |
| 4. Modern GPT | A larger model on a tensor library | Crates, modules, performance, threads | What changed since GPT-2 | Planned |
| 5. Chat | Fine-tuning and a streaming chat program | Channels, command line apps, files | How a text predictor becomes an assistant | Planned |

## Getting started

Install Rust 1.85 or newer from <https://rustup.rs>, then:

```
cd stage-1-syntax
cargo test --test ex01
```

The tests fail until the `todo!()` stubs in `src/` are filled in. Each stage's README is its lesson.

## References

- [nanochat](https://github.com/karpathy/nanochat): the full pipeline in Python
- [microgpt](https://gist.github.com/karpathy/8627fe009c40f57531cb18360106ce95): the model for stage 3
- [rustbpe](https://github.com/karpathy/rustbpe): the Rust tokenizer trainer that nanochat uses
