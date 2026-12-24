# Stage 2: a tokenizer

A language model can't read text. It reads numbers, and a tokenizer turns one into the other. In this stage you build the kind that GPT models use, and learn the part of Rust that is unlike any language you know: ownership.

## The idea: byte pair encoding

The simplest tokenizer gives every byte its own number, 0 to 255. That works for any text, but the sequences get long, and each number says very little.

Byte pair encoding (BPE) makes them shorter. Find the two neighbouring tokens that appear together most often, give that pair a new number, and replace it everywhere. Then do it again:

```
t h e   c a t   t h e   h a t
[th] e   c a t   [th] e   h a t         256 = t + h
[the]   c a t   [the]   h a t           257 = th + e
[the]   c [at]   [the]   h [at]         258 = a + t
```

After a thousand merges, common words are single tokens, and rare ones are spelled out in pieces. The list of merges, in order, is the whole tokenizer.

## Ownership

Every value has exactly one owner. When the owner goes out of scope, the value is freed. That is RAII, as in C++. The difference is what assignment does:

```rust
let a = vec![1, 2, 3];
let b = a;              // moves: b owns the Vec now
println!("{a:?}");      // compile error: value used after being moved
```

In C++, `b = a` copies, and after `std::move(a)` you can still touch `a` by mistake. In Rust, moving is the default, copying is spelled `a.clone()`, and touching `a` afterwards doesn't compile. Small types such as `u32`, `bool`, and tuples of them are `Copy`, and really are copied.

## Borrowing

A reference borrows a value without owning it. At any moment you can have either

- any number of `&T`, which can only read, or
- exactly one `&mut T`, which can read and write,

but never both. That one rule prevents dangling pointers, iterators that become invalid, and data races:

```rust
let mut tokens = vec![1, 2, 3];
for t in &tokens {
    tokens.push(*t);    // compile error: tokens is borrowed by the loop
}
```

The same mistake compiles in C++ and crashes on some days. In Java it throws a ConcurrentModificationException.

When the compiler complains, these are the usual ways out:

| Problem | Try |
|---|---|
| "use of moved value" | pass `&value`, or return the value when you are done |
| "cannot borrow as mutable" | finish with the first borrow before starting the second |
| Reading and writing one Vec | use indexes, as in exercise 3 |
| You need to take something out of a `&mut` | `std::mem::take` or `std::mem::replace` |
| None of these fit | `.clone()`, and come back to it later |

## Lifetimes

A lifetime is the compiler's name for how long a borrow lasts. Usually you don't write it. You do when a struct holds a reference, or when it isn't clear which argument a result came from:

```rust
struct Chunks<'a> { rest: &'a str }                 // can't outlive the text
fn longer<'a>(x: &'a str, y: &'a str) -> &'a str    // may point into either
```

`'a` doesn't change how long anything lives. It describes how the borrows are connected, so that the compiler can check them. In exercise 1, `cargo clippy` will tell you that the lifetimes aren't needed. It's right: they are only there so you can see them.

## Iterators

They are lazy, like Python generators or Java streams, and compile down to plain loops:

```rust
let total: usize = words.iter()
    .filter(|w| w.len() > 3)
    .map(|w| w.len())
    .sum();
```

| Call | Yields | The collection afterwards |
|---|---|---|
| `v.iter()` or `&v` | `&T` | unchanged |
| `v.iter_mut()` or `&mut v` | `&mut T` | changed in place |
| `v.into_iter()` or `v` | `T` | used up |

Closures are written `|x| x + 1`. Patterns work in them too: `|(word, count)| ...`. Implement one method, `next`, for a type of your own, and all the others come for free. You do that in exercise 4.

## Exercises

| # | File | You build | Practises |
|---|---|---|---|
| 1 | `ex01_ownership.rs` | Warm-ups | moves, borrows, lifetimes |
| 2 | `ex02_pairs.rs` | Counting pairs | iterators, `HashMap` |
| 3 | `ex03_merge.rs` | Merging a pair | `&mut Vec`, working in place |
| 4 | `ex04_chunks.rs` | Splitting text into words | structs that borrow, `Iterator` |
| 5 | `ex05_errors.rs` | An error type | enums, `Display`, `From` |
| 6 | `ex06_tokenizer.rs` | Training, encoding, decoding | all of it |

Run one with `cargo test --test ex01`. Until you reach `ex06`, ignore `src/bin`.

## Use it

From this folder, download 1 MB of Shakespeare and train on it. Always use `--release` for real work: it is many times faster.

```
mkdir -p ../data
curl -o ../data/shakespeare.txt https://raw.githubusercontent.com/karpathy/char-rnn/master/data/tinyshakespeare/input.txt
cargo run --release --bin train_tokenizer -- ../data/shakespeare.txt 1024 ../data/tokenizer.txt
```

You should get about 2.4 bytes per token. Stages 4 and 5 use this file.

## Going further

- Read [rustbpe](https://github.com/karpathy/rustbpe/blob/master/src/lib.rs), the trainer that nanochat uses. It does the same thing as yours, but updates the pair counts after each merge instead of counting again. Try that in yours, and time it.
- It also uses [rayon](https://docs.rs/rayon), a crate that turns `iter()` into `par_iter()` and spreads the work over all your cores.
