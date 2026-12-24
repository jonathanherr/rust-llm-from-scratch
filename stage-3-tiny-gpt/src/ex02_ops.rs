//! Exercise 2: operator overloading with traits.
//! Run with: cargo test --test ex02
//!
//! `a + b` calls the trait `std::ops::Add`, much like `__add__` in Python. We
//! implement it for `&Value`, so `&a + &b` leaves both usable afterwards.
//!
//! Every operation returns a new Value that records its inputs with their
//! local derivatives. Use `Value::from_inputs`, and `clone()` the inputs, which
//! is cheap because it only copies the pointer.

use std::iter::Sum;
use std::ops::{Add, Div, Mul, Neg, Sub};

use crate::ex01_value::Value;

/// This one is done for you, as a pattern. If a goes up by 1 then a + b goes up
/// by 1, and the same is true for b, so both local derivatives are 1.
impl Add for &Value {
    type Output = Value;

    fn add(self, other: &Value) -> Value {
        Value::from_inputs(
            self.data() + other.data(),
            vec![(self.clone(), 1.0), (other.clone(), 1.0)],
        )
    }
}

/// The derivative of a * b with respect to a is b, and the other way round.
impl Mul for &Value {
    type Output = Value;

    fn mul(self, other: &Value) -> Value {
        todo!()
    }
}

impl Neg for &Value {
    type Output = Value;

    fn neg(self) -> Value {
        todo!()
    }
}

/// You can write this one with the operators you already have.
impl Sub for &Value {
    type Output = Value;

    fn sub(self, other: &Value) -> Value {
        todo!()
    }
}

/// This one too: a / b is a times b to the power of -1.
impl Div for &Value {
    type Output = Value;

    fn div(self, other: &Value) -> Value {
        todo!()
    }
}

impl Value {
    /// Raise to a fixed power. The derivative of x^p is p * x^(p-1).
    pub fn powf(&self, power: f64) -> Value {
        todo!()
    }

    /// e to the power of x, which is its own derivative.
    pub fn exp(&self) -> Value {
        todo!()
    }

    /// The natural logarithm. The derivative is 1 / x.
    pub fn ln(&self) -> Value {
        todo!()
    }

    /// x if it is above zero, and otherwise 0. The derivative is 1 or 0.
    pub fn relu(&self) -> Value {
        todo!()
    }
}

/// This is what makes `values.sum::<Value>()` work on an iterator of Values.
/// The generic `I` stands for any iterator type, like a C++ template that has
/// to state what it needs.
impl Sum for Value {
    /// Make a single Value with every item as an input. That keeps the graph
    /// smaller and flatter than adding them up one at a time. An empty sum is 0.
    fn sum<I: Iterator<Item = Value>>(iter: I) -> Value {
        todo!()
    }
}
