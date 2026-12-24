# Stage 3: a tiny GPT from nothing

You write a complete GPT, and the code that trains it, with only the standard library. It learns from a list of names, and then makes up new ones. This is a Rust version of Karpathy's [microgpt](https://gist.github.com/karpathy/8627fe009c40f57531cb18360106ce95).

## How a model learns

A model is a function with thousands of numbers in it, called weights or parameters. At first they are random. Training repeats four steps:

1. **Forward:** give it some text, and let it predict each next token.
2. **Loss:** measure how wrong it was, as a single number.
3. **Backward:** for each weight, work out how the loss changes if that weight goes up a little. That is its gradient.
4. **Step:** move every weight a little in the direction that lowers the loss.

## Automatic differentiation

The third step sounds like the hard one, but it takes about 20 lines. Every number in the calculation remembers what it was made from, and how much it changes when each of those inputs changes:

```
c = a * b       c changes by b when a goes up by 1, and by a when b does
d = c + a       d changes by 1 for c, and by 1 for a
```

To get the gradient of `d`, start with 1 at `d` and walk backwards, multiplying along the way and adding up where paths meet. For `a` there are two paths: one directly, and one through `c`. So its gradient is `1 + b`. That is the chain rule, and doing it for every number at once is called backpropagation.

## Attention

A token's meaning depends on the tokens before it, so they need a way to exchange information. For each token, the model makes three vectors:

- a **query**: what am I looking for?
- a **key**: what do I have to offer?
- a **value**: what do I pass on, if someone is interested?

A token compares its query with the key of every token so far, using a dot product. Softmax turns the scores into weights that add up to 1, and the result is the weighted average of the values. Several of these run side by side, as "heads", and each can look for something different.

After attention gathers information, a small network (`up`, then `relu`, then `down`) works on it. Together they form one layer. Large models have dozens. This one has a single layer.

## `Rc<RefCell<T>>`

Here Rust's rules get in the way. In the example above, `a` feeds into both `c` and `d`. Who owns it? And its gradient has to change while others are pointing at it.

- `Rc<T>` allows several owners, by counting them. It is a `shared_ptr` that can't be used across threads. `Rc::clone(&x)` adds an owner and copies nothing else.
- `RefCell<T>` moves the borrow check to run time. `x.borrow()` and `x.borrow_mut()` work on a shared reference, and panic if you break the rule about one writer or many readers.

```rust
let shared = Rc::new(RefCell::new(5));
let other = Rc::clone(&shared);
*other.borrow_mut() += 1;
assert_eq!(*shared.borrow(), 6);
```

You will see this pair in graphs and in user interfaces. Reach for it when plain ownership really doesn't fit, not before. Two `Rc`s that point at each other never get freed. That can't happen here, because values only point back at older ones.

## Traits

A trait is a set of methods that a type can implement. It is Rust's version of an interface, and there is no other kind of inheritance.

```rust
trait Optimizer {
    fn step(&mut self, parameters: &[Value], learning_rate: f64);
    fn zero_grad(&self, parameters: &[Value]) { /* default */ }
}
```

- **Operators are traits.** `&a + &b` calls `Add::add`. It is on `&Value` here, so that adding doesn't use up its inputs. That is also why you will see expressions such as `&(&a * &b) + &c`.
- **Generics** use a trait to say what they need: `fn f(x: &impl Optimizer)`, or `fn f<T: Optimizer>(x: &T)`. The compiler makes a copy for each type, like a C++ template, but it checks the body once, up front.
- **`&dyn Optimizer`** is the other option: a single copy of the function, and a virtual call.
- **Closures** each have a type of their own, which you name through a trait: `Fn` only reads what it captured, `FnMut` may change it, and `FnOnce` can be called just once.

## Exercises

| # | File | You build | Practises |
|---|---|---|---|
| 1 | `ex01_value.rs` | A number with a memory | `Rc`, `RefCell` |
| 2 | `ex02_ops.rs` | Arithmetic on it | operator traits, `Sum` |
| 3 | `ex03_backward.rs` | Backpropagation | graphs, `HashSet` |
| 4 | `ex04_layers.rs` | Softmax, normalisation, loss | iterators, closures |
| 5 | `ex05_model.rs` | Attention and the GPT | structs, slices |
| 6 | `ex06_optim.rs` | Gradient descent and Adam | your own trait |
| 7 | `ex07_text.rs` | The loss, and making up names | `Option`, `impl FnMut` |

Exercise 3 is the one to take your time over. Several tests compare your gradients with ones measured by nudging the inputs, so if they pass, you can trust the result.

## Use it

```
mkdir -p ../data
curl -o ../data/names.txt https://raw.githubusercontent.com/karpathy/makemore/master/names.txt
cargo run --release -- ../data/names.txt
```

This takes a few seconds. The loss starts around 3.3, which is what guessing gives, and should end near 2.4. Then you get names such as "amani", "karea" and "shara", most of which the model made up.

## Going further

- Give it two layers and a width of 32. Does the loss go down? How much slower is it?
- Every number here is its own allocation on the heap, linked by pointers. That is the slowest way to do this, and why stage 4 uses tensors.
- `f64` is `Copy`, so `Cell<f64>` would do instead of `RefCell` for the data and the gradient, without any checks at run time. Try it, and see if it is faster.
