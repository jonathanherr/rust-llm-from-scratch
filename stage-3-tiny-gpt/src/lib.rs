//! Stage 3: a GPT with nothing but the standard library.

// Quietens warnings from code the `todo!()` stubs don't use yet.
// Delete this line when you finish the stage.
#![allow(unused_variables, unused_imports, unused_mut, dead_code)]

pub mod ex01_value;
pub mod ex02_ops;
pub mod ex03_backward;
pub mod ex04_layers;
pub mod ex05_model;
pub mod ex06_optim;
pub mod ex07_text;
pub mod rng;

pub use ex01_value::Value;
