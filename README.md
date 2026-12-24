# Rust LLM from scratch

Learning Rust by building a small language model, from a tokenizer to a chat program. The end point is a small Rust version of Andrej Karpathy's [nanochat](https://github.com/karpathy/nanochat).

This is a learning project, written for someone who already knows languages such as C++, Java, Python or JavaScript. The lessons and exercises are written with Claude.

## Stages

| Stage | What gets built | Rust | LLM idea |
|---|---|---|---|
| [1. Syntax sprint](stage-1-syntax) | Eight small exercises | Syntax, structs, enums, `Result` | Tokens, prompts, dot products |
| [2. Tokenizer](stage-2-tokenizer) | A byte pair encoding trainer, encoder and decoder | Ownership, borrowing, lifetimes, iterators | How text becomes numbers |
| [3. Tiny GPT](stage-3-tiny-gpt) | Automatic differentiation and a GPT, with no libraries | Traits, `Rc<RefCell<T>>`, closures, generics | Backpropagation, attention, training |
| [4. Modern GPT](stage-4-modern-gpt) | A faster model on a tensor library | Crates, builders, threads, channels | What changed since GPT-2 |
| [5. Chat](stage-5-chat) | Fine-tuning and a streaming chat program | serde, trait-based testing, command line apps | How a text predictor becomes an assistant |

## Getting started

Install the latest stable Rust from <https://rustup.rs>, or run `rustup update`, then:

```
cd stage-1-syntax
cargo test --test ex01
```

The tests fail until the `todo!()` stubs in `src/` are filled in. Each stage's README is its lesson. Within a stage, do the exercises in order, because later ones use earlier ones.

At the end of stages 2 to 5 there is a program to run with your code. Stage 4 trains on the tokenizer you built in stage 2, and stage 5 chats with the model you trained in stage 4. Downloads and trained models go in `data/`, which git ignores.

## References

- [nanochat](https://github.com/karpathy/nanochat): the full pipeline in Python
- [microgpt](https://gist.github.com/karpathy/8627fe009c40f57531cb18360106ce95): the model for stage 3
- [rustbpe](https://github.com/karpathy/rustbpe): the Rust tokenizer trainer that nanochat uses
