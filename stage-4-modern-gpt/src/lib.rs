//! Stage 4: a modern GPT on the Candle tensor library.

// Quietens warnings from code the `todo!()` stubs don't use yet.
// Delete this line when you finish the stage.
#![allow(unused_variables, unused_imports, unused_mut, dead_code)]

pub mod checkpoint;
pub mod ex01_tensors;
pub mod ex02_config;
pub mod ex03_rope;
pub mod ex04_attention;
pub mod ex05_model;
pub mod ex06_muon;
pub mod ex07_data;
pub mod ex08_sampling;

pub use ex02_config::GptConfig;
pub use ex04_attention::KvCache;
pub use ex05_model::Gpt;

/// The Apple GPU if the `metal` feature is on, and otherwise the CPU.
pub fn best_device() -> candle_core::Result<candle_core::Device> {
    if cfg!(feature = "metal") {
        candle_core::Device::new_metal(0)
    } else {
        Ok(candle_core::Device::Cpu)
    }
}
