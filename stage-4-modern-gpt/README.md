# Stage 4: a modern GPT

The same model as in stage 3, with two changes. It runs on whole grids of numbers at once, which makes it fast enough to train on real text. And it uses what people have learned since GPT-2 came out in 2019. The design follows nanochat's [gpt.py](https://github.com/karpathy/nanochat/blob/master/nanochat/gpt.py), leaving out a few of the finer points.

## Candle

[Candle](https://github.com/huggingface/candle) is a tensor library written in Rust by Hugging Face. If you know PyTorch, it will look familiar:

| PyTorch | Candle |
|---|---|
| `x.view(b, t, -1)` | `x.reshape((b, t, ()))?` |
| `x @ y` | `x.matmul(&y)?` |
| `x * y` with different shapes | `x.broadcast_mul(&y)?` |
| `x[:, 2:5]` | `x.narrow(1, 2, 3)?` (dimension, start, length) |
| `x.sum(-1, keepdim=True)` | `x.sum_keepdim(D::Minus1)?` |
| `loss.backward()`, then `w.grad` | `let grads = loss.backward()?`, then `grads.get(&w)` |

It does the backpropagation from stage 3 for you, for a whole tensor at a time. A `Tensor` is an `Arc` inside, so `clone()` is cheap.

Two things to watch for:

- `x + 1.0` returns a `Result`, so you need brackets: `(x + 1.0)?`.
- If you get an error about shapes, print them with `println!("{:?}", x.shape())`. A comment with the shape on each line helps a lot.

The [API reference](https://docs.rs/candle-core/latest/candle_core/struct.Tensor.html) lists all the operations.

## What has changed since GPT-2

| GPT-2 | Now | Why |
|---|---|---|
| A learned vector for each position | Rotary embeddings (RoPE) | What matters is how far apart tokens are |
| LayerNorm, with weights | RMS norm, without | Simpler, and works as well |
| Nothing | Normalised queries and keys | Keeps the scores under control |
| As many key heads as query heads | Fewer (grouped-query attention) | The cache takes less memory |
| GELU | Squared ReLU | Cheap, and trains well |
| Adam for everything | Muon for the matrices | Learns faster from the same text |

The key/value cache is not new, but it is what makes writing fast. In stage 3 you had one all along, called `Memory`.

## Crates and features

Dependencies go in `Cargo.toml`, and `cargo add rand` puts one there. Version `"0.11.1"` means "that, or any later version that shouldn't break anything". `Cargo.lock` records the exact versions, like `package-lock.json`.

A crate can have optional parts, called features. This one has `metal`, for Apple GPUs. In the code, `cfg!(feature = "metal")` is true if it is switched on.

`#[derive(Serialize)]` comes from the serde crate. A derive macro writes code for your type at compile time, so nothing has to be looked up by name while the program runs, as reflection does in Java.

## Threads

Two traits keep threads safe. A type is `Send` if it may move to another thread, and `Sync` if several may use it at once. The compiler works out both. `Rc` is neither, because its counter isn't atomic, so using one across threads doesn't compile. `Arc` is the one that works.

| To | Use |
|---|---|
| Share something that doesn't change | `Arc<T>` |
| Share something that does | `Arc<Mutex<T>>` |
| Pass things along | `mpsc::channel`, or `sync_channel` with a limit |
| Borrow local variables | `thread::scope` |

A `Mutex` holds the data it protects, and the only way in is `lock()`. When the guard goes out of scope, it unlocks.

## Exercises

| # | File | You build | Practises |
|---|---|---|---|
| 1 | `ex01_tensors.rs` | Normalisation, masks | tensor operations |
| 2 | `ex02_config.rs` | The settings | builders, serde |
| 3 | `ex03_rope.rs` | Rotary embeddings | tensor operations |
| 4 | `ex04_attention.rs` | Attention, with a cache | keeping shapes straight |
| 5 | `ex05_model.rs` | The model | modules, `Module` trait |
| 6 | `ex06_muon.rs` | The Muon optimizer | `Var`, `Mutex` |
| 7 | `ex07_data.rs` | Loading and encoding text | threads, channels |
| 8 | `ex08_sampling.rs` | Writing text | floats, `sort_by` |

The first build takes a minute or so, because it compiles Candle. Exercise 4 is the hardest one. Two of its tests are worth reading: one checks that no token can see the future, and the other that reading a text in pieces gives the same answer as reading it whole.

This crate depends on the tokenizer from stage 2, but the tests don't use it. So you can work on them in either order.

## Use it

You need stage 2 working for this, and the files it made in `../data`.

```
cargo run --release --features metal --bin train -- ../data/shakespeare.txt ../data/tokenizer.txt ../data/model
```

Leave out `--features metal` if you don't have a Mac with Apple silicon. You can add the depth (3) and the number of steps (400) at the end, so for a quick try, end with `../data/model 2 200`.

The loss starts at about 6.9, which is what guessing among a thousand tokens gives. After 400 steps the test loss should be near 3.7. That takes four to five minutes on a four-core CPU, without a GPU. The text will look like a play, with speakers, line breaks and mostly real words, but it won't make sense:

```
WARWICK:
Sir, I'ld my tongue! Dopeak, thou wilt, and
That in thy name of France.
```

This course was tested on a CPU only. If something fails with `metal`, try again without it.

## Going further

- Take out one modern feature at a time, and train again. Which ones matter at this size?
- Watch the two losses. When the training loss keeps falling and the test loss starts to rise, the model is learning the text by heart. Shakespeare is only 1 MB, so that happens soon.
- Try more text. [TinyStories](https://huggingface.co/datasets/roneneldan/TinyStories) is a large set of simple children's stories, made for training small models.
- Read [optim.py](https://github.com/karpathy/nanochat/blob/master/nanochat/optim.py) in nanochat. Its Muon has several improvements over yours.
