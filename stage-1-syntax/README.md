# Stage 1: syntax sprint

This lesson maps Rust onto C++, Java, Python and JavaScript, then gives you eight exercises. Read it once, then use it as a reference while you work.

## Setup

1. Install Rust from <https://rustup.rs>, or run `rustup update` if you have it. You need a recent version, 1.87 or newer.
2. In this folder, run `cargo test --test ex01`. It should compile and then fail, because the functions are still `todo!()`.
3. Fill in `src/ex01_basics.rs` until the tests pass, then move on to `ex02`.

Cargo is the build tool and package manager, like npm or Maven. `cargo check` finds compile errors quickly, `cargo clippy` suggests more idiomatic code, and `cargo fmt` formats it. All the exercises are in one crate, so a compile error in any file stops every test from running.

## Variables and types

```rust
let limit = 4096;             // type inferred, and cannot be reassigned
let mut used: u32 = 0;        // `mut` lets it change
used += 10;
let ratio = used as f64 / limit as f64;   // no implicit number conversions
```

- Variables are immutable unless you say `mut`. This is the reverse of C++.
- Integers name their size: `i32`, `u8`, `u64`. `usize` is the one used for lengths and indexes, like `size_t`.
- Overflow panics in debug builds instead of silently wrapping.
- You can reuse a name with a second `let`, even with a new type. This is called shadowing, and it is normal style.

## Functions and expressions

```rust
fn double(x: i32) -> i32 {
    x * 2          // no semicolon: this is the return value
}
let label = if used > limit { "full" } else { "ok" };   // replaces ?:
```

Almost everything is an expression. The last line of a block, without a semicolon, is its value. If you add a semicolon by accident, the compiler complains that it found `()`, which is Rust's `void`.

## Loops

```rust
for i in 0..5 { }              // 0 to 4; use 0..=5 to include 5
for score in scores.iter() { }
for (i, score) in scores.iter().enumerate() { }   // like Python's enumerate
while used < limit { used += 1; }
let found = loop { break 42; };   // loop forever, and break with a value
```

There is no C-style `for (;;)`, and no `++`.

## Strings

| Type | What it is | Closest to |
|---|---|---|
| `String` | owned, growable text | `std::string` |
| `&str` | a borrowed view of text | `std::string_view` |

Take `&str` as a parameter and return `String` when you create new text. A literal such as `"hi"` is a `&str`, and `"hi".to_string()` makes a `String`. Text is UTF-8 and cannot be indexed with `text[0]`. Use `text.chars()` for characters, and note that `text.len()` counts bytes.

`println!`, `format!` and `todo!` end in `!` because they are macros.

## Borrowing, the short version

Passing a `String` or `Vec` by value **moves** it, and the caller can't use it afterwards. It is like `std::move` by default, except that the compiler enforces it. To lend something instead, pass a reference:

```rust
fn read(v: &Vec<f64>) { }       // may look
fn change(v: &mut Vec<f64>) { } // may modify, and must be the only borrower
```

That is enough for stage 1. If the compiler says "use of moved value" or "cannot borrow", try adding `&`, or `.clone()` as a last resort. Stage 2 covers this properly.

## Structs and enums

```rust
struct Model { name: String, size: u32 }

impl Model {
    fn new(name: &str) -> Self { Self { name: name.to_string(), size: 0 } }
    fn grow(&mut self) { self.size += 1; }   // self is explicit, as in Python
}

enum Reply { Text(String), Empty }

match reply {
    Reply::Text(t) => println!("{t}"),
    Reply::Empty => println!("nothing"),
}
```

`match` is a `switch` that takes values apart, has no fall-through, and must cover every case.

## No null and no exceptions

- `Option<T>` is `Some(value)` or `None`. It takes the place of null.
- `Result<T, E>` is `Ok(value)` or `Err(error)`. It takes the place of exceptions.

You can't use the value inside without dealing with the other case. The usual ways are `match`, `if let Some(x) = maybe { }`, and `?`, which returns early from the function with the error. `.unwrap()` crashes the program on failure, so keep it for tests and quick experiments.

## Exercises

| # | File | Practises |
|---|---|---|
| 1 | `ex01_basics.rs` | functions, number types, casts |
| 2 | `ex02_control_flow.rs` | `if` expressions, loops, ranges |
| 3 | `ex03_strings.rs` | `&str`, `String`, `char` |
| 4 | `ex04_slices.rs` | slices, `Vec`, `Option` |
| 5 | `ex05_structs.rs` | structs, methods, `&mut self` |
| 6 | `ex06_enums.rs` | enums with data, `match` |
| 7 | `ex07_errors.rs` | `Result`, `?` |
| 8 | `ex08_word_count.rs` | `HashMap`, sorting, all of the above |

Run one with `cargo test --test ex03`, or all of them with `cargo test --no-fail-fast`.

The standard library reference is at <https://doc.rust-lang.org/std/>, and it opens offline with `rustup doc --std`.
